// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/session-search.md`, MIT).
//!
//! Six explicit semantic search fields, workspace/global scopes, exact UTF-16
//! code-unit highlight intervals `[start, end)`, single-session search, and
//! the closed 10-variant `SessionSearchErrorCode` taxonomy.

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::session::{SessionEventKind, SessionLog};

/// Searchable semantic fields across session titles and events.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SessionSearchField {
    Title,
    Prompt,
    Response,
    Thinking,
    ToolCall,
    ToolResult,
}

/// Cross-session search scope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum SessionSearchScope {
    Global,
    Workspace { paths: Vec<String> },
}

/// Half-open UTF-16 code-unit highlight interval `[start, end)` inside a snippet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionSearchHighlightSpan {
    pub start: usize,
    pub end: usize,
}

/// Highlighted excerpt from one matched semantic field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionSearchMatch {
    pub field: SessionSearchField,
    pub seq: Option<u64>,
    pub time: u64,
    pub snippet: String,
    pub highlights: Vec<SessionSearchHighlightSpan>,
}

/// Static capabilities of a session search backend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionSearchCapabilities {
    pub enabled: bool,
    pub indexed_fields: Vec<SessionSearchField>,
    pub max_limit: usize,
}

/// Result of searching semantic fields within one session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionSearchWithinResult {
    pub session_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    pub items: Vec<SessionSearchMatch>,
    pub has_more: bool,
    pub complete: bool,
}

/// Exact 10-variant upstream failure taxonomy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionSearchErrorCode {
    #[serde(rename = "SESSION_SEARCH_ABORTED")]
    Aborted,
    #[serde(rename = "SESSION_SEARCH_CLOSED")]
    Closed,
    #[serde(rename = "SESSION_SEARCH_DISABLED")]
    Disabled,
    #[serde(rename = "SESSION_SEARCH_INDEX_FAILED")]
    IndexFailed,
    #[serde(rename = "SESSION_SEARCH_INVALID_CONFIG")]
    InvalidConfig,
    #[serde(rename = "SESSION_SEARCH_INVALID_FILTER")]
    InvalidFilter,
    #[serde(rename = "SESSION_SEARCH_INVALID_LIMIT")]
    InvalidLimit,
    #[serde(rename = "SESSION_SEARCH_INVALID_QUERY")]
    InvalidQuery,
    #[serde(rename = "SESSION_SEARCH_SESSION_NOT_FOUND")]
    SessionNotFound,
    #[serde(rename = "SESSION_SEARCH_SOURCE_UNAVAILABLE")]
    SourceUnavailable,
}

/// Structured session-search error.
#[derive(Debug, Error, PartialEq, Eq)]
#[error("{code:?}: {message}")]
pub struct SessionSearchError {
    pub code: SessionSearchErrorCode,
    pub message: String,
}

impl SessionSearchError {
    fn new(code: SessionSearchErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

/// Computes non-overlapping, ascending UTF-16 code-unit highlight spans `[start, end)`.
#[must_use]
pub fn find_utf16_highlights(snippet: &str, query: &str) -> Vec<SessionSearchHighlightSpan> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return Vec::new();
    }
    let hay = snippet.to_lowercase();
    let mut spans = Vec::new();
    let mut search_from = 0usize;
    while let Some(rel) = hay[search_from..].find(&needle) {
        let byte_start = search_from + rel;
        let byte_end = byte_start + needle.len();
        let start = hay[..byte_start].encode_utf16().count();
        let end = start + hay[byte_start..byte_end].encode_utf16().count();
        if end > start {
            spans.push(SessionSearchHighlightSpan { start, end });
        }
        search_from = byte_end;
    }
    spans
}

fn event_field_and_text(ev: &crate::session::SessionEvent) -> Option<(SessionSearchField, String)> {
    match ev.kind {
        SessionEventKind::UserMessage => {
            let text = ev.payload.get("text").and_then(|v| v.as_str())?;
            Some((SessionSearchField::Prompt, text.to_owned()))
        }
        SessionEventKind::AssistantMessage => {
            if let Some(text) = ev.payload.get("text").and_then(|v| v.as_str()) {
                return Some((SessionSearchField::Response, text.to_owned()));
            }
            if let Some(th) = ev.payload.get("thinking").and_then(|v| v.as_str()) {
                return Some((SessionSearchField::Thinking, th.to_owned()));
            }
            None
        }
        SessionEventKind::ToolCall => Some((SessionSearchField::ToolCall, ev.payload.to_string())),
        SessionEventKind::ToolResult => {
            Some((SessionSearchField::ToolResult, ev.payload.to_string()))
        }
        _ => None,
    }
}

/// Searches semantic fields inside one session with UTF-16 highlight offsets.
pub fn search_within_session(
    log: &SessionLog,
    title: Option<&str>,
    cwd: Option<&str>,
    query: &str,
    fields: Option<&[SessionSearchField]>,
    limit: usize,
) -> Result<SessionSearchWithinResult, SessionSearchError> {
    let trimmed = query.trim();
    if trimmed.is_empty() || trimmed.contains('\0') {
        return Err(SessionSearchError::new(
            SessionSearchErrorCode::InvalidQuery,
            "query must be non-empty and must not contain NUL",
        ));
    }
    if limit == 0 {
        return Err(SessionSearchError::new(
            SessionSearchErrorCode::InvalidLimit,
            "limit must be a positive integer",
        ));
    }
    if let Some(sel) = fields {
        if sel.is_empty() {
            return Err(SessionSearchError::new(
                SessionSearchErrorCode::InvalidFilter,
                "fields filter must not be empty when specified",
            ));
        }
    }

    let allowed = |f: SessionSearchField| fields.is_none_or(|sel| sel.contains(&f));
    let mut matches = Vec::new();

    if allowed(SessionSearchField::Title) {
        if let Some(t) = title {
            let hl = find_utf16_highlights(t, trimmed);
            if !hl.is_empty() {
                matches.push(SessionSearchMatch {
                    field: SessionSearchField::Title,
                    seq: None,
                    time: log.events().first().map(|e| e.timestamp_ms).unwrap_or(0),
                    snippet: t.to_owned(),
                    highlights: hl,
                });
            }
        }
    }

    for ev in log.events() {
        let Some((field, text)) = event_field_and_text(ev) else {
            continue;
        };
        if !allowed(field) {
            continue;
        }
        let hl = find_utf16_highlights(&text, trimmed);
        if !hl.is_empty() {
            matches.push(SessionSearchMatch {
                field,
                seq: Some(ev.seq),
                time: ev.timestamp_ms,
                snippet: text,
                highlights: hl,
            });
        }
    }

    let has_more = matches.len() > limit;
    matches.truncate(limit);

    Ok(SessionSearchWithinResult {
        session_id: log.session_id,
        cwd: cwd.map(str::to_owned),
        items: matches,
        has_more,
        complete: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn highlights_use_utf16_code_unit_offsets_with_unicode_prefix() {
        // Emoji occupies 2 UTF-16 code units.
        let text = "😀 Rust audit rust";
        let spans = find_utf16_highlights(text, "rust");
        assert_eq!(spans.len(), 2);
        assert_eq!(spans[0], SessionSearchHighlightSpan { start: 3, end: 7 });
        assert_eq!(spans[1], SessionSearchHighlightSpan { start: 14, end: 18 });
    }

    #[test]
    fn search_within_validates_query_limit_and_fields() {
        let mut log = SessionLog::new(Uuid::from_u128(1));
        log.append(
            0,
            0,
            "u0",
            SessionEventKind::UserMessage,
            10,
            json!({"text": "Check Merkle proof"}),
        );
        assert_eq!(
            search_within_session(&log, None, None, "   ", None, 10)
                .unwrap_err()
                .code,
            SessionSearchErrorCode::InvalidQuery
        );
        assert_eq!(
            search_within_session(&log, None, None, "merkle", Some(&[]), 10)
                .unwrap_err()
                .code,
            SessionSearchErrorCode::InvalidFilter
        );
        let res = search_within_session(
            &log,
            Some("Merkle Session"),
            Some("/repo"),
            "merkle",
            None,
            1,
        )
        .unwrap();
        assert_eq!(res.items.len(), 1);
        assert_eq!(res.items[0].field, SessionSearchField::Title);
        assert_eq!(res.items[0].seq, None);
        assert!(res.has_more);
    }
}
