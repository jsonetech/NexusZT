// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/session-query.md`, MIT).
//!
//! Provider-independent logical session/event filters, bounded event window
//! reads, lineage tracing with cycle detection, and the closed 17-variant
//! `SessionQueryErrorCode` taxonomy.

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::session::{SessionEvent, SessionEventKind, SessionLog};

/// Event placement in the folded session surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SessionEventSurface {
    Current,
    Shadowed,
    LogOnly,
}

/// Source availability predicate for logical sessions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SessionAvailability {
    Live,
    Persisted,
}

/// Lightweight metadata and source availability for one logical session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionRecord {
    pub session_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<Uuid>,
    pub created_at: u64,
    pub live: bool,
    pub persisted: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format_status: Option<String>,
}

/// Lightweight metadata for one event inside a logical session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionEventRecord {
    pub session_id: Uuid,
    pub seq: u64,
    pub kind: SessionEventKind,
    pub timestamp_ms: u64,
    pub surface: SessionEventSurface,
}

/// Logical-session predicate (array elements are ANDed; list values are ORed).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum SessionResultFilter {
    Id {
        values: Vec<Uuid>,
    },
    Cwd {
        values: Vec<Option<String>>,
    },
    CreatedAt {
        #[serde(default)]
        min: Option<u64>,
        #[serde(default)]
        max: Option<u64>,
    },
    Parent {
        values: Vec<Option<Uuid>>,
    },
    Availability {
        values: Vec<SessionAvailability>,
    },
}

/// Event predicate (array elements are ANDed; list values are ORed).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum SessionEventResultFilter {
    Seq {
        #[serde(default)]
        min: Option<u64>,
        #[serde(default)]
        max: Option<u64>,
    },
    Time {
        #[serde(default)]
        min: Option<u64>,
        #[serde(default)]
        max: Option<u64>,
    },
    Type {
        values: Vec<SessionEventKind>,
    },
    Surface {
        values: Vec<SessionEventSurface>,
    },
    Text {
        text: String,
    },
}

/// Recursive descendant node in a lineage trace.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionLineageNode {
    pub session: SessionRecord,
    pub descendants: Vec<SessionLineageNode>,
}

/// Known ancestry and descendant forest for one logical session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionLineageTrace {
    pub target: SessionRecord,
    pub ancestors: Vec<SessionRecord>,
    pub descendants: Vec<SessionLineageNode>,
    pub complete: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub root: Option<SessionRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unresolved_parent_id: Option<Uuid>,
}

/// Full target event and bounded neighboring raw-log window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionEventWindow {
    pub session_id: Uuid,
    pub target: SessionEvent,
    pub events: Vec<SessionEvent>,
    pub start_seq: u64,
    pub end_seq: u64,
}

/// Exact 17-variant upstream failure taxonomy for session query operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionQueryErrorCode {
    #[serde(rename = "SESSION_QUERY_ABORTED")]
    Aborted,
    #[serde(rename = "SESSION_QUERY_CORRUPT_SESSION")]
    CorruptSession,
    #[serde(rename = "SESSION_QUERY_EVENT_NOT_FOUND")]
    EventNotFound,
    #[serde(rename = "SESSION_QUERY_INDEX_FAILED")]
    IndexFailed,
    #[serde(rename = "SESSION_QUERY_INVALID_CONFIG")]
    InvalidConfig,
    #[serde(rename = "SESSION_QUERY_INVALID_CURSOR")]
    InvalidCursor,
    #[serde(rename = "SESSION_QUERY_INVALID_FILTER")]
    InvalidFilter,
    #[serde(rename = "SESSION_QUERY_INVALID_LIMIT")]
    InvalidLimit,
    #[serde(rename = "SESSION_QUERY_INVALID_QUERY")]
    InvalidQuery,
    #[serde(rename = "SESSION_QUERY_INVALID_LINEAGE")]
    InvalidLineage,
    #[serde(rename = "SESSION_QUERY_INVALID_SURFACE")]
    InvalidSurface,
    #[serde(rename = "SESSION_QUERY_INVALID_WINDOW")]
    InvalidWindow,
    #[serde(rename = "SESSION_QUERY_PERSISTENCE_FAILED")]
    PersistenceFailed,
    #[serde(rename = "SESSION_QUERY_SEARCH_DISABLED")]
    SearchDisabled,
    #[serde(rename = "SESSION_QUERY_SESSION_NOT_FOUND")]
    SessionNotFound,
    #[serde(rename = "SESSION_QUERY_STALE_CURSOR")]
    StaleCursor,
    #[serde(rename = "SESSION_QUERY_SOURCE_CONFLICT")]
    SourceConflict,
}

/// Structured session-query error.
#[derive(Debug, Error, PartialEq, Eq)]
#[error("{code:?}: {message}")]
pub struct SessionQueryError {
    pub code: SessionQueryErrorCode,
    pub message: String,
}

impl SessionQueryError {
    fn new(code: SessionQueryErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

fn classify_surface(kind: SessionEventKind) -> SessionEventSurface {
    match kind {
        SessionEventKind::SystemMessage
        | SessionEventKind::UserMessage
        | SessionEventKind::AssistantMessage
        | SessionEventKind::ToolCall
        | SessionEventKind::ToolResult => SessionEventSurface::Current,
        SessionEventKind::AssistantAttempt => SessionEventSurface::Shadowed,
        SessionEventKind::TurnStart | SessionEventKind::StepStart | SessionEventKind::StepEnd | SessionEventKind::TurnEnd => {
            SessionEventSurface::LogOnly
        }
    }
}

/// Applies ANDed [`SessionResultFilter`] clauses to a corpus, returning newest-first matches.
#[must_use]
pub fn filter_sessions(
    corpus: &[SessionRecord],
    filters: &[SessionResultFilter],
) -> Vec<SessionRecord> {
    let mut out: Vec<SessionRecord> = corpus
        .iter()
        .filter(|rec| {
            filters.iter().all(|f| match f {
                SessionResultFilter::Id { values } => values.contains(&rec.session_id),
                SessionResultFilter::Cwd { values } => values.contains(&rec.cwd),
                SessionResultFilter::CreatedAt { min, max } => {
                    min.is_none_or(|m| rec.created_at >= m)
                        && max.is_none_or(|m| rec.created_at <= m)
                }
                SessionResultFilter::Parent { values } => values.contains(&rec.parent_id),
                SessionResultFilter::Availability { values } => values.iter().any(|a| match a {
                    SessionAvailability::Live => rec.live,
                    SessionAvailability::Persisted => rec.persisted,
                }),
            })
        })
        .cloned()
        .collect();
    out.sort_by(|a, b| {
        b.created_at
            .cmp(&a.created_at)
            .then_with(|| a.session_id.cmp(&b.session_id))
    });
    out
}

/// Scans events in ascending `seq` order using ANDed [`SessionEventResultFilter`] clauses.
#[must_use]
pub fn filter_events(log: &SessionLog, filters: &[SessionEventResultFilter]) -> Vec<SessionEventRecord> {
    log.events()
        .iter()
        .filter(|ev| {
            let surf = classify_surface(ev.kind);
            filters.iter().all(|f| match f {
                SessionEventResultFilter::Seq { min, max } => {
                    min.is_none_or(|m| ev.seq >= m) && max.is_none_or(|m| ev.seq <= m)
                }
                SessionEventResultFilter::Time { min, max } => {
                    min.is_none_or(|m| ev.timestamp_ms >= m)
                        && max.is_none_or(|m| ev.timestamp_ms <= m)
                }
                SessionEventResultFilter::Type { values } => values.contains(&ev.kind),
                SessionEventResultFilter::Surface { values } => values.contains(&surf),
                SessionEventResultFilter::Text { text } => {
                    let needle = text.trim().to_lowercase();
                    if needle.is_empty() {
                        return true;
                    }
                    ev.payload.to_string().to_lowercase().contains(&needle)
                }
            })
        })
        .map(|ev| SessionEventRecord {
            session_id: log.session_id,
            seq: ev.seq,
            kind: ev.kind,
            timestamp_ms: ev.timestamp_ms,
            surface: classify_surface(ev.kind),
        })
        .collect()
}

/// Reads one event plus a bounded `[seq - before, seq + after]` raw-log context window.
pub fn read_event_window(
    log: &SessionLog,
    target_seq: u64,
    before: usize,
    after: usize,
) -> Result<SessionEventWindow, SessionQueryError> {
    let events = log.events();
    let Some(pos) = events.iter().position(|e| e.seq == target_seq) else {
        return Err(SessionQueryError::new(
            SessionQueryErrorCode::EventNotFound,
            format!("event seq {target_seq} not found"),
        ));
    };
    let start = pos.saturating_sub(before);
    let end = (pos + after).min(events.len().saturating_sub(1));
    let slice = events[start..=end].to_vec();
    Ok(SessionEventWindow {
        session_id: log.session_id,
        target: events[pos].clone(),
        start_seq: slice.first().map(|e| e.seq).unwrap_or(target_seq),
        end_seq: slice.last().map(|e| e.seq).unwrap_or(target_seq),
        events: slice,
    })
}

fn build_descendants(
    parent_id: Uuid,
    children_map: &BTreeMap<Uuid, Vec<SessionRecord>>,
    visited: &mut HashSet<Uuid>,
) -> Vec<SessionLineageNode> {
    let Some(children) = children_map.get(&parent_id) else {
        return Vec::new();
    };
    let mut nodes = Vec::new();
    for child in children {
        if !visited.insert(child.session_id) {
            continue;
        }
        let descendants = build_descendants(child.session_id, children_map, visited);
        nodes.push(SessionLineageNode {
            session: child.clone(),
            descendants,
        });
    }
    nodes
}

/// Traces ancestors and descendants of `target_id` with ancestry cycle detection.
pub fn trace_session_lineage(
    corpus: &[SessionRecord],
    target_id: Uuid,
) -> Result<SessionLineageTrace, SessionQueryError> {
    let by_id: BTreeMap<Uuid, &SessionRecord> =
        corpus.iter().map(|r| (r.session_id, r)).collect();
    let Some(target) = by_id.get(&target_id).copied() else {
        return Err(SessionQueryError::new(
            SessionQueryErrorCode::SessionNotFound,
            format!("session {target_id} not found"),
        ));
    };

    let mut ancestors = Vec::new();
    let mut seen = HashSet::new();
    seen.insert(target_id);
    let mut cur_parent = target.parent_id;
    let mut unresolved_parent_id = None;
    let mut root = target.clone();

    while let Some(pid) = cur_parent {
        if !seen.insert(pid) {
            return Err(SessionQueryError::new(
                SessionQueryErrorCode::InvalidLineage,
                format!("ancestry cycle detected at session {pid}"),
            ));
        }
        match by_id.get(&pid).copied() {
            Some(parent_rec) => {
                ancestors.push(parent_rec.clone());
                root = parent_rec.clone();
                cur_parent = parent_rec.parent_id;
            }
            None => {
                unresolved_parent_id = Some(pid);
                break;
            }
        }
    }

    let mut children_map: BTreeMap<Uuid, Vec<SessionRecord>> = BTreeMap::new();
    for rec in corpus {
        if let Some(pid) = rec.parent_id {
            children_map.entry(pid).or_default().push(rec.clone());
        }
    }
    let mut desc_visited = HashSet::new();
    desc_visited.insert(target_id);
    let descendants = build_descendants(target_id, &children_map, &mut desc_visited);

    let complete = unresolved_parent_id.is_none();
    Ok(SessionLineageTrace {
        target: target.clone(),
        ancestors,
        descendants,
        complete,
        root: complete.then_some(root),
        unresolved_parent_id,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn filters_sessions_events_and_windows() {
        let s1 = Uuid::from_u128(1);
        let s2 = Uuid::from_u128(2);
        let corpus = vec![
            SessionRecord {
                session_id: s1,
                cwd: Some("/repo/a".into()),
                parent_id: None,
                created_at: 100,
                live: true,
                persisted: true,
                format_status: Some("current".into()),
            },
            SessionRecord {
                session_id: s2,
                cwd: Some("/repo/b".into()),
                parent_id: Some(s1),
                created_at: 200,
                live: false,
                persisted: true,
                format_status: Some("current".into()),
            },
        ];
        let live = filter_sessions(
            &corpus,
            &[SessionResultFilter::Availability {
                values: vec![SessionAvailability::Live],
            }],
        );
        assert_eq!(live.len(), 1);
        assert_eq!(live[0].session_id, s1);

        let mut log = SessionLog::new(s1);
        log.append(0, 0, "t0", SessionEventKind::TurnStart, 1, json!({}));
        log.append(
            0,
            1,
            "u0",
            SessionEventKind::UserMessage,
            2,
            json!({"text": "Audit Merkle chain"}),
        );
        log.append(0, 2, "t0", SessionEventKind::TurnEnd, 3, json!({}));

        let hits = filter_events(
            &log,
            &[
                SessionEventResultFilter::Surface {
                    values: vec![SessionEventSurface::Current],
                },
                SessionEventResultFilter::Text {
                    text: "merkle".into(),
                },
            ],
        );
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].seq, 1);

        let win = read_event_window(&log, 1, 1, 1).unwrap();
        assert_eq!(win.start_seq, 0);
        assert_eq!(win.end_seq, 2);
        assert_eq!(win.events.len(), 3);
    }

    #[test]
    fn traces_lineage_and_detects_cycles() {
        let root_id = Uuid::from_u128(10);
        let child_id = Uuid::from_u128(11);
        let corpus = vec![
            SessionRecord {
                session_id: root_id,
                cwd: None,
                parent_id: None,
                created_at: 1,
                live: true,
                persisted: true,
                format_status: None,
            },
            SessionRecord {
                session_id: child_id,
                cwd: None,
                parent_id: Some(root_id),
                created_at: 2,
                live: true,
                persisted: true,
                format_status: None,
            },
        ];
        let trace = trace_session_lineage(&corpus, child_id).unwrap();
        assert!(trace.complete);
        assert_eq!(trace.root.unwrap().session_id, root_id);
        assert_eq!(trace.ancestors.len(), 1);

        let cyclic = vec![
            SessionRecord {
                session_id: root_id,
                parent_id: Some(child_id),
                ..corpus[0].clone()
            },
            corpus[1].clone(),
        ];
        let err = trace_session_lineage(&cyclic, child_id).unwrap_err();
        assert_eq!(err.code, SessionQueryErrorCode::InvalidLineage);
    }
}
