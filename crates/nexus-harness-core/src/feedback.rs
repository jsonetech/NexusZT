// SPDX-License-Identifier: Apache-2.0
//! Clean-room pure-Rust turn feedback ledger inspired by
//! `deepseek-ai/deepseek-harness` (`packages/feedback`, MIT).

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Classification of operator feedback on one session event/turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FeedbackKind {
    Positive,
    Negative,
    BugReport,
}

/// One immutable feedback record anchored to `(session_id, seq)`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeedbackEntry {
    pub id: Uuid,
    pub session_id: Uuid,
    pub seq: u64,
    pub kind: FeedbackKind,
    pub comment: Option<String>,
    pub created_at_ms: u64,
}

/// Append-only feedback ledger.
#[derive(Debug, Clone, Default)]
pub struct FeedbackLedger {
    entries: Vec<FeedbackEntry>,
}

impl FeedbackLedger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(
        &mut self,
        id: Uuid,
        session_id: Uuid,
        seq: u64,
        kind: FeedbackKind,
        comment: Option<String>,
        created_at_ms: u64,
    ) -> &FeedbackEntry {
        self.entries.push(FeedbackEntry {
            id,
            session_id,
            seq,
            kind,
            comment,
            created_at_ms,
        });
        self.entries.last().expect("just pushed")
    }

    pub fn for_session(&self, session_id: Uuid) -> Vec<&FeedbackEntry> {
        self.entries
            .iter()
            .filter(|e| e.session_id == session_id)
            .collect()
    }

    pub fn list(&self) -> &[FeedbackEntry] {
        &self.entries
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feedback_ledger_appends_and_filters_by_session() {
        let mut ledger = FeedbackLedger::new();
        let s1 = Uuid::from_u128(1);
        let s2 = Uuid::from_u128(2);
        ledger.record(Uuid::from_u128(10), s1, 3, FeedbackKind::Positive, Some("clean".into()), 100);
        ledger.record(Uuid::from_u128(11), s2, 1, FeedbackKind::Negative, None, 101);
        assert_eq!(ledger.for_session(s1).len(), 1);
        assert_eq!(ledger.list().len(), 2);
    }
}
