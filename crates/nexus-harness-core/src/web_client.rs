// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/web-client.md`, MIT).
//!
//! Host-side reading-reminder state machine (`SessionReadState`,
//! `SessionReadAction`): monotonic `read_turn` bounded by `completed_turn`,
//! independent `manual_unread` flag.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Whole reading-reminder record for one session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionReadState {
    pub session_id: Uuid,
    pub completed_turn: u64,
    pub failed: bool,
    pub read_turn: u64,
    pub manual_unread: bool,
}

impl SessionReadState {
    #[must_use]
    pub fn is_unread(&self) -> bool {
        self.manual_unread || self.completed_turn > self.read_turn
    }
}

/// Reading-reminder mutation requested by a client.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum SessionReadAction {
    Unread,
    Read { through_turn: u64 },
    Acknowledge { through_turn: u64 },
}

/// Applies `action` monotonically without moving `read_turn` backwards or past `completed_turn`.
pub fn apply_read_action(state: &mut SessionReadState, action: SessionReadAction) {
    match action {
        SessionReadAction::Unread => {
            state.manual_unread = true;
        }
        SessionReadAction::Read { through_turn } => {
            state.manual_unread = false;
            let clamped = through_turn.min(state.completed_turn);
            if clamped > state.read_turn {
                state.read_turn = clamped;
            }
        }
        SessionReadAction::Acknowledge { through_turn } => {
            let clamped = through_turn.min(state.completed_turn);
            if clamped > state.read_turn {
                state.read_turn = clamped;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_position_advances_monotonically_and_clamps_to_completed_turn() {
        let mut s = SessionReadState {
            session_id: Uuid::nil(),
            completed_turn: 3,
            failed: false,
            read_turn: 1,
            manual_unread: false,
        };
        assert!(s.is_unread());
        apply_read_action(&mut s, SessionReadAction::Read { through_turn: 99 });
        assert_eq!(s.read_turn, 3);
        assert!(!s.is_unread());

        apply_read_action(&mut s, SessionReadAction::Unread);
        assert!(s.is_unread());
        apply_read_action(&mut s, SessionReadAction::Acknowledge { through_turn: 1 });
        assert_eq!(s.read_turn, 3);
        assert!(s.is_unread());
    }
}
