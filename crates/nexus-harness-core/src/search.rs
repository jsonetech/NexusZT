// SPDX-License-Identifier: Apache-2.0
//! Clean-room pure-Rust session search and cursor pagination inspired by
//! `deepseek-ai/deepseek-harness` (`session-search` / `session-query`, MIT).

use serde::{Deserialize, Serialize};

use crate::session::{SessionEvent, SessionEventKind, SessionLog};

/// Filter & limit parameters for searching a [`SessionLog`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SearchQuery {
    pub text: String,
    pub kind: Option<SessionEventKind>,
    pub turn: Option<u64>,
    pub limit: usize,
}

/// One ranked search hit inside a [`SessionLog`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchHit {
    pub seq: u64,
    pub turn: u64,
    pub correlation_id: String,
    pub kind: SessionEventKind,
    pub self_hash: String,
    pub score: u32,
    pub snippet: String,
}

/// One deterministic cursor-paginated slice of a [`SessionLog`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventPage {
    pub events: Vec<SessionEvent>,
    pub next_cursor: Option<u64>,
    pub total: usize,
}

fn payload_text(ev: &SessionEvent) -> String {
    match ev.payload.get("text").and_then(|v| v.as_str()) {
        Some(s) => s.to_owned(),
        None => ev.payload.to_string(),
    }
}

fn snippet_around(haystack: &str, needle_lower: &str, max_len: usize) -> String {
    if haystack.len() <= max_len {
        return haystack.to_owned();
    }
    let lower = haystack.to_lowercase();
    let start = if !needle_lower.is_empty() {
        lower
            .find(needle_lower)
            .map(|i| i.saturating_sub(max_len / 3))
            .unwrap_or(0)
    } else {
        0
    };
    let safe_start = haystack
        .char_indices()
        .map(|(i, _)| i)
        .take_while(|&i| i <= start)
        .last()
        .unwrap_or(0);
    let end = (safe_start + max_len).min(haystack.len());
    let safe_end = haystack
        .char_indices()
        .map(|(i, _)| i)
        .take_while(|&i| i <= end)
        .last()
        .unwrap_or(haystack.len());
    haystack[safe_start..safe_end].to_owned()
}

/// Searches `log` deterministically, scoring exact phrase and token matches.
pub fn search_events(log: &SessionLog, query: &SearchQuery) -> Vec<SearchHit> {
    let limit = if query.limit == 0 { 50 } else { query.limit };
    let needle = query.text.trim().to_lowercase();
    let tokens: Vec<&str> = needle.split_whitespace().collect();

    let mut hits: Vec<SearchHit> = Vec::new();
    for ev in log.events() {
        if let Some(ref k) = query.kind {
            if &ev.kind != k {
                continue;
            }
        }
        if let Some(t) = query.turn {
            if ev.turn != t {
                continue;
            }
        }
        let body = payload_text(ev);
        let body_lower = body.to_lowercase();
        let score = if needle.is_empty() {
            1
        } else {
            let mut s = 0u32;
            if body_lower.contains(&needle) {
                s += 100;
            }
            for t in &tokens {
                if body_lower.contains(t) {
                    s += 15;
                }
            }
            s
        };
        if score == 0 {
            continue;
        }
        hits.push(SearchHit {
            seq: ev.seq,
            turn: ev.turn,
            correlation_id: ev.correlation_id.clone(),
            kind: ev.kind,
            self_hash: ev.self_hash.clone(),
            score,
            snippet: snippet_around(&body, &needle, 140),
        });
    }

    hits.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.seq.cmp(&b.seq)));
    hits.truncate(limit);
    hits
}

/// Returns a cursor-paginated slice of `log` starting strictly after `cursor`.
pub fn paginate_events(log: &SessionLog, cursor: Option<u64>, limit: usize) -> EventPage {
    let page_size = if limit == 0 { 50 } else { limit };
    let total = log.events().len();
    let filtered: Vec<&SessionEvent> = log
        .events()
        .iter()
        .filter(|e| cursor.is_none_or(|c| e.seq > c))
        .collect();
    let has_more = filtered.len() > page_size;
    let events: Vec<SessionEvent> = filtered.into_iter().take(page_size).cloned().collect();
    let next_cursor = if has_more {
        events.last().map(|e| e.seq)
    } else {
        None
    };
    EventPage {
        events,
        next_cursor,
        total,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use uuid::Uuid;

    #[test]
    fn search_scores_exact_and_token_matches() {
        let mut log = SessionLog::new(Uuid::nil());
        log.append(0, 0, "t1", SessionEventKind::SystemMessage, 1, json!({"text": "Arbiter ready"}));
        log.append(0, 0, "t1", SessionEventKind::SystemMessage, 2, json!({"text": "Binding violation detected in ACP gate"}));
        log.append(0, 0, "t2", SessionEventKind::SystemMessage, 3, json!({"text": "ACP gate healthy"}));

        let hits = search_events(
            &log,
            &SearchQuery {
                text: "binding violation".into(),
                kind: None,
                turn: None,
                limit: 10,
            },
        );
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].seq, 1);
        assert!(hits[0].score >= 100);
    }

    #[test]
    fn paginate_advances_cursor_cleanly() {
        let mut log = SessionLog::new(Uuid::nil());
        for i in 1..=5 {
            log.append(0, 0, "t1", SessionEventKind::TurnStart, i, json!({"i": i}));
        }
        let p1 = paginate_events(&log, None, 2);
        assert_eq!(p1.events.len(), 2);
        assert_eq!(p1.next_cursor, Some(1));
        assert_eq!(p1.total, 5);

        let p2 = paginate_events(&log, p1.next_cursor, 2);
        assert_eq!(p2.events.len(), 2);
        assert_eq!(p2.next_cursor, Some(3));

        let p3 = paginate_events(&log, p2.next_cursor, 2);
        assert_eq!(p3.events.len(), 1);
        assert_eq!(p3.next_cursor, None);
    }
}
