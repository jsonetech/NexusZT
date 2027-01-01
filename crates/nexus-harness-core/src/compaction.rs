// SPDX-License-Identifier: Apache-2.0
//! Clean-room pure-Rust session compaction engine inspired by
//! `deepseek-ai/deepseek-harness` (`compaction`, MIT).

use serde::{Deserialize, Serialize};

use crate::session::{SessionEvent, SessionLog};

/// Policy controlling how aggressively a [`SessionLog`] is compacted.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct CompactionConfig {
    pub max_events: usize,
    pub keep_recent_turns: u64,
}

impl Default for CompactionConfig {
    fn default() -> Self {
        Self {
            max_events: 200,
            keep_recent_turns: 4,
        }
    }
}

/// Deterministic compaction outcome preserving recent turns intact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompactionResult {
    pub kept: Vec<SessionEvent>,
    pub dropped_count: usize,
    pub summary_text: String,
    pub dropped_range: Option<(u64, u64)>,
}

/// Compacts `log` without mutating the canonical log: keeps events from the
/// most recent `keep_recent_turns` turns and summarizes older events with their
/// exact `(first_seq, last_seq)` range and anchor hash.
pub fn compact_session(log: &SessionLog, cfg: &CompactionConfig) -> CompactionResult {
    let events = log.events();
    if events.len() <= cfg.max_events {
        return CompactionResult {
            kept: events.to_vec(),
            dropped_count: 0,
            summary_text: String::new(),
            dropped_range: None,
        };
    }
    let max_turn = events.iter().map(|e| e.turn).max().unwrap_or(0);
    let cutoff = max_turn.saturating_sub(cfg.keep_recent_turns.saturating_sub(1));

    let mut dropped: Vec<&SessionEvent> = Vec::new();
    let mut kept: Vec<SessionEvent> = Vec::new();
    for ev in events {
        if ev.turn < cutoff {
            dropped.push(ev);
        } else {
            kept.push(ev.clone());
        }
    }

    if dropped.is_empty() {
        return CompactionResult {
            kept,
            dropped_count: 0,
            summary_text: String::new(),
            dropped_range: None,
        };
    }
    let first = dropped.first().map(|e| e.seq).unwrap_or(0);
    let last_ev = dropped.last().unwrap();
    let summary_text = format!(
        "compacted {} event(s) [seq {}..={}] anchored at {}",
        dropped.len(),
        first,
        last_ev.seq,
        &last_ev.self_hash[..last_ev.self_hash.len().min(12)]
    );
    CompactionResult {
        kept,
        dropped_count: dropped.len(),
        summary_text,
        dropped_range: Some((first, last_ev.seq)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::SessionEventKind;
    use serde_json::json;
    use uuid::Uuid;

    #[test]
    fn compact_preserves_recent_turns_and_summarizes_older() {
        let mut log = SessionLog::new(Uuid::nil());
        for t in 0..6u64 {
            log.append(t, 0, format!("c{t}"), SessionEventKind::TurnStart, t, json!({}));
        }
        let res = compact_session(
            &log,
            &CompactionConfig {
                max_events: 3,
                keep_recent_turns: 2,
            },
        );
        assert_eq!(res.dropped_count, 4);
        assert_eq!(res.dropped_range, Some((0, 3)));
        assert_eq!(res.kept.len(), 2);
        assert!(res.summary_text.contains("compacted 4 event(s)"));
    }
}
