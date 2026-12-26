//! PostgreSQL + Row-Level Security implementation of [`EvidenceStore`]
//! (`--features postgres`).
//!
//! Every operation runs inside a short transaction that executes
//! `SELECT set_config('nexus.tenant_id', $1, true)`, binding all reads and
//! writes to the PostgreSQL `tenant_isolation` RLS policies defined in
//! `src/ha/migrations/0002_evidence_plane.sql`.

use std::future::Future;
use std::path::Path;

use deadpool_postgres::{Pool, Transaction};
use tokio_postgres::Row;

use crate::evidence::schema::{
    AiSystemRecord, ChangeEnvelopeRecord, EvidenceMetrics, EvidenceRetentionPolicy,
    IndexedProtocolEvent, OversightItem, OversightState, RetentionClass, RiskTier,
    TestReportRecord,
};
use crate::evidence::{EvidenceError, EvidenceStore, RebuildStats, SystemFilter};

/// PostgreSQL-backed tenant-scoped implementation of [`EvidenceStore`].
#[derive(Clone)]
pub struct PostgresEvidenceStore {
    pool: Pool,
    tenant_id: String,
}

impl PostgresEvidenceStore {
    /// Binds a store instance to `pool` and a single validated `tenant_id`.
    #[must_use]
    pub fn new(pool: Pool, tenant_id: impl Into<String>) -> Self {
        Self {
            pool,
            tenant_id: tenant_id.into(),
        }
    }

    /// Executes an async PostgreSQL operation safely from sync [`EvidenceStore`]
    /// methods whether invoked inside or outside an active Tokio runtime.
    fn run_sync<T, F, Fut>(&self, op: F) -> Result<T, EvidenceError>
    where
        T: Send + 'static,
        F: FnOnce(Pool, String) -> Fut + Send + 'static,
        Fut: Future<Output = Result<T, EvidenceError>> + Send + 'static,
    {
        let pool = self.pool.clone();
        let tenant = self.tenant_id.clone();
        if let Ok(handle) = tokio::runtime::Handle::try_current() {
            match handle.runtime_flavor() {
                tokio::runtime::RuntimeFlavor::MultiThread => {
                    tokio::task::block_in_place(|| handle.block_on(op(pool, tenant)))
                }
                _ => Err(EvidenceError::Backend(
                    "PostgresEvidenceStore sync bridge requires a multi-thread Tokio runtime"
                        .to_owned(),
                )),
            }
        } else {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|e| EvidenceError::Backend(format!("tokio runtime init failed: {e}")))?;
            rt.block_on(op(pool, tenant))
        }
    }
}

async fn begin_tenant_tx<'a>(
    client: &'a mut deadpool_postgres::Client,
    tenant_id: &str,
) -> Result<Transaction<'a>, EvidenceError> {
    let tx = client
        .transaction()
        .await
        .map_err(|e| EvidenceError::Backend(e.to_string()))?;
    tx.execute(
        "SELECT set_config('nexus.tenant_id', $1, true)",
        &[&tenant_id],
    )
    .await
    .map_err(|e| EvidenceError::Backend(e.to_string()))?;
    Ok(tx)
}

fn pg_err(err: impl std::fmt::Display) -> EvidenceError {
    EvidenceError::Backend(err.to_string())
}

fn parse_retention_class(s: &str) -> RetentionClass {
    match s {
        "six_years" => RetentionClass::SixYears,
        "ten_years" => RetentionClass::TenYears,
        _ => RetentionClass::SixMonths,
    }
}

fn oversight_from_row(r: &Row) -> OversightItem {
    let state_s: String = r.get(6);
    OversightItem {
        interrupt_id: r.get(0),
        thread_id: r.get(1),
        system_id: r.get(2),
        correlation_id: r.get(3),
        trigger_receipt_id: r.get(4),
        requires_dual_control: r.get(5),
        state: OversightState::from_str_value(&state_s).unwrap_or(OversightState::Pending),
        tool_kind: r.get(7),
        target_rel: r.get(8),
        params_hash_hex: r.get(9),
        dissent: r.get(10),
        policy_verdict: r.get(11),
        rule_id: r.get(12),
        agent_rationale: r.get(13),
        reviewer_note: r.get(14),
        first_reviewer: r.get(15),
        second_reviewer: r.get(16),
        decision_kind: r.get(17),
        justification: r.get(18),
        expires_at_unix: r.get::<_, i64>(19) as u64,
        created_at_unix: r.get::<_, i64>(20) as u64,
        decided_at_unix: r.get::<_, Option<i64>>(21).map(|v| v as u64),
        receipt_id: r.get(22),
    }
}

const OVERSIGHT_SELECT_COLS: &str =
    "interrupt_id, thread_id, system_id, correlation_id, trigger_receipt_id, \
     requires_dual_ctrl, state, tool_kind, target_rel, params_hash_hex, dissent, \
     policy_verdict, rule_id, agent_rationale, reviewer_note, first_reviewer, \
     second_reviewer, decision_kind, justification, expires_at_unix, created_at_unix, \
     decided_at_unix, receipt_id";

async fn expire_stale_tx(tx: &Transaction<'_>, now_unix: u64) -> Result<(), EvidenceError> {
    tx.execute(
        "UPDATE oversight_queue SET state = 'expired' \
         WHERE state IN ('pending', 'acknowledged') AND expires_at_unix <= $1",
        &[&(now_unix as i64)],
    )
    .await
    .map_err(pg_err)?;
    Ok(())
}

impl EvidenceStore for PostgresEvidenceStore {
    fn upsert_system(&self, record: &AiSystemRecord) -> Result<(), EvidenceError> {
        let rec = record.clone();
        let body_json = serde_json::to_value(&rec)?;
        self.run_sync(move |pool, tenant| async move {
            let mut client = pool.get().await.map_err(pg_err)?;
            let tx = begin_tenant_tx(&mut client, &tenant).await?;
            let annex_iii = rec
                .assessment_6_3
                .as_ref()
                .and_then(|a| a.annex_iii_point.clone());
            let profiling = rec
                .assessment_6_3
                .as_ref()
                .is_some_and(|a| a.performs_profiling);
            let blocked = rec.blocked_deploy || rec.risk_tier == RiskTier::Prohibited;
            tx.execute(
                "INSERT INTO ai_systems \
                 (tenant_id, system_id, version, name, role, risk_tier, annex_iii_point, \
                  performs_profiling, retention_class, blocked_deploy, receipt_id, body_json, updated_at_unix) \
                 VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13) \
                 ON CONFLICT (tenant_id, system_id, version) DO UPDATE SET \
                  name = EXCLUDED.name, role = EXCLUDED.role, risk_tier = EXCLUDED.risk_tier, \
                  annex_iii_point = EXCLUDED.annex_iii_point, performs_profiling = EXCLUDED.performs_profiling, \
                  retention_class = EXCLUDED.retention_class, blocked_deploy = EXCLUDED.blocked_deploy, \
                  receipt_id = EXCLUDED.receipt_id, body_json = EXCLUDED.body_json, \
                  updated_at_unix = EXCLUDED.updated_at_unix",
                &[
                    &tenant,
                    &rec.system_id,
                    &rec.version,
                    &rec.name,
                    &rec.role.as_str(),
                    &rec.risk_tier.as_str(),
                    &annex_iii,
                    &profiling,
                    &rec.retention_class.as_str(),
                    &blocked,
                    &rec.receipt_id,
                    &body_json,
                    &(rec.updated_at_unix as i64),
                ],
            )
            .await
            .map_err(pg_err)?;
            tx.commit().await.map_err(pg_err)?;
            Ok(())
        })
    }

    fn get_system(&self, system_id: &str) -> Result<Option<AiSystemRecord>, EvidenceError> {
        let sid = system_id.to_owned();
        self.run_sync(move |pool, tenant| async move {
            let mut client = pool.get().await.map_err(pg_err)?;
            let tx = begin_tenant_tx(&mut client, &tenant).await?;
            let row = tx
                .query_opt(
                    "SELECT body_json FROM ai_systems WHERE system_id = $1 \
                     ORDER BY updated_at_unix DESC, version DESC LIMIT 1",
                    &[&sid],
                )
                .await
                .map_err(pg_err)?;
            tx.commit().await.map_err(pg_err)?;
            match row {
                Some(r) => Ok(Some(serde_json::from_value(r.get(0))?)),
                None => Ok(None),
            }
        })
    }

    fn list_system_versions(&self, system_id: &str) -> Result<Vec<AiSystemRecord>, EvidenceError> {
        let sid = system_id.to_owned();
        self.run_sync(move |pool, tenant| async move {
            let mut client = pool.get().await.map_err(pg_err)?;
            let tx = begin_tenant_tx(&mut client, &tenant).await?;
            let rows = tx
                .query(
                    "SELECT body_json FROM ai_systems WHERE system_id = $1 \
                     ORDER BY updated_at_unix DESC, version DESC",
                    &[&sid],
                )
                .await
                .map_err(pg_err)?;
            tx.commit().await.map_err(pg_err)?;
            let mut out = Vec::with_capacity(rows.len());
            for r in rows {
                out.push(serde_json::from_value(r.get(0))?);
            }
            Ok(out)
        })
    }

    fn list_systems(&self, filter: &SystemFilter) -> Result<Vec<AiSystemRecord>, EvidenceError> {
        let filter = filter.clone();
        self.run_sync(move |pool, tenant| async move {
            let mut client = pool.get().await.map_err(pg_err)?;
            let tx = begin_tenant_tx(&mut client, &tenant).await?;
            let rows = tx
                .query(
                    "SELECT DISTINCT ON (system_id) body_json FROM ai_systems \
                     ORDER BY system_id, updated_at_unix DESC, version DESC",
                    &[],
                )
                .await
                .map_err(pg_err)?;
            tx.commit().await.map_err(pg_err)?;
            let mut out = Vec::new();
            for r in rows {
                let rec: AiSystemRecord = serde_json::from_value(r.get(0))?;
                if filter.risk_tier.is_some_and(|t| rec.risk_tier != t) {
                    continue;
                }
                if filter.role.is_some_and(|role| rec.role != role) {
                    continue;
                }
                out.push(rec);
            }
            Ok(out)
        })
    }

    fn index_protocol_event(&self, row: &IndexedProtocolEvent) -> Result<(), EvidenceError> {
        let ev = row.clone();
        self.run_sync(move |pool, tenant| async move {
            let mut client = pool.get().await.map_err(pg_err)?;
            let tx = begin_tenant_tx(&mut client, &tenant).await?;
            tx.execute(
                "INSERT INTO protocol_events_idx \
                 (tenant_id, receipt_id, system_id, system_version, correlation_id, trace_id, \
                  parent_event_id, protocol, event_type, outcome, seq, occurred_at_unix) \
                 VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12) \
                 ON CONFLICT (tenant_id, receipt_id) DO NOTHING",
                &[
                    &tenant,
                    &ev.receipt_id,
                    &ev.system_id,
                    &ev.system_version,
                    &ev.correlation_id,
                    &ev.trace_id,
                    &ev.parent_event_id,
                    &ev.protocol,
                    &ev.event_type,
                    &ev.outcome,
                    &(ev.seq as i64),
                    &(ev.occurred_at_unix as i64),
                ],
            )
            .await
            .map_err(pg_err)?;
            tx.commit().await.map_err(pg_err)?;
            Ok(())
        })
    }

    fn query_by_correlation(
        &self,
        correlation_id: &str,
    ) -> Result<Vec<IndexedProtocolEvent>, EvidenceError> {
        let cid = correlation_id.to_owned();
        self.run_sync(move |pool, tenant| async move {
            let mut client = pool.get().await.map_err(pg_err)?;
            let tx = begin_tenant_tx(&mut client, &tenant).await?;
            let rows = tx
                .query(
                    "SELECT receipt_id, system_id, system_version, correlation_id, trace_id, \
                     parent_event_id, protocol, event_type, outcome, seq, occurred_at_unix \
                     FROM protocol_events_idx WHERE correlation_id = $1 \
                     ORDER BY occurred_at_unix ASC, seq ASC",
                    &[&cid],
                )
                .await
                .map_err(pg_err)?;
            tx.commit().await.map_err(pg_err)?;
            Ok(rows
                .into_iter()
                .map(|r| IndexedProtocolEvent {
                    receipt_id: r.get(0),
                    system_id: r.get(1),
                    system_version: r.get(2),
                    correlation_id: r.get(3),
                    trace_id: r.get(4),
                    parent_event_id: r.get(5),
                    protocol: r.get(6),
                    event_type: r.get(7),
                    outcome: r.get(8),
                    seq: r.get::<_, i64>(9) as u64,
                    occurred_at_unix: r.get::<_, i64>(10) as u64,
                })
                .collect())
        })
    }

    fn enqueue_oversight(&self, item: &OversightItem) -> Result<(), EvidenceError> {
        let item = item.clone();
        self.run_sync(move |pool, tenant| async move {
            let mut client = pool.get().await.map_err(pg_err)?;
            let tx = begin_tenant_tx(&mut client, &tenant).await?;
            tx.execute(
                "INSERT INTO oversight_queue \
                 (tenant_id, interrupt_id, thread_id, system_id, correlation_id, trigger_receipt_id, \
                  requires_dual_ctrl, state, tool_kind, target_rel, params_hash_hex, dissent, \
                  policy_verdict, rule_id, agent_rationale, reviewer_note, first_reviewer, \
                  second_reviewer, decision_kind, justification, expires_at_unix, created_at_unix, \
                  decided_at_unix, receipt_id) \
                 VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,$20,$21,$22,$23,$24)",
                &[
                    &tenant,
                    &item.interrupt_id,
                    &item.thread_id,
                    &item.system_id,
                    &item.correlation_id,
                    &item.trigger_receipt_id,
                    &item.requires_dual_control,
                    &item.state.as_str(),
                    &item.tool_kind,
                    &item.target_rel,
                    &item.params_hash_hex,
                    &item.dissent,
                    &item.policy_verdict,
                    &item.rule_id,
                    &item.agent_rationale,
                    &item.reviewer_note,
                    &item.first_reviewer,
                    &item.second_reviewer,
                    &item.decision_kind,
                    &item.justification,
                    &(item.expires_at_unix as i64),
                    &(item.created_at_unix as i64),
                    &item.decided_at_unix.map(|v| v as i64),
                    &item.receipt_id,
                ],
            )
            .await
            .map_err(pg_err)?;
            tx.commit().await.map_err(pg_err)?;
            Ok(())
        })
    }

    fn get_oversight(&self, interrupt_id: &str) -> Result<Option<OversightItem>, EvidenceError> {
        let id = interrupt_id.to_owned();
        self.run_sync(move |pool, tenant| async move {
            let mut client = pool.get().await.map_err(pg_err)?;
            let tx = begin_tenant_tx(&mut client, &tenant).await?;
            let sql = format!(
                "SELECT {OVERSIGHT_SELECT_COLS} FROM oversight_queue WHERE interrupt_id = $1"
            );
            let row = tx.query_opt(&sql, &[&id]).await.map_err(pg_err)?;
            tx.commit().await.map_err(pg_err)?;
            Ok(row.as_ref().map(oversight_from_row))
        })
    }

    fn update_oversight(&self, item: &OversightItem) -> Result<(), EvidenceError> {
        let item = item.clone();
        self.run_sync(move |pool, tenant| async move {
            let mut client = pool.get().await.map_err(pg_err)?;
            let tx = begin_tenant_tx(&mut client, &tenant).await?;
            let updated = tx
                .execute(
                    "UPDATE oversight_queue SET \
                     state = $1, reviewer_note = $2, first_reviewer = $3, second_reviewer = $4, \
                     decision_kind = $5, justification = $6, decided_at_unix = $7, receipt_id = $8 \
                     WHERE interrupt_id = $9",
                    &[
                        &item.state.as_str(),
                        &item.reviewer_note,
                        &item.first_reviewer,
                        &item.second_reviewer,
                        &item.decision_kind,
                        &item.justification,
                        &item.decided_at_unix.map(|v| v as i64),
                        &item.receipt_id,
                        &item.interrupt_id,
                    ],
                )
                .await
                .map_err(pg_err)?;
            tx.commit().await.map_err(pg_err)?;
            if updated == 0 {
                return Err(EvidenceError::NotFound(item.interrupt_id));
            }
            Ok(())
        })
    }

    fn list_oversight(
        &self,
        state: Option<OversightState>,
        now_unix: u64,
    ) -> Result<Vec<OversightItem>, EvidenceError> {
        self.run_sync(move |pool, tenant| async move {
            let mut client = pool.get().await.map_err(pg_err)?;
            let tx = begin_tenant_tx(&mut client, &tenant).await?;
            expire_stale_tx(&tx, now_unix).await?;
            let rows = match state {
                Some(st) => {
                    let sql = format!(
                        "SELECT {OVERSIGHT_SELECT_COLS} FROM oversight_queue \
                         WHERE state = $1 ORDER BY created_at_unix ASC"
                    );
                    tx.query(&sql, &[&st.as_str()]).await.map_err(pg_err)?
                }
                None => {
                    let sql = format!(
                        "SELECT {OVERSIGHT_SELECT_COLS} FROM oversight_queue \
                         ORDER BY created_at_unix ASC"
                    );
                    tx.query(&sql, &[]).await.map_err(pg_err)?
                }
            };
            tx.commit().await.map_err(pg_err)?;
            Ok(rows.iter().map(oversight_from_row).collect())
        })
    }

    fn list_oversight_by_thread(
        &self,
        thread_id: &str,
        now_unix: u64,
    ) -> Result<Vec<OversightItem>, EvidenceError> {
        let tid = thread_id.to_owned();
        self.run_sync(move |pool, tenant| async move {
            let mut client = pool.get().await.map_err(pg_err)?;
            let tx = begin_tenant_tx(&mut client, &tenant).await?;
            expire_stale_tx(&tx, now_unix).await?;
            let sql = format!(
                "SELECT {OVERSIGHT_SELECT_COLS} FROM oversight_queue \
                 WHERE thread_id = $1 ORDER BY created_at_unix ASC"
            );
            let rows = tx.query(&sql, &[&tid]).await.map_err(pg_err)?;
            tx.commit().await.map_err(pg_err)?;
            Ok(rows.iter().map(oversight_from_row).collect())
        })
    }

    fn count_open_oversight_in_thread(&self, thread_id: &str) -> Result<usize, EvidenceError> {
        let tid = thread_id.to_owned();
        self.run_sync(move |pool, tenant| async move {
            let mut client = pool.get().await.map_err(pg_err)?;
            let tx = begin_tenant_tx(&mut client, &tenant).await?;
            let row = tx
                .query_one(
                    "SELECT COUNT(*) FROM oversight_queue \
                     WHERE thread_id = $1 AND state IN ('pending', 'acknowledged')",
                    &[&tid],
                )
                .await
                .map_err(pg_err)?;
            tx.commit().await.map_err(pg_err)?;
            let n: i64 = row.get(0);
            Ok(n.max(0) as usize)
        })
    }

    fn record_change_envelope(&self, env: &ChangeEnvelopeRecord) -> Result<(), EvidenceError> {
        let env = env.clone();
        let body_json = serde_json::to_value(&env)?;
        self.run_sync(move |pool, tenant| async move {
            let mut client = pool.get().await.map_err(pg_err)?;
            let tx = begin_tenant_tx(&mut client, &tenant).await?;
            tx.execute(
                "INSERT INTO change_envelopes \
                 (tenant_id, envelope_id, system_id, system_version, baseline_bps, \
                  allowed_delta_bps, receipt_id, body_json, created_at_unix) \
                 VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9) \
                 ON CONFLICT (tenant_id, envelope_id) DO UPDATE SET \
                  body_json = EXCLUDED.body_json, receipt_id = EXCLUDED.receipt_id",
                &[
                    &tenant,
                    &env.payload.envelope_id,
                    &env.payload.system_id,
                    &env.payload.system_version,
                    &(env.payload.baseline_metric_bps as i32),
                    &(env.payload.allowed_metric_delta_bps as i32),
                    &env.receipt_id,
                    &body_json,
                    &(env.created_at_unix as i64),
                ],
            )
            .await
            .map_err(pg_err)?;
            tx.commit().await.map_err(pg_err)?;
            Ok(())
        })
    }

    fn get_change_envelope(
        &self,
        envelope_id: &str,
    ) -> Result<Option<ChangeEnvelopeRecord>, EvidenceError> {
        let eid = envelope_id.to_owned();
        self.run_sync(move |pool, tenant| async move {
            let mut client = pool.get().await.map_err(pg_err)?;
            let tx = begin_tenant_tx(&mut client, &tenant).await?;
            let row = tx
                .query_opt(
                    "SELECT body_json FROM change_envelopes WHERE envelope_id = $1",
                    &[&eid],
                )
                .await
                .map_err(pg_err)?;
            tx.commit().await.map_err(pg_err)?;
            match row {
                Some(r) => Ok(Some(serde_json::from_value(r.get(0))?)),
                None => Ok(None),
            }
        })
    }

    fn list_change_envelopes(
        &self,
        system_id: Option<&str>,
    ) -> Result<Vec<ChangeEnvelopeRecord>, EvidenceError> {
        let sid = system_id.map(str::to_owned);
        self.run_sync(move |pool, tenant| async move {
            let mut client = pool.get().await.map_err(pg_err)?;
            let tx = begin_tenant_tx(&mut client, &tenant).await?;
            let rows = match sid {
                Some(s) => tx
                    .query(
                        "SELECT body_json FROM change_envelopes WHERE system_id = $1 \
                         ORDER BY created_at_unix DESC",
                        &[&s],
                    )
                    .await
                    .map_err(pg_err)?,
                None => tx
                    .query(
                        "SELECT body_json FROM change_envelopes ORDER BY created_at_unix DESC",
                        &[],
                    )
                    .await
                    .map_err(pg_err)?,
            };
            tx.commit().await.map_err(pg_err)?;
            let mut out = Vec::with_capacity(rows.len());
            for r in rows {
                out.push(serde_json::from_value(r.get(0))?);
            }
            Ok(out)
        })
    }

    fn record_test_report(&self, report: &TestReportRecord) -> Result<(), EvidenceError> {
        let rep = report.clone();
        let body_json = serde_json::to_value(&rep)?;
        self.run_sync(move |pool, tenant| async move {
            let mut client = pool.get().await.map_err(pg_err)?;
            let tx = begin_tenant_tx(&mut client, &tenant).await?;
            tx.execute(
                "INSERT INTO test_reports \
                 (tenant_id, receipt_id, system_id, system_version, envelope_id, within_envelope, \
                  bias_passed, robust_passed, executed_at_unix, body_json) \
                 VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10) \
                 ON CONFLICT (tenant_id, receipt_id) DO NOTHING",
                &[
                    &tenant,
                    &rep.receipt_id,
                    &rep.payload.system_id,
                    &rep.payload.system_version,
                    &rep.payload.envelope_id,
                    &rep.payload.within_envelope,
                    &rep.payload.bias_check_passed,
                    &rep.payload.robustness_check_passed,
                    &(rep.payload.executed_at_unix as i64),
                    &body_json,
                ],
            )
            .await
            .map_err(pg_err)?;
            tx.commit().await.map_err(pg_err)?;
            Ok(())
        })
    }

    fn list_test_reports(
        &self,
        system_id: Option<&str>,
    ) -> Result<Vec<TestReportRecord>, EvidenceError> {
        let sid = system_id.map(str::to_owned);
        self.run_sync(move |pool, tenant| async move {
            let mut client = pool.get().await.map_err(pg_err)?;
            let tx = begin_tenant_tx(&mut client, &tenant).await?;
            let rows = match sid {
                Some(s) => tx
                    .query(
                        "SELECT body_json FROM test_reports WHERE system_id = $1 \
                         ORDER BY executed_at_unix DESC",
                        &[&s],
                    )
                    .await
                    .map_err(pg_err)?,
                None => tx
                    .query(
                        "SELECT body_json FROM test_reports ORDER BY executed_at_unix DESC",
                        &[],
                    )
                    .await
                    .map_err(pg_err)?,
            };
            tx.commit().await.map_err(pg_err)?;
            let mut out = Vec::with_capacity(rows.len());
            for r in rows {
                out.push(serde_json::from_value(r.get(0))?);
            }
            Ok(out)
        })
    }

    fn record_retention_policy(
        &self,
        policy: &EvidenceRetentionPolicy,
    ) -> Result<(), EvidenceError> {
        let policy = policy.clone();
        self.run_sync(move |pool, tenant| async move {
            let mut client = pool.get().await.map_err(pg_err)?;
            let tx = begin_tenant_tx(&mut client, &tenant).await?;
            if let Some(row) = tx
                .query_opt(
                    "SELECT retention_class, min_retain_until FROM retention_policies \
                     WHERE system_id = $1 FOR UPDATE",
                    &[&policy.system_id],
                )
                .await
                .map_err(pg_err)?
            {
                let prev_class: String = row.get(0);
                let prev_until: i64 = row.get(1);
                if policy.retention_class.rank() < parse_retention_class(&prev_class).rank() {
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
            tx.execute(
                "INSERT INTO retention_policies \
                 (tenant_id, system_id, retention_class, min_retain_until, worm_bucket_uri, updated_at_unix) \
                 VALUES ($1,$2,$3,$4,$5,$6) \
                 ON CONFLICT (tenant_id, system_id) DO UPDATE SET \
                  retention_class = EXCLUDED.retention_class, \
                  min_retain_until = EXCLUDED.min_retain_until, \
                  worm_bucket_uri = EXCLUDED.worm_bucket_uri, \
                  updated_at_unix = EXCLUDED.updated_at_unix",
                &[
                    &tenant,
                    &policy.system_id,
                    &policy.retention_class.as_str(),
                    &(policy.min_retain_until_unix as i64),
                    &policy.worm_bucket_uri,
                    &(policy.updated_at_unix as i64),
                ],
            )
            .await
            .map_err(pg_err)?;
            tx.commit().await.map_err(pg_err)?;
            Ok(())
        })
    }

    fn get_retention_policy(
        &self,
        system_id: &str,
    ) -> Result<Option<EvidenceRetentionPolicy>, EvidenceError> {
        let sid = system_id.to_owned();
        self.run_sync(move |pool, tenant| async move {
            let mut client = pool.get().await.map_err(pg_err)?;
            let tx = begin_tenant_tx(&mut client, &tenant).await?;
            let row = tx
                .query_opt(
                    "SELECT system_id, retention_class, min_retain_until, worm_bucket_uri, updated_at_unix \
                     FROM retention_policies WHERE system_id = $1",
                    &[&sid],
                )
                .await
                .map_err(pg_err)?;
            tx.commit().await.map_err(pg_err)?;
            Ok(row.map(|r| EvidenceRetentionPolicy {
                system_id: r.get(0),
                retention_class: parse_retention_class(&r.get::<_, String>(1)),
                min_retain_until_unix: r.get::<_, i64>(2) as u64,
                worm_bucket_uri: r.get(3),
                updated_at_unix: r.get::<_, i64>(4) as u64,
            }))
        })
    }

    fn list_retention_policies(&self) -> Result<Vec<EvidenceRetentionPolicy>, EvidenceError> {
        self.run_sync(move |pool, tenant| async move {
            let mut client = pool.get().await.map_err(pg_err)?;
            let tx = begin_tenant_tx(&mut client, &tenant).await?;
            let rows = tx
                .query(
                    "SELECT system_id, retention_class, min_retain_until, worm_bucket_uri, updated_at_unix \
                     FROM retention_policies ORDER BY system_id ASC",
                    &[],
                )
                .await
                .map_err(pg_err)?;
            tx.commit().await.map_err(pg_err)?;
            Ok(rows
                .into_iter()
                .map(|r| EvidenceRetentionPolicy {
                    system_id: r.get(0),
                    retention_class: parse_retention_class(&r.get::<_, String>(1)),
                    min_retain_until_unix: r.get::<_, i64>(2) as u64,
                    worm_bucket_uri: r.get(3),
                    updated_at_unix: r.get::<_, i64>(4) as u64,
                })
                .collect())
        })
    }

    fn metrics_snapshot(&self, now_unix: u64) -> Result<EvidenceMetrics, EvidenceError> {
        self.run_sync(move |pool, tenant| async move {
            let mut client = pool.get().await.map_err(pg_err)?;
            let tx = begin_tenant_tx(&mut client, &tenant).await?;
            expire_stale_tx(&tx, now_unix).await?;
            let sys_rows = tx
                .query(
                    "SELECT DISTINCT ON (system_id) body_json FROM ai_systems \
                     ORDER BY system_id, updated_at_unix DESC, version DESC",
                    &[],
                )
                .await
                .map_err(pg_err)?;
            let mut systems_total = 0u64;
            let mut systems_missing_assessment = 0u64;
            let mut systems_blocked_prohibited = 0u64;
            for r in sys_rows {
                let s: AiSystemRecord = serde_json::from_value(r.get(0))?;
                systems_total += 1;
                if s.assessment_6_3.is_none() {
                    systems_missing_assessment += 1;
                }
                if s.blocked_deploy || s.risk_tier == RiskTier::Prohibited {
                    systems_blocked_prohibited += 1;
                }
            }
            let protocol_events_total: i64 = tx
                .query_one("SELECT COUNT(*) FROM protocol_events_idx", &[])
                .await
                .map_err(pg_err)?
                .get(0);
            let count_state = |rows: &tokio_postgres::Row| rows.get::<_, i64>(0).max(0) as u64;
            let pending_interrupts = count_state(
                &tx.query_one(
                    "SELECT COUNT(*) FROM oversight_queue WHERE state = 'pending'",
                    &[],
                )
                .await
                .map_err(pg_err)?,
            );
            let acknowledged_interrupts = count_state(
                &tx.query_one(
                    "SELECT COUNT(*) FROM oversight_queue WHERE state = 'acknowledged'",
                    &[],
                )
                .await
                .map_err(pg_err)?,
            );
            let expired_interrupts = count_state(
                &tx.query_one(
                    "SELECT COUNT(*) FROM oversight_queue WHERE state = 'expired'",
                    &[],
                )
                .await
                .map_err(pg_err)?,
            );
            let resolved_interrupts = count_state(
                &tx.query_one(
                    "SELECT COUNT(*) FROM oversight_queue WHERE state = 'resolved'",
                    &[],
                )
                .await
                .map_err(pg_err)?,
            );
            let overridden_interrupts = count_state(
                &tx.query_one(
                    "SELECT COUNT(*) FROM oversight_queue \
                     WHERE state = 'resolved' AND decision_kind IN ('reject', 'edit', 'escalate')",
                    &[],
                )
                .await
                .map_err(pg_err)?,
            );
            let override_rate_bps = (overridden_interrupts * 10_000)
                .checked_div(resolved_interrupts)
                .unwrap_or(0) as u32;
            let out_of_envelope_tests = count_state(
                &tx.query_one(
                    "SELECT COUNT(*) FROM test_reports WHERE within_envelope = FALSE",
                    &[],
                )
                .await
                .map_err(pg_err)?,
            );
            tx.commit().await.map_err(pg_err)?;
            Ok(EvidenceMetrics {
                systems_total,
                systems_missing_assessment,
                systems_blocked_prohibited,
                protocol_events_total: protocol_events_total.max(0) as u64,
                pending_interrupts,
                acknowledged_interrupts,
                expired_interrupts,
                resolved_interrupts,
                overridden_interrupts,
                override_rate_bps,
                out_of_envelope_tests,
            })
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
