// SPDX-License-Identifier: Apache-2.0
//! Redacted SQLite correlation store (`spans`, `receipts`, `proc`) joining
//! wire spans, v1.1 Ed25519 receipts, and process teardown telemetry.
//!
//! Never persists raw `params`, `rawInput`, or credentials.

#![forbid(unsafe_code)]

use std::path::Path;
use std::sync::Mutex;

use nexus_acp::SignedReceipt;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

/// Joined trace row returned by [`CorrelationStore::query_trace`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TraceJoinRow {
    /// ACP hop name (`Client`, `Proxy`, `Agent`).
    pub hop: String,
    /// Elapsed microseconds (`t_end - t_start`).
    pub dt_us: i64,
    /// Policy rule identifier (if a receipt exists for this `toolCallId`).
    pub rule_id: Option<String>,
    /// Whether the circuit breaker was open.
    pub breaker_open: Option<bool>,
    /// Peak sink latency (ns) for the session.
    pub sink_p99_ns: Option<i64>,
    /// Process exit reason (if recorded at teardown).
    pub exit_reason: Option<String>,
}

/// Thread-safe SQLite correlation store.
pub struct CorrelationStore {
    conn: Mutex<Connection>,
}

impl CorrelationStore {
    /// Opens or creates the correlation SQLite database at `path`.
    ///
    /// # Errors
    ///
    /// Returns [`rusqlite::Error`] if opening or schema initialization fails.
    pub fn open(path: &Path) -> Result<Self, rusqlite::Error> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                let _ = std::fs::create_dir_all(parent);
            }
        }
        let conn = Connection::open(path)?;
        Self::init_schema(&conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    /// Opens an in-memory correlation store (for unit/integration tests).
    ///
    /// # Errors
    ///
    /// Returns [`rusqlite::Error`] if initialization fails.
    pub fn open_in_memory() -> Result<Self, rusqlite::Error> {
        let conn = Connection::open_in_memory()?;
        Self::init_schema(&conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    fn init_schema(conn: &Connection) -> Result<(), rusqlite::Error> {
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS spans (
                trace_id TEXT NOT NULL,
                session_id TEXT NOT NULL,
                tool_call_id TEXT NOT NULL,
                hop TEXT NOT NULL,
                from_role TEXT NOT NULL,
                to_role TEXT NOT NULL,
                t_start INTEGER NOT NULL,
                t_end INTEGER NOT NULL,
                error_domain TEXT,
                verdict TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS receipts (
                session_id TEXT NOT NULL,
                tool_call_id TEXT NOT NULL,
                seq INTEGER NOT NULL,
                prev_hash TEXT NOT NULL,
                policy_hash TEXT NOT NULL,
                request_hash TEXT NOT NULL,
                rule_id TEXT NOT NULL,
                decided_by TEXT NOT NULL,
                breaker_open INTEGER NOT NULL,
                budget_used TEXT NOT NULL,
                ts TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS proc (
                session_id TEXT PRIMARY KEY,
                rss_peak INTEGER NOT NULL,
                cpu_ms INTEGER NOT NULL,
                handles_max INTEGER NOT NULL,
                queue_max INTEGER NOT NULL,
                sign_p99_ns INTEGER NOT NULL,
                sink_p99_ns INTEGER NOT NULL,
                drops INTEGER NOT NULL,
                double_emit INTEGER NOT NULL,
                exit_reason TEXT NOT NULL
            );
            ",
        )
    }

    /// Records a redacted wire span.
    ///
    /// # Errors
    ///
    /// Returns [`rusqlite::Error`] if insertion fails.
    #[allow(clippy::too_many_arguments)]
    pub fn record_span(
        &self,
        trace_id: &str,
        session_id: &str,
        tool_call_id: &str,
        hop: &str,
        from_role: &str,
        to_role: &str,
        t_start: i64,
        t_end: i64,
        error_domain: Option<&str>,
        verdict: &str,
    ) -> Result<(), rusqlite::Error> {
        let conn = self
            .conn
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        conn.execute(
            "INSERT INTO spans (trace_id, session_id, tool_call_id, hop, from_role, to_role, t_start, t_end, error_domain, verdict)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                trace_id,
                session_id,
                tool_call_id,
                hop,
                from_role,
                to_role,
                t_start,
                t_end,
                error_domain,
                verdict
            ],
        )?;
        Ok(())
    }

    /// Records a signed v1.1 receipt's redacted correlation fields.
    ///
    /// # Errors
    ///
    /// Returns [`rusqlite::Error`] if insertion fails.
    pub fn record_receipt(&self, signed: &SignedReceipt) -> Result<(), rusqlite::Error> {
        let r = &signed.receipt;
        let conn = self
            .conn
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        conn.execute(
            "INSERT INTO receipts (session_id, tool_call_id, seq, prev_hash, policy_hash, request_hash, rule_id, decided_by, breaker_open, budget_used, ts)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                r["sessionId"].as_str().unwrap_or(""),
                r["toolCallId"].as_str().unwrap_or(""),
                r["seq"].as_i64().unwrap_or(0),
                r["prevHash"].as_str().unwrap_or(""),
                r["policyHash"].as_str().unwrap_or(""),
                r["requestHash"].as_str().unwrap_or(""),
                r["ruleId"].as_str().unwrap_or(""),
                r["decidedBy"].as_str().unwrap_or(""),
                i64::from(r["breakerOpen"].as_bool().unwrap_or(false)),
                r["budgetUsed"].to_string(),
                r["ts"].as_str().unwrap_or("")
            ],
        )?;
        Ok(())
    }

    /// Records process teardown telemetry for `session_id`.
    ///
    /// # Errors
    ///
    /// Returns [`rusqlite::Error`] if insertion fails.
    #[allow(clippy::too_many_arguments)]
    pub fn record_proc(
        &self,
        session_id: &str,
        rss_peak: i64,
        cpu_ms: i64,
        handles_max: i64,
        queue_max: i64,
        sign_p99_ns: i64,
        sink_p99_ns: i64,
        drops: i64,
        double_emit: i64,
        exit_reason: &str,
    ) -> Result<(), rusqlite::Error> {
        let conn = self
            .conn
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        conn.execute(
            "INSERT OR REPLACE INTO proc (session_id, rss_peak, cpu_ms, handles_max, queue_max, sign_p99_ns, sink_p99_ns, drops, double_emit, exit_reason)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                session_id,
                rss_peak,
                cpu_ms,
                handles_max,
                queue_max,
                sign_p99_ns,
                sink_p99_ns,
                drops,
                double_emit,
                exit_reason
            ],
        )?;
        Ok(())
    }

    /// Joins `spans`, `receipts`, and `proc` for a `trace_id`.
    ///
    /// # Errors
    ///
    /// Returns [`rusqlite::Error`] if querying fails.
    pub fn query_trace(&self, trace_id: &str) -> Result<Vec<TraceJoinRow>, rusqlite::Error> {
        let conn = self
            .conn
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut stmt = conn.prepare(
            "SELECT s.hop, s.t_end - s.t_start AS dt, r.rule_id, r.breaker_open,
                    p.sink_p99_ns, p.exit_reason
             FROM spans s
             LEFT JOIN receipts r ON s.session_id = r.session_id AND s.tool_call_id = r.tool_call_id
             LEFT JOIN proc p ON s.session_id = p.session_id
             WHERE s.trace_id = ?1
             ORDER BY s.t_start",
        )?;
        let rows = stmt.query_map(params![trace_id], |row| {
            let breaker_int: Option<i64> = row.get(3)?;
            Ok(TraceJoinRow {
                hop: row.get(0)?,
                dt_us: row.get(1)?,
                rule_id: row.get(2)?,
                breaker_open: breaker_int.map(|v| v != 0),
                sink_p99_ns: row.get(4)?,
                exit_reason: row.get(5)?,
            })
        })?;
        rows.collect()
    }
}
