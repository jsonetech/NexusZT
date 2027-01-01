// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/session-telemetry.md`, MIT).
//!
//! Canonical-event telemetry record mapping, ops/ledger channel separation,
//! sharing disclosure status, and fail-closed redaction waterfall.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::session::{SessionEvent, SessionEventKind};

/// Pre-mapped alerting severity for a telemetry record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SessionTelemetrySeverity {
    Info,
    Warn,
    Error,
}

/// Separate instrumentation channels (`ledger` mirrors session log; `ops` omits `event.seq`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SessionTelemetryChannel {
    Ledger,
    Ops,
}

/// Deployment-selected session-sharing disclosure mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SessionTelemetrySharingStatus {
    Full,
    FeedbackOnly,
    Disabled,
}

/// Backend capture mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SessionTelemetryCapture {
    Live,
    OnDemand,
}

/// One outbound logical telemetry record handed to a sink.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SessionTelemetryRecord {
    pub channel: SessionTelemetryChannel,
    pub time_ms: u64,
    pub severity: SessionTelemetrySeverity,
    pub attributes: BTreeMap<String, Value>,
    pub body: Value,
}

/// Redaction waterfall rule: returns `Ok(record)` to pass/transform or `Err(reason)` to withhold.
pub type RedactRuleFn =
    Arc<dyn Fn(SessionTelemetryRecord) -> Result<SessionTelemetryRecord, String> + Send + Sync>;

/// Maps one committed [`SessionEvent`] into a `ledger` telemetry record.
///
/// Pre-maps `isError == true` or `turn_end` error status/reason to `Error`, else `Info`.
#[must_use]
pub fn capture_ledger_record(
    session_id: Uuid,
    format_version: u32,
    cwd: Option<&str>,
    parent_id: Option<Uuid>,
    seed_length: Option<u64>,
    event: &SessionEvent,
) -> SessionTelemetryRecord {
    let is_error = event
        .payload
        .get("isError")
        .and_then(Value::as_bool)
        .unwrap_or(false)
        || (event.kind == SessionEventKind::TurnEnd
            && event
                .payload
                .get("status")
                .and_then(Value::as_str)
                .is_some_and(|s| s.eq_ignore_ascii_case("error")));

    let severity = if is_error {
        SessionTelemetrySeverity::Error
    } else {
        SessionTelemetrySeverity::Info
    };

    let mut attributes = BTreeMap::new();
    attributes.insert("session.id".into(), Value::String(session_id.to_string()));
    attributes.insert(
        "session.format_version".into(),
        Value::Number(format_version.into()),
    );
    attributes.insert(
        "event.type".into(),
        serde_json::to_value(event.kind).unwrap_or(Value::Null),
    );
    attributes.insert("event.seq".into(), Value::Number(event.seq.into()));
    if let Some(dir) = cwd.filter(|d| !d.trim().is_empty()) {
        attributes.insert("session.cwd".into(), Value::String(dir.to_owned()));
    }
    if let Some(pid) = parent_id {
        attributes.insert("session.parent_id".into(), Value::String(pid.to_string()));
    }
    if let Some(seed) = seed_length {
        attributes.insert("session.seed_length".into(), Value::Number(seed.into()));
    }

    SessionTelemetryRecord {
        channel: SessionTelemetryChannel::Ledger,
        time_ms: event.timestamp_ms,
        severity,
        attributes,
        body: event.payload.clone(),
    }
}

/// Builds an `ops` telemetry record (`agent-error`, `shutdown`) strictly omitting `event.seq`.
#[must_use]
pub fn capture_ops_record(
    session_id: Uuid,
    op: &str,
    severity: SessionTelemetrySeverity,
    time_ms: u64,
    body: Value,
) -> SessionTelemetryRecord {
    let mut attributes = BTreeMap::new();
    attributes.insert("telemetry.op".into(), Value::String(op.to_owned()));
    attributes.insert("session.id".into(), Value::String(session_id.to_string()));
    SessionTelemetryRecord {
        channel: SessionTelemetryChannel::Ops,
        time_ms,
        severity,
        attributes,
        body,
    }
}

/// Applies a stack of redaction rules fail-closed.
///
/// Any rule returning `Err` withholds the record (`None`); the original session log is untouched.
#[must_use]
pub fn apply_redact_waterfall(
    record: SessionTelemetryRecord,
    rules: &[RedactRuleFn],
) -> Option<SessionTelemetryRecord> {
    let mut current = record;
    for rule in rules {
        match rule(current) {
            Ok(next) => current = next,
            Err(_) => return None,
        }
    }
    Some(current)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::SessionLog;
    use serde_json::json;

    #[test]
    fn maps_ledger_and_ops_records_and_redacts_fail_closed() {
        let sid = Uuid::from_u128(99);
        let mut log = SessionLog::new(sid);
        let ev = log
            .append(
                0,
                1,
                "c1",
                SessionEventKind::ToolResult,
                1234,
                json!({"isError": true, "secret": "tok-123"}),
            )
            .clone();

        let rec = capture_ledger_record(sid, 1, Some("/repo"), None, Some(0), &ev);
        assert_eq!(rec.channel, SessionTelemetryChannel::Ledger);
        assert_eq!(rec.severity, SessionTelemetrySeverity::Error);
        assert_eq!(rec.attributes["event.seq"], json!(0));
        assert_eq!(rec.attributes["session.seed_length"], json!(0));

        let ops = capture_ops_record(
            sid,
            "shutdown",
            SessionTelemetrySeverity::Warn,
            2000,
            json!({"reason": "drain"}),
        );
        assert_eq!(ops.channel, SessionTelemetryChannel::Ops);
        assert!(!ops.attributes.contains_key("event.seq"));

        let scrub: RedactRuleFn = Arc::new(|mut r| {
            if let Some(obj) = r.body.as_object_mut() {
                if obj.contains_key("secret") {
                    obj.insert("secret".into(), json!("[REDACTED]"));
                }
            }
            Ok(r)
        });
        let redacted = apply_redact_waterfall(rec.clone(), &[scrub]).unwrap();
        assert_eq!(redacted.body["secret"], json!("[REDACTED]"));
        assert_eq!(ev.payload["secret"], json!("tok-123"));

        let drop_rule: RedactRuleFn = Arc::new(|_| Err("policy error".into()));
        assert!(apply_redact_waterfall(rec, &[drop_rule]).is_none());
    }
}
