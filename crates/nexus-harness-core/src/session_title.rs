// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`packages/session/session-title`, MIT).
//!
//! Enforces every documented invariant:
//! - Latest-wins fold returning [`SessionTitleSnapshot`] with `event_seq` and
//!   `updated_at_ms`.
//! - Explicit user rename (`SessionTitleSource::User`) pins the title and
//!   stops automatic provider scheduling.
//! - Title normalization trims outer whitespace, collapses internal whitespace,
//!   rejects blank results, and truncates UTF-8 safely to `max_bytes`.
//! - Provider acceptance verifies returned `message_seqs` are an ordered
//!   subset of the request's eligible human message seqs.

use serde::{Deserialize, Serialize};
use serde_json::json;
use thiserror::Error;

use crate::session::{SessionEventKind, SessionLog};

/// Default UTF-8 byte cap for normalized session titles.
pub const DEFAULT_TITLE_MAX_BYTES: usize = 96;

/// Auxiliary model route that generated a provider-supplied title.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionTitleModelIdentity {
    pub provider: String,
    pub model: String,
}

/// Durable ownership record for an accepted session title.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SessionTitleSource {
    Fallback,
    Provider {
        provider: String,
        #[serde(default)]
        model: Option<SessionTitleModelIdentity>,
    },
    /// Explicit user rename: pins the title so automatic generation stops.
    User,
}

/// Payload persisted in `session_title` log events.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionTitleEventData {
    pub title: String,
    #[serde(default)]
    pub message_seqs: Vec<u64>,
    pub source: SessionTitleSource,
}

/// Latest folded title paired with its durable log envelope facts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionTitleSnapshot {
    pub title: String,
    pub message_seqs: Vec<u64>,
    pub source: SessionTitleSource,
    pub event_seq: u64,
    pub updated_at_ms: u64,
}

/// Errors produced by title normalization or provider acceptance.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum SessionTitleError {
    #[error("session title must not be empty")]
    EmptyTitle,
    #[error("provider returned message seqs outside the request snapshot or out of order")]
    InvalidMessageSeqs,
    #[error("session title is pinned by user and cannot be overwritten automatically")]
    PinnedByUser,
}

/// Normalizes whitespace and truncates `raw` UTF-8 safely to `max_bytes`.
pub fn normalize_title(raw: &str, max_bytes: usize) -> Result<String, SessionTitleError> {
    let collapsed: String = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.is_empty() {
        return Err(SessionTitleError::EmptyTitle);
    }
    if collapsed.len() <= max_bytes {
        return Ok(collapsed);
    }
    let end = collapsed
        .char_indices()
        .map(|(i, _)| i)
        .take_while(|&i| i <= max_bytes)
        .last()
        .unwrap_or(0);
    let truncated = collapsed[..end].trim_end().to_owned();
    if truncated.is_empty() {
        Err(SessionTitleError::EmptyTitle)
    } else {
        Ok(truncated)
    }
}

fn is_ordered_subset(candidate: &[u64], eligible: &[u64]) -> bool {
    let mut pos = 0usize;
    for &seq in candidate {
        match eligible[pos..].iter().position(|&e| e == seq) {
            Some(offset) => pos += offset + 1,
            None => return false,
        }
    }
    true
}

/// Folds the latest accepted `session_title` event from `log`.
#[must_use]
pub fn fold_session_title(log: &SessionLog) -> Option<SessionTitleSnapshot> {
    let mut latest = None;
    for ev in log.events() {
        let Some(raw) = ev.payload.get("session_title") else {
            continue;
        };
        if let Ok(data) = serde_json::from_value::<SessionTitleEventData>(raw.clone()) {
            latest = Some(SessionTitleSnapshot {
                title: data.title,
                message_seqs: data.message_seqs,
                source: data.source,
                event_seq: ev.seq,
                updated_at_ms: ev.timestamp_ms,
            });
        }
    }
    latest
}

/// Accepts an explicit user rename, pinning the title against automatic updates.
pub fn set_user_title(
    log: &mut SessionLog,
    turn: u64,
    step: u64,
    raw_title: &str,
    max_bytes: usize,
    timestamp_ms: u64,
) -> Result<SessionTitleSnapshot, SessionTitleError> {
    let title = normalize_title(raw_title, max_bytes)?;
    let data = SessionTitleEventData {
        title,
        message_seqs: Vec::new(),
        source: SessionTitleSource::User,
    };
    let ev = log.append(
        turn,
        step,
        format!("title-user-{turn}-{step}"),
        SessionEventKind::SystemMessage,
        timestamp_ms,
        json!({ "session_title": data }),
    );
    Ok(SessionTitleSnapshot {
        title: data.title,
        message_seqs: data.message_seqs,
        source: data.source,
        event_seq: ev.seq,
        updated_at_ms: ev.timestamp_ms,
    })
}

/// Accepts a fallback or provider title after validating pin state and `message_seqs`.
#[allow(clippy::too_many_arguments)]
pub fn accept_automatic_title(
    log: &mut SessionLog,
    turn: u64,
    step: u64,
    raw_title: &str,
    returned_seqs: &[u64],
    eligible_seqs: &[u64],
    source: SessionTitleSource,
    max_bytes: usize,
    timestamp_ms: u64,
) -> Result<SessionTitleSnapshot, SessionTitleError> {
    if let Some(current) = fold_session_title(log) {
        if current.source == SessionTitleSource::User {
            return Err(SessionTitleError::PinnedByUser);
        }
    }
    if !is_ordered_subset(returned_seqs, eligible_seqs) {
        return Err(SessionTitleError::InvalidMessageSeqs);
    }
    let title = normalize_title(raw_title, max_bytes)?;
    let data = SessionTitleEventData {
        title,
        message_seqs: returned_seqs.to_vec(),
        source,
    };
    let ev = log.append(
        turn,
        step,
        format!("title-auto-{turn}-{step}"),
        SessionEventKind::SystemMessage,
        timestamp_ms,
        json!({ "session_title": data }),
    );
    Ok(SessionTitleSnapshot {
        title: data.title,
        message_seqs: data.message_seqs,
        source: data.source,
        event_seq: ev.seq,
        updated_at_ms: ev.timestamp_ms,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn title_normalizes_validates_seqs_and_respects_user_pin() {
        assert_eq!(
            normalize_title("   hello \n\t  world  ", 32).unwrap(),
            "hello world"
        );
        assert_eq!(normalize_title("   ", 32), Err(SessionTitleError::EmptyTitle));

        let mut log = SessionLog::new(Uuid::nil());
        let fb = accept_automatic_title(
            &mut log,
            0,
            0,
            "Audit   receipt   chain",
            &[1, 3],
            &[1, 2, 3],
            SessionTitleSource::Fallback,
            DEFAULT_TITLE_MAX_BYTES,
            100,
        )
        .unwrap();
        assert_eq!(fb.title, "Audit receipt chain");

        // Out-of-order seqs fail closed.
        assert_eq!(
            accept_automatic_title(
                &mut log,
                0,
                1,
                "Bad order",
                &[3, 1],
                &[1, 2, 3],
                SessionTitleSource::Fallback,
                DEFAULT_TITLE_MAX_BYTES,
                101,
            ),
            Err(SessionTitleError::InvalidMessageSeqs)
        );

        // User rename pins the title.
        let pinned = set_user_title(&mut log, 0, 2, "My Custom Audit", 64, 200).unwrap();
        assert_eq!(pinned.source, SessionTitleSource::User);
        assert_eq!(
            accept_automatic_title(
                &mut log,
                0,
                3,
                "Auto overwrite",
                &[1],
                &[1, 2, 3],
                SessionTitleSource::Provider {
                    provider: "llm".into(),
                    model: None,
                },
                64,
                201,
            ),
            Err(SessionTitleError::PinnedByUser)
        );
        assert_eq!(fold_session_title(&log).unwrap().title, "My Custom Audit");
    }
}
