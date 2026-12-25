//! Per-tenant SQLite WAL implementation of [`EvidenceStore`].

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::{params, Connection, OptionalExtension};

use crate::evidence::schema::{
    AiSystemRecord, ChangeEnvelopeRecord, EvidenceMetrics, EvidenceRetentionPolicy,
    IndexedProtocolEvent, OversightItem, OversightState, RetentionClass, RiskTier,
    TestReportRecord,
};
use crate::evidence::{EvidenceError, EvidenceStore, RebuildStats, SystemFilter};

/// Per-tenant rebuildable SQLite index file name.
pub const EVIDENCE_STORE_FILE: &str = "acp-evidence.sqlite3";

const BUSY_TIMEOUT: Duration = Duration::from_secs(10);

/// Path to the evidence index database inside a tenant scope directory.
#[must_use]
pub fn evidence_store_path(scope_dir: &Path) -> PathBuf {
    scope_dir.join(EVIDENCE_STORE_FILE)
}

/// SQLite-backed implementation of [`EvidenceStore`].
///
/// Opens a short-lived WAL connection per call (mirroring `OpsStore`), keeping
/// contention low and avoiding long-held locks across async boundaries.
pub struct SqliteEvidenceStore {
    db_path: PathBuf,
}

impl SqliteEvidenceStore {
    /// Opens/initializes the database schema at `db_path`.
    pub fn open(db_path: PathBuf) -> Result<Self, EvidenceError> {
        let store = Self { db_path };
        let conn = store.conn()?;
        conn.execute_batch(
            r#"
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = FULL;
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS ai_systems (
                system_id          TEXT NOT NULL,
                version            TEXT NOT NULL,
                name               TEXT NOT NULL,
                role               TEXT NOT NULL,
                risk_tier          TEXT NOT NULL,
                annex_iii_point    TEXT,
                performs_profiling INTEGER NOT NULL,
                retention_class    TEXT NOT NULL,
                blocked_deploy     INTEGER NOT NULL DEFAULT 0,
                receipt_id         TEXT,
                body_json          TEXT NOT NULL,
                updated_at_unix    INTEGER NOT NULL,
                PRIMARY KEY (system_id, version)
            );

            CREATE TABLE IF NOT EXISTS protocol_events_idx (
                receipt_id       TEXT PRIMARY KEY,
                system_id        TEXT NOT NULL,
                system_version   TEXT NOT NULL,
                correlation_id   TEXT NOT NULL,
                trace_id         TEXT,
                parent_event_id  TEXT,
                protocol         TEXT NOT NULL,
                event_type       TEXT NOT NULL,
                outcome          TEXT NOT NULL,
                seq              INTEGER NOT NULL,
                occurred_at_unix INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_proto_corr
                ON protocol_events_idx(correlation_id, occurred_at_unix);
            CREATE INDEX IF NOT EXISTS idx_proto_sys
                ON protocol_events_idx(system_id, occurred_at_unix);

            CREATE TABLE IF NOT EXISTS oversight_queue (
                interrupt_id        TEXT PRIMARY KEY,
                thread_id           TEXT NOT NULL,
                system_id           TEXT NOT NULL,
                correlation_id      TEXT NOT NULL,
                trigger_receipt_id  TEXT,
                requires_dual_ctrl  INTEGER NOT NULL DEFAULT 0,
                state               TEXT NOT NULL,
                tool_kind           TEXT NOT NULL,
                target_rel          TEXT NOT NULL,
                params_hash_hex     TEXT NOT NULL,
                dissent             TEXT,
                policy_verdict      TEXT NOT NULL,
                rule_id             TEXT NOT NULL,
                agent_rationale     TEXT,
                reviewer_note       TEXT,
                first_reviewer      TEXT,
                second_reviewer     TEXT,
                decision_kind       TEXT,
                justification       TEXT,
                expires_at_unix     INTEGER NOT NULL,
                created_at_unix     INTEGER NOT NULL,
                decided_at_unix     INTEGER,
                receipt_id          TEXT
            );
            CREATE INDEX IF NOT EXISTS idx_oversight_thread
                ON oversight_queue(thread_id, state);
            CREATE INDEX IF NOT EXISTS idx_oversight_state
                ON oversight_queue(state, expires_at_unix);

            CREATE TABLE IF NOT EXISTS change_envelopes (
                envelope_id       TEXT PRIMARY KEY,
                system_id         TEXT NOT NULL,
                system_version    TEXT NOT NULL,
                baseline_bps      INTEGER NOT NULL,
                allowed_delta_bps INTEGER NOT NULL,
                receipt_id        TEXT NOT NULL,
                body_json         TEXT NOT NULL,
                created_at_unix   INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS test_reports (
                receipt_id       TEXT PRIMARY KEY,
                system_id        TEXT NOT NULL,
                system_version   TEXT NOT NULL,
                envelope_id      TEXT,
                within_envelope  INTEGER,
                bias_passed      INTEGER NOT NULL,
                robust_passed    INTEGER NOT NULL,
                executed_at_unix INTEGER NOT NULL,
                body_json        TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS retention_policies (
                system_id        TEXT PRIMARY KEY,
                retention_class  TEXT NOT NULL,
                min_retain_until INTEGER NOT NULL,
                worm_bucket_uri  TEXT,
                updated_at_unix  INTEGER NOT NULL
            );
            "#,
        )?;
        Ok(store)
    }

    fn conn(&self) -> Result<Connection, EvidenceError> {
        if let Some(parent) = self.db_path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let conn = Connection::open(&self.db_path)?;
        conn.busy_timeout(BUSY_TIMEOUT)?;
        Ok(conn)
    }

    fn expire_stale(&self, conn: &Connection, now_unix: u64) -> Result<(), EvidenceError> {
        conn.execute(
            "UPDATE oversight_queue SET state = 'expired' \
             WHERE state IN ('pending', 'acknowledged') AND expires_at_unix <= ?1",
            params![now_unix as i64],
        )?;
        Ok(())
    }

    fn row_to_oversight(row: &rusqlite::Row<'_>) -> rusqlite::Result<OversightItem> {
        let state_str: String = row.get(6)?;
        Ok(OversightItem {
            interrupt_id: row.get(0)?,
            thread_id: row.get(1)?,
            system_id: row.get(2)?,
            correlation_id: row.get(3)?,
            trigger_receipt_id: row.get(4)?,
            requires_dual_control: row.get::<_, i64>(5)? != 0,
            state: OversightState::from_str_value(&state_str).unwrap_or(OversightState::Expired),
            tool_kind: row.get(7)?,
            target_rel: row.get(8)?,
            params_hash_hex: row.get(9)?,
            dissent: row.get(10)?,
            policy_verdict: row.get(11)?,
            rule_id: row.get(12)?,
            agent_rationale: row.get(13)?,
            reviewer_note: row.get(14)?,
            first_reviewer: row.get(15)?,
            second_reviewer: row.get(16)?,
            decision_kind: row.get(17)?,
            justification: row.get(18)?,
            expires_at_unix: row.get::<_, i64>(19)? as u64,
            created_at_unix: row.get::<_, i64>(20)? as u64,
            decided_at_unix: row.get::<_, Option<i64>>(21)?.map(|v| v as u64),
            receipt_id: row.get(22)?,
        })
    }
}

fn parse_retention_class(s: &str) -> RetentionClass {
    match s {
        "six_months" => RetentionClass::SixMonths,
        "six_years" => RetentionClass::SixYears,
        _ => RetentionClass::TenYears,
    }
}

impl EvidenceStore for SqliteEvidenceStore {
    fn upsert_system(&self, record: &AiSystemRecord) -> Result<(), EvidenceError> {
        let conn = self.conn()?;
        let body_json = serde_json::to_string(record)?;
        let annex_iii = record
            .assessment_6_3
            .as_ref()
            .and_then(|a| a.annex_iii_point.as_deref());
        let profiling = record
            .assessment_6_3
            .as_ref()
            .is_some_and(|a| a.performs_profiling);
        let blocked = record.blocked_deploy || record.risk_tier == RiskTier::Prohibited;
        conn.execute(
            "INSERT INTO ai_systems \
             (system_id, version, name, role, risk_tier, annex_iii_point, performs_profiling, \
              retention_class, blocked_deploy, receipt_id, body_json, updated_at_unix) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12) \
             ON CONFLICT(system_id, version) DO UPDATE SET \
              name = excluded.name, role = excluded.role, risk_tier = excluded.risk_tier, \
              annex_iii_point = excluded.annex_iii_point, performs_profiling = excluded.performs_profiling, \
              retention_class = excluded.retention_class, blocked_deploy = excluded.blocked_deploy, \
              receipt_id = excluded.receipt_id, body_json = excluded.body_json, \
              updated_at_unix = excluded.updated_at_unix",
            params![
                record.system_id,
                record.version,
                record.name,
                record.role.as_str(),
                record.risk_tier.as_str(),
                annex_iii,
                i64::from(profiling),
                record.retention_class.as_str(),
                i64::from(blocked),
                record.receipt_id,
                body_json,
                record.updated_at_unix as i64,
            ],
        )?;
        Ok(())
    }

    fn get_system(&self, system_id: &str) -> Result<Option<AiSystemRecord>, EvidenceError> {
        let conn = self.conn()?;
        let body: Option<String> = conn
            .query_row(
                "SELECT body_json FROM ai_systems WHERE system_id = ?1 \
                 ORDER BY updated_at_unix DESC, version DESC LIMIT 1",
                params![system_id],
                |r| r.get(0),
            )
            .optional()?;
        match body {
            Some(raw) => Ok(Some(serde_json::from_str(&raw)?)),
            None => Ok(None),
        }
    }

    fn list_system_versions(&self, system_id: &str) -> Result<Vec<AiSystemRecord>, EvidenceError> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(
            "SELECT body_json FROM ai_systems WHERE system_id = ?1 \
             ORDER BY updated_at_unix DESC, version DESC",
        )?;
        let rows = stmt.query_map(params![system_id], |r| r.get::<_, String>(0))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(serde_json::from_str(&row?)?);
        }
        Ok(out)
    }

    fn list_systems(&self, filter: &SystemFilter) -> Result<Vec<AiSystemRecord>, EvidenceError> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(
            "SELECT body_json FROM ai_systems ORDER BY system_id ASC, updated_at_unix DESC, version DESC",
        )?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        let mut seen = std::collections::BTreeSet::new();
        let mut out = Vec::new();
        for row in rows {
            let rec: AiSystemRecord = serde_json::from_str(&row?)?;
            if !seen.insert(rec.system_id.clone()) {
                continue;
            }
            if let Some(tier) = filter.risk_tier {
                if rec.risk_tier != tier {
                    continue;
                }
            }
            if let Some(role) = filter.role {
                if rec.role != role {
                    continue;
                }
            }
            out.push(rec);
        }
        Ok(out)
    }

    fn index_protocol_event(&self, row: &IndexedProtocolEvent) -> Result<(), EvidenceError> {
        let conn = self.conn()?;
        conn.execute(
            "INSERT OR IGNORE INTO protocol_events_idx \
             (receipt_id, system_id, system_version, correlation_id, trace_id, parent_event_id, \
              protocol, event_type, outcome, seq, occurred_at_unix) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                row.receipt_id,
                row.system_id,
                row.system_version,
                row.correlation_id,
                row.trace_id,
                row.parent_event_id,
                row.protocol,
                row.event_type,
                row.outcome,
                row.seq as i64,
                row.occurred_at_unix as i64,
            ],
        )?;
        Ok(())
    }

    fn query_by_correlation(
        &self,
        correlation_id: &str,
    ) -> Result<Vec<IndexedProtocolEvent>, EvidenceError> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(
            "SELECT receipt_id, system_id, system_version, correlation_id, trace_id, \
                    parent_event_id, protocol, event_type, outcome, seq, occurred_at_unix \
             FROM protocol_events_idx WHERE correlation_id = ?1 \
             ORDER BY occurred_at_unix ASC, seq ASC",
        )?;
        let rows = stmt.query_map(params![correlation_id], |r| {
            Ok(IndexedProtocolEvent {
                receipt_id: r.get(0)?,
                system_id: r.get(1)?,
                system_version: r.get(2)?,
                correlation_id: r.get(3)?,
                trace_id: r.get(4)?,
                parent_event_id: r.get(5)?,
                protocol: r.get(6)?,
                event_type: r.get(7)?,
                outcome: r.get(8)?,
                seq: r.get::<_, i64>(9)? as u64,
                occurred_at_unix: r.get::<_, i64>(10)? as u64,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    fn enqueue_oversight(&self, item: &OversightItem) -> Result<(), EvidenceError> {
        let conn = self.conn()?;
        conn.execute(
            "INSERT INTO oversight_queue \
             (interrupt_id, thread_id, system_id, correlation_id, trigger_receipt_id, \
              requires_dual_ctrl, state, tool_kind, target_rel, params_hash_hex, dissent, \
              policy_verdict, rule_id, agent_rationale, reviewer_note, first_reviewer, \
              second_reviewer, decision_kind, justification, expires_at_unix, created_at_unix, \
              decided_at_unix, receipt_id) \
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22,?23)",
            params![
                item.interrupt_id,
                item.thread_id,
                item.system_id,
                item.correlation_id,
                item.trigger_receipt_id,
                i64::from(item.requires_dual_control),
                item.state.as_str(),
                item.tool_kind,
                item.target_rel,
                item.params_hash_hex,
                item.dissent,
                item.policy_verdict,
                item.rule_id,
                item.agent_rationale,
                item.reviewer_note,
                item.first_reviewer,
                item.second_reviewer,
                item.decision_kind,
                item.justification,
                item.expires_at_unix as i64,
                item.created_at_unix as i64,
                item.decided_at_unix.map(|v| v as i64),
                item.receipt_id,
            ],
        )?;
        Ok(())
    }

    fn get_oversight(&self, interrupt_id: &str) -> Result<Option<OversightItem>, EvidenceError> {
        let conn = self.conn()?;
        let row = conn
            .query_row(
                "SELECT interrupt_id, thread_id, system_id, correlation_id, trigger_receipt_id, \
                        requires_dual_ctrl, state, tool_kind, target_rel, params_hash_hex, dissent, \
                        policy_verdict, rule_id, agent_rationale, reviewer_note, first_reviewer, \
                        second_reviewer, decision_kind, justification, expires_at_unix, \
                        created_at_unix, decided_at_unix, receipt_id \
                 FROM oversight_queue WHERE interrupt_id = ?1",
                params![interrupt_id],
                Self::row_to_oversight,
            )
            .optional()?;
        Ok(row)
    }

    fn update_oversight(&self, item: &OversightItem) -> Result<(), EvidenceError> {
        let conn = self.conn()?;
        let changed = conn.execute(
            "UPDATE oversight_queue SET \
             state = ?2, reviewer_note = ?3, first_reviewer = ?4, second_reviewer = ?5, \
             decision_kind = ?6, justification = ?7, decided_at_unix = ?8, receipt_id = ?9 \
             WHERE interrupt_id = ?1",
            params![
                item.interrupt_id,
                item.state.as_str(),
                item.reviewer_note,
                item.first_reviewer,
                item.second_reviewer,
                item.decision_kind,
                item.justification,
                item.decided_at_unix.map(|v| v as i64),
                item.receipt_id,
            ],
        )?;
        if changed == 0 {
            return Err(EvidenceError::NotFound(item.interrupt_id.clone()));
        }
        Ok(())
    }

    fn list_oversight(
        &self,
        state: Option<OversightState>,
        now_unix: u64,
    ) -> Result<Vec<OversightItem>, EvidenceError> {
        let conn = self.conn()?;
        self.expire_stale(&conn, now_unix)?;
        let mut out = Vec::new();
        if let Some(st) = state {
            let mut stmt = conn.prepare(
                "SELECT interrupt_id, thread_id, system_id, correlation_id, trigger_receipt_id, \
                        requires_dual_ctrl, state, tool_kind, target_rel, params_hash_hex, dissent, \
                        policy_verdict, rule_id, agent_rationale, reviewer_note, first_reviewer, \
                        second_reviewer, decision_kind, justification, expires_at_unix, \
                        created_at_unix, decided_at_unix, receipt_id \
                 FROM oversight_queue WHERE state = ?1 ORDER BY created_at_unix DESC",
            )?;
            let rows = stmt.query_map(params![st.as_str()], Self::row_to_oversight)?;
            for row in rows {
                out.push(row?);
            }
        } else {
            let mut stmt = conn.prepare(
                "SELECT interrupt_id, thread_id, system_id, correlation_id, trigger_receipt_id, \
                        requires_dual_ctrl, state, tool_kind, target_rel, params_hash_hex, dissent, \
                        policy_verdict, rule_id, agent_rationale, reviewer_note, first_reviewer, \
                        second_reviewer, decision_kind, justification, expires_at_unix, \
                        created_at_unix, decided_at_unix, receipt_id \
                 FROM oversight_queue ORDER BY created_at_unix DESC",
            )?;
            let rows = stmt.query_map([], Self::row_to_oversight)?;
            for row in rows {
                out.push(row?);
            }
        }
        Ok(out)
    }

    fn list_oversight_by_thread(
        &self,
        thread_id: &str,
        now_unix: u64,
    ) -> Result<Vec<OversightItem>, EvidenceError> {
        let conn = self.conn()?;
        self.expire_stale(&conn, now_unix)?;
        let mut stmt = conn.prepare(
            "SELECT interrupt_id, thread_id, system_id, correlation_id, trigger_receipt_id, \
                    requires_dual_ctrl, state, tool_kind, target_rel, params_hash_hex, dissent, \
                    policy_verdict, rule_id, agent_rationale, reviewer_note, first_reviewer, \
                    second_reviewer, decision_kind, justification, expires_at_unix, \
                    created_at_unix, decided_at_unix, receipt_id \
             FROM oversight_queue WHERE thread_id = ?1 ORDER BY created_at_unix ASC",
        )?;
        let rows = stmt.query_map(params![thread_id], Self::row_to_oversight)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    fn count_open_oversight_in_thread(&self, thread_id: &str) -> Result<usize, EvidenceError> {
        let conn = self.conn()?;
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM oversight_queue \
             WHERE thread_id = ?1 AND state IN ('pending', 'acknowledged')",
            params![thread_id],
            |r| r.get(0),
        )?;
        Ok(count.max(0) as usize)
    }

    fn record_change_envelope(&self, env: &ChangeEnvelopeRecord) -> Result<(), EvidenceError> {
        let conn = self.conn()?;
        let body_json = serde_json::to_string(env)?;
        conn.execute(
            "INSERT INTO change_envelopes \
             (envelope_id, system_id, system_version, baseline_bps, allowed_delta_bps, \
              receipt_id, body_json, created_at_unix) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8) \
             ON CONFLICT(envelope_id) DO UPDATE SET \
              system_version = excluded.system_version, baseline_bps = excluded.baseline_bps, \
              allowed_delta_bps = excluded.allowed_delta_bps, receipt_id = excluded.receipt_id, \
              body_json = excluded.body_json, created_at_unix = excluded.created_at_unix",
            params![
                env.payload.envelope_id,
                env.payload.system_id,
                env.payload.system_version,
                i64::from(env.payload.baseline_metric_bps),
                i64::from(env.payload.allowed_metric_delta_bps),
                env.receipt_id,
                body_json,
                env.created_at_unix as i64,
            ],
        )?;
        Ok(())
    }

    fn get_change_envelope(
        &self,
        envelope_id: &str,
    ) -> Result<Option<ChangeEnvelopeRecord>, EvidenceError> {
        let conn = self.conn()?;
        let body: Option<String> = conn
            .query_row(
                "SELECT body_json FROM change_envelopes WHERE envelope_id = ?1",
                params![envelope_id],
                |r| r.get(0),
            )
            .optional()?;
        match body {
            Some(raw) => Ok(Some(serde_json::from_str(&raw)?)),
            None => Ok(None),
        }
    }

    fn list_change_envelopes(
        &self,
        system_id: Option<&str>,
    ) -> Result<Vec<ChangeEnvelopeRecord>, EvidenceError> {
        let conn = self.conn()?;
        let mut out = Vec::new();
        if let Some(sid) = system_id {
            let mut stmt = conn.prepare(
                "SELECT body_json FROM change_envelopes WHERE system_id = ?1 \
                 ORDER BY created_at_unix DESC",
            )?;
            let rows = stmt.query_map(params![sid], |r| r.get::<_, String>(0))?;
            for row in rows {
                out.push(serde_json::from_str(&row?)?);
            }
        } else {
            let mut stmt = conn
                .prepare("SELECT body_json FROM change_envelopes ORDER BY created_at_unix DESC")?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
            for row in rows {
                out.push(serde_json::from_str(&row?)?);
            }
        }
        Ok(out)
    }

    fn record_test_report(&self, report: &TestReportRecord) -> Result<(), EvidenceError> {
        let conn = self.conn()?;
        let body_json = serde_json::to_string(report)?;
        conn.execute(
            "INSERT INTO test_reports \
             (receipt_id, system_id, system_version, envelope_id, within_envelope, \
              bias_passed, robust_passed, executed_at_unix, body_json) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                report.receipt_id,
                report.payload.system_id,
                report.payload.system_version,
                report.payload.envelope_id,
                report.payload.within_envelope.map(i64::from),
                i64::from(report.payload.bias_check_passed),
                i64::from(report.payload.robustness_check_passed),
                report.payload.executed_at_unix as i64,
                body_json,
            ],
        )?;
        Ok(())
    }

    fn list_test_reports(
        &self,
        system_id: Option<&str>,
    ) -> Result<Vec<TestReportRecord>, EvidenceError> {
        let conn = self.conn()?;
        let mut out = Vec::new();
        if let Some(sid) = system_id {
            let mut stmt = conn.prepare(
                "SELECT body_json FROM test_reports WHERE system_id = ?1 \
                 ORDER BY executed_at_unix DESC",
            )?;
            let rows = stmt.query_map(params![sid], |r| r.get::<_, String>(0))?;
            for row in rows {
                out.push(serde_json::from_str(&row?)?);
            }
        } else {
            let mut stmt =
                conn.prepare("SELECT body_json FROM test_reports ORDER BY executed_at_unix DESC")?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
            for row in rows {
                out.push(serde_json::from_str(&row?)?);
            }
        }
        Ok(out)
    }

    fn record_retention_policy(
        &self,
        policy: &EvidenceRetentionPolicy,
    ) -> Result<(), EvidenceError> {
        let conn = self.conn()?;
        let existing: Option<(String, i64)> = conn
            .query_row(
                "SELECT retention_class, min_retain_until FROM retention_policies WHERE system_id = ?1",
                params![policy.system_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        if let Some((prev_class, prev_until)) = existing {
            let prev = parse_retention_class(&prev_class);
            if policy.retention_class.rank() < prev.rank() {
                return Err(EvidenceError::Invariant(
                    "retention_class cannot be shortened".to_owned(),
                ));
            }
            if policy.min_retain_until_unix < prev_until as u64 {
                return Err(EvidenceError::Invariant(
                    "min_retain_until_unix cannot be shortened".to_owned(),
                ));
            }
        }
        conn.execute(
            "INSERT INTO retention_policies \
             (system_id, retention_class, min_retain_until, worm_bucket_uri, updated_at_unix) \
             VALUES (?1, ?2, ?3, ?4, ?5) \
             ON CONFLICT(system_id) DO UPDATE SET \
              retention_class = excluded.retention_class, \
              min_retain_until = excluded.min_retain_until, \
              worm_bucket_uri = excluded.worm_bucket_uri, \
              updated_at_unix = excluded.updated_at_unix",
            params![
                policy.system_id,
                policy.retention_class.as_str(),
                policy.min_retain_until_unix as i64,
                policy.worm_bucket_uri,
                policy.updated_at_unix as i64,
            ],
        )?;
        Ok(())
    }

    fn get_retention_policy(
        &self,
        system_id: &str,
    ) -> Result<Option<EvidenceRetentionPolicy>, EvidenceError> {
        let conn = self.conn()?;
        let row = conn
            .query_row(
                "SELECT system_id, retention_class, min_retain_until, worm_bucket_uri, updated_at_unix \
                 FROM retention_policies WHERE system_id = ?1",
                params![system_id],
                |r| {
                    Ok(EvidenceRetentionPolicy {
                        system_id: r.get(0)?,
                        retention_class: parse_retention_class(&r.get::<_, String>(1)?),
                        min_retain_until_unix: r.get::<_, i64>(2)? as u64,
                        worm_bucket_uri: r.get(3)?,
                        updated_at_unix: r.get::<_, i64>(4)? as u64,
                    })
                },
            )
            .optional()?;
        Ok(row)
    }

    fn list_retention_policies(&self) -> Result<Vec<EvidenceRetentionPolicy>, EvidenceError> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(
            "SELECT system_id, retention_class, min_retain_until, worm_bucket_uri, updated_at_unix \
             FROM retention_policies ORDER BY system_id ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(EvidenceRetentionPolicy {
                system_id: r.get(0)?,
                retention_class: parse_retention_class(&r.get::<_, String>(1)?),
                min_retain_until_unix: r.get::<_, i64>(2)? as u64,
                worm_bucket_uri: r.get(3)?,
                updated_at_unix: r.get::<_, i64>(4)? as u64,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    fn metrics_snapshot(&self, now_unix: u64) -> Result<EvidenceMetrics, EvidenceError> {
        let conn = self.conn()?;
        self.expire_stale(&conn, now_unix)?;
        let systems = self.list_systems(&SystemFilter::default())?;
        let systems_total = systems.len() as u64;
        let systems_missing_assessment = systems
            .iter()
            .filter(|s| s.assessment_6_3.is_none())
            .count() as u64;
        let systems_blocked_prohibited = systems
            .iter()
            .filter(|s| s.blocked_deploy || s.risk_tier == RiskTier::Prohibited)
            .count() as u64;
        let protocol_events_total: i64 =
            conn.query_row("SELECT COUNT(*) FROM protocol_events_idx", [], |r| r.get(0))?;
        let count_state = |st: &str| -> Result<u64, EvidenceError> {
            let n: i64 = conn.query_row(
                "SELECT COUNT(*) FROM oversight_queue WHERE state = ?1",
                params![st],
                |r| r.get(0),
            )?;
            Ok(n.max(0) as u64)
        };
        let pending_interrupts = count_state("pending")?;
        let acknowledged_interrupts = count_state("acknowledged")?;
        let expired_interrupts = count_state("expired")?;
        let resolved_interrupts = count_state("resolved")?;
        let overridden_interrupts: i64 = conn.query_row(
            "SELECT COUNT(*) FROM oversight_queue \
             WHERE state = 'resolved' AND decision_kind IN ('reject', 'edit', 'escalate')",
            [],
            |r| r.get(0),
        )?;
        let override_rate_bps = ((overridden_interrupts.max(0) as u64) * 10_000)
            .checked_div(resolved_interrupts)
            .unwrap_or(0) as u32;
        let out_of_envelope_tests: i64 = conn.query_row(
            "SELECT COUNT(*) FROM test_reports WHERE within_envelope = 0",
            [],
            |r| r.get(0),
        )?;
        Ok(EvidenceMetrics {
            systems_total,
            systems_missing_assessment,
            systems_blocked_prohibited,
            protocol_events_total: protocol_events_total.max(0) as u64,
            pending_interrupts,
            acknowledged_interrupts,
            expired_interrupts,
            resolved_interrupts,
            overridden_interrupts: overridden_interrupts.max(0) as u64,
            override_rate_bps,
            out_of_envelope_tests: out_of_envelope_tests.max(0) as u64,
        })
    }

    fn rebuild_from_log(&self, log_path: &Path) -> Result<RebuildStats, EvidenceError> {
        let mut stats = RebuildStats::default();
        if !log_path.is_file() {
            return Ok(stats);
        }
        let receipts = crate::bundle::read_receipts(log_path)
            .map_err(|err| EvidenceError::Invariant(err.to_string()))?;
        stats.scanned_receipts = receipts.len();
        for signed in receipts {
            let kind_code = signed
                .receipt
                .get("finalOutcome")
                .and_then(|o| o.get("kindCode"))
                .and_then(serde_json::Value::as_u64);
            if let Some(code) = kind_code {
                if (8..=13).contains(&code) {
                    stats.evidence_receipts += 1;
                }
            }
        }
        Ok(stats)
    }
}
