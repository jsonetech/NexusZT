// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/session-reference.md`, MIT).
//!
//! File-reference completion records, cross-session mention candidates with
//! workspace-affinity ranking, canonical `@[label](dsh-session:<id>)` syntax,
//! durable snapshot source metadata, and the closed error-code enum.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::session::SessionLog;

/// Default upper bound on references inside one prepared message.
pub const DEFAULT_MAX_REFERENCES: usize = 8;
/// Default byte budget for cross-session snapshot previews (64 KiB).
pub const DEFAULT_REFERENCE_BUDGET_BYTES: usize = 64 * 1024;

/// Kind of path completion candidate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileReferenceKind {
    File,
    Directory,
}

/// One path-only completion candidate inside the target session cwd.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileReferenceCandidate {
    pub path: String,
    pub kind: FileReferenceKind,
}

/// Structured host-independent source session selection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionReferenceInput {
    pub session_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

/// Metadata summary used to build reference discovery candidates.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionSummaryInput {
    pub session_id: Uuid,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    pub created_at: u64,
}

/// Host-facing discovery candidate ranked by workspace affinity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionReferenceCandidate {
    pub session_id: Uuid,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    pub same_workspace: bool,
    pub created_at: u64,
}

/// Discovery candidate carrying its canonical prompt mention string.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionReferenceMentionCandidate {
    #[serde(flatten)]
    pub candidate: SessionReferenceCandidate,
    pub mention: String,
}

/// Snapshot metadata for one cited session inside a durable source record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionReferenceEntry {
    pub session_id: String,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captured_format_version: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captured_through_seq: Option<u64>,
    pub compacted: bool,
    pub original_messages: usize,
    pub retained_messages: usize,
    pub omitted_messages: usize,
    pub omitted_bytes: usize,
    pub truncated: bool,
    pub input_index: usize,
}

/// Durable source record attached to a prepared cross-session recall context.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionReferenceSource {
    pub kind: String,
    pub form: String,
    pub version: u32,
    pub references: Vec<SessionReferenceEntry>,
}

/// Exact upstream stable error codes exposed to host adapters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionReferenceErrorCode {
    #[serde(rename = "SESSION_REFERENCE_INVALID_CONFIG")]
    InvalidConfig,
    #[serde(rename = "SESSION_REFERENCE_INVALID_REFERENCE")]
    InvalidReference,
    #[serde(rename = "SESSION_REFERENCE_SELF_REFERENCE")]
    SelfReference,
    #[serde(rename = "SESSION_REFERENCE_TOO_MANY")]
    TooMany,
    #[serde(rename = "SESSION_REFERENCE_READ_FAILED")]
    ReadFailed,
    #[serde(rename = "SESSION_REFERENCE_BUDGET_EXCEEDED")]
    BudgetExceeded,
    #[serde(rename = "SESSION_REFERENCE_CANCELLED")]
    Cancelled,
}

/// Error carrying a closed [`SessionReferenceErrorCode`].
#[derive(Debug, Error, PartialEq, Eq)]
#[error("{code:?}: {message}")]
pub struct SessionReferenceError {
    pub code: SessionReferenceErrorCode,
    pub message: String,
}

impl SessionReferenceError {
    fn new(code: SessionReferenceErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

/// Formats the canonical `@[label](dsh-session:<id>)` mention token.
#[must_use]
pub fn format_session_mention(label: &str, session_id: Uuid) -> String {
    let clean = label.replace(['[', ']'], "");
    let shown = if clean.trim().is_empty() {
        session_id.to_string()
    } else {
        clean.trim().to_owned()
    };
    format!("@[{shown}](dsh-session:{session_id})")
}

/// Lists mention candidates excluding `self_session_id`, ranked by workspace affinity.
#[must_use]
pub fn list_reference_candidates(
    self_session_id: Uuid,
    self_cwd: Option<&str>,
    sessions: &[SessionSummaryInput],
    query: &str,
    limit: usize,
) -> Vec<SessionReferenceMentionCandidate> {
    let q = query.trim().to_lowercase();
    let mut ranked: Vec<SessionReferenceCandidate> = sessions
        .iter()
        .filter(|s| s.session_id != self_session_id)
        .filter(|s| {
            if q.is_empty() {
                return true;
            }
            s.label.to_lowercase().contains(&q)
                || s.display_title
                    .as_deref()
                    .is_some_and(|t| t.to_lowercase().contains(&q))
                || s.session_id.to_string().contains(&q)
                || s.cwd
                    .as_deref()
                    .is_some_and(|c| c.to_lowercase().contains(&q))
        })
        .map(|s| {
            let same_workspace = matches!(
                (self_cwd, s.cwd.as_deref()),
                (Some(a), Some(b)) if !a.trim().is_empty() && a.trim() == b.trim()
            );
            SessionReferenceCandidate {
                session_id: s.session_id,
                label: if s.label.trim().is_empty() {
                    s.session_id.to_string()
                } else {
                    s.label.clone()
                },
                display_title: s.display_title.clone(),
                cwd: s.cwd.clone(),
                same_workspace,
                created_at: s.created_at,
            }
        })
        .collect();

    ranked.sort_by(|a, b| {
        b.same_workspace
            .cmp(&a.same_workspace)
            .then_with(|| b.created_at.cmp(&a.created_at))
            .then_with(|| a.session_id.cmp(&b.session_id))
    });
    ranked.truncate(limit);

    ranked
        .into_iter()
        .map(|candidate| {
            let mention_label = candidate
                .display_title
                .as_deref()
                .unwrap_or(&candidate.label);
            let mention = format_session_mention(mention_label, candidate.session_id);
            SessionReferenceMentionCandidate { candidate, mention }
        })
        .collect()
}

/// Validates and snapshots cross-session references into a durable source record.
pub fn build_reference_snapshot(
    self_session_id: Uuid,
    inputs: &[SessionReferenceInput],
    logs: &HashMap<Uuid, &SessionLog>,
    max_refs: usize,
    max_bytes: usize,
) -> Result<SessionReferenceSource, SessionReferenceError> {
    if max_refs == 0 || max_bytes == 0 {
        return Err(SessionReferenceError::new(
            SessionReferenceErrorCode::InvalidConfig,
            "max_refs and max_bytes must be positive",
        ));
    }
    if inputs.len() > max_refs {
        return Err(SessionReferenceError::new(
            SessionReferenceErrorCode::TooMany,
            format!("received {} references, limit is {max_refs}", inputs.len()),
        ));
    }

    let mut remaining_bytes = max_bytes;
    let mut entries = Vec::with_capacity(inputs.len());
    for (input_index, input) in inputs.iter().enumerate() {
        if input.session_id == self_session_id {
            return Err(SessionReferenceError::new(
                SessionReferenceErrorCode::SelfReference,
                "a session cannot reference itself",
            ));
        }
        let Some(log) = logs.get(&input.session_id) else {
            return Err(SessionReferenceError::new(
                SessionReferenceErrorCode::ReadFailed,
                format!("source session {} not found", input.session_id),
            ));
        };
        let events = log.events();
        let captured_through_seq = events.last().map(|e| e.seq);
        let original_messages = events.len();
        let mut retained_messages = 0usize;
        let mut omitted_bytes = 0usize;
        let mut truncated = false;

        for ev in events {
            let size = serde_json::to_vec(&ev.payload)
                .map(|b| b.len())
                .unwrap_or(0);
            if size <= remaining_bytes && !truncated {
                remaining_bytes -= size;
                retained_messages += 1;
            } else {
                truncated = true;
                omitted_bytes += size;
            }
        }
        let omitted_messages = original_messages.saturating_sub(retained_messages);
        let label = input
            .label
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| input.session_id.to_string());

        entries.push(SessionReferenceEntry {
            session_id: input.session_id.to_string(),
            label,
            captured_format_version: Some(1),
            captured_through_seq,
            compacted: truncated,
            original_messages,
            retained_messages,
            omitted_messages,
            omitted_bytes,
            truncated,
            input_index,
        });
    }

    Ok(SessionReferenceSource {
        kind: "session-reference".into(),
        form: "recall".into(),
        version: 1,
        references: entries,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::SessionEventKind;
    use serde_json::json;

    #[test]
    fn ranks_same_workspace_first_and_excludes_self() {
        let self_id = Uuid::from_u128(1);
        let other_ws = Uuid::from_u128(2);
        let same_ws = Uuid::from_u128(3);
        let sessions = vec![
            SessionSummaryInput {
                session_id: self_id,
                label: "Self".into(),
                display_title: None,
                cwd: Some("/repo/a".into()),
                created_at: 300,
            },
            SessionSummaryInput {
                session_id: other_ws,
                label: "Other".into(),
                display_title: None,
                cwd: Some("/repo/b".into()),
                created_at: 200,
            },
            SessionSummaryInput {
                session_id: same_ws,
                label: "Peer".into(),
                display_title: Some("Security Audit".into()),
                cwd: Some("/repo/a".into()),
                created_at: 100,
            },
        ];

        let out = list_reference_candidates(self_id, Some("/repo/a"), &sessions, "", 10);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].candidate.session_id, same_ws);
        assert!(out[0].candidate.same_workspace);
        assert_eq!(
            out[0].mention,
            format!("@[Security Audit](dsh-session:{same_ws})")
        );
    }

    #[test]
    fn rejects_self_reference_and_truncates_over_byte_budget() {
        let self_id = Uuid::from_u128(10);
        let src_id = Uuid::from_u128(11);
        let mut src = SessionLog::new(src_id);
        src.append(
            0,
            0,
            "m1",
            SessionEventKind::UserMessage,
            1,
            json!({"text": "hello world"}),
        );
        src.append(
            0,
            1,
            "m2",
            SessionEventKind::AssistantMessage,
            2,
            json!({"text": "x".repeat(120)}),
        );

        let mut logs = HashMap::new();
        logs.insert(src_id, &src);

        let self_err = build_reference_snapshot(
            self_id,
            &[SessionReferenceInput {
                session_id: self_id,
                label: None,
            }],
            &logs,
            4,
            1024,
        )
        .unwrap_err();
        assert_eq!(self_err.code, SessionReferenceErrorCode::SelfReference);

        let snap = build_reference_snapshot(
            self_id,
            &[SessionReferenceInput {
                session_id: src_id,
                label: Some("Source".into()),
            }],
            &logs,
            4,
            40,
        )
        .unwrap();
        assert_eq!(snap.kind, "session-reference");
        assert_eq!(snap.form, "recall");
        assert_eq!(snap.references[0].original_messages, 2);
        assert_eq!(snap.references[0].retained_messages, 1);
        assert_eq!(snap.references[0].omitted_messages, 1);
        assert!(snap.references[0].truncated);
    }
}
