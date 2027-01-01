// SPDX-License-Identifier: Apache-2.0
//! Clean-room pure-Rust durable session goal domain inspired by
//! `deepseek-ai/deepseek-harness` (`packages/goal`, MIT).
//!
//! Each session owns at most one active completion objective projected
//! deterministically from `goal_change` entries in its [`SessionLog`].

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::session::SessionLog;

/// Lifecycle state of the single durable goal in a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GoalState {
    Active,
    Paused,
    Completed,
    Blocked,
    Cleared,
}

/// Durable completion objective for one session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoalRecord {
    pub id: String,
    pub objective: String,
    pub criteria: Vec<String>,
    pub state: GoalState,
    pub note: Option<String>,
    pub revision: u64,
    pub updated_seq: u64,
}

/// Human (`/goal`) or model (`create_goal` / `update_goal`) state transitions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum GoalCommand {
    Create {
        id: String,
        objective: String,
        #[serde(default)]
        criteria: Vec<String>,
    },
    Edit {
        objective: Option<String>,
        criteria: Option<Vec<String>>,
    },
    Pause {
        note: Option<String>,
    },
    Resume,
    Complete {
        note: Option<String>,
    },
    Block {
        reason: String,
    },
    Clear,
}

/// Errors produced by invalid [`GoalCommand`] transitions.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum GoalError {
    #[error("goal objective must not be empty")]
    EmptyObjective,
    #[error("no active goal exists for this command")]
    MissingGoal,
    #[error("goal is cleared and cannot transition without create")]
    GoalCleared,
}

/// Applies one validated [`GoalCommand`] to an existing optional [`GoalRecord`].
pub fn apply_goal_command(
    current: Option<&GoalRecord>,
    cmd: GoalCommand,
    seq: u64,
) -> Result<Option<GoalRecord>, GoalError> {
    match cmd {
        GoalCommand::Create {
            id,
            objective,
            criteria,
        } => {
            if objective.trim().is_empty() {
                return Err(GoalError::EmptyObjective);
            }
            let next_rev = current.map_or(1, |g| g.revision.saturating_add(1));
            Ok(Some(GoalRecord {
                id,
                objective,
                criteria,
                state: GoalState::Active,
                note: None,
                revision: next_rev,
                updated_seq: seq,
            }))
        }
        GoalCommand::Edit { objective, criteria } => {
            let prev = current.ok_or(GoalError::MissingGoal)?;
            if prev.state == GoalState::Cleared {
                return Err(GoalError::GoalCleared);
            }
            let next_obj = match objective {
                Some(o) if o.trim().is_empty() => return Err(GoalError::EmptyObjective),
                Some(o) => o,
                None => prev.objective.clone(),
            };
            Ok(Some(GoalRecord {
                id: prev.id.clone(),
                objective: next_obj,
                criteria: criteria.unwrap_or_else(|| prev.criteria.clone()),
                state: prev.state,
                note: prev.note.clone(),
                revision: prev.revision.saturating_add(1),
                updated_seq: seq,
            }))
        }
        GoalCommand::Pause { note } => transition(current, GoalState::Paused, note, seq),
        GoalCommand::Resume => transition(current, GoalState::Active, None, seq),
        GoalCommand::Complete { note } => transition(current, GoalState::Completed, note, seq),
        GoalCommand::Block { reason } => transition(current, GoalState::Blocked, Some(reason), seq),
        GoalCommand::Clear => {
            let prev = current.ok_or(GoalError::MissingGoal)?;
            Ok(Some(GoalRecord {
                id: prev.id.clone(),
                objective: prev.objective.clone(),
                criteria: prev.criteria.clone(),
                state: GoalState::Cleared,
                note: None,
                revision: prev.revision.saturating_add(1),
                updated_seq: seq,
            }))
        }
    }
}

fn transition(
    current: Option<&GoalRecord>,
    next_state: GoalState,
    note: Option<String>,
    seq: u64,
) -> Result<Option<GoalRecord>, GoalError> {
    let prev = current.ok_or(GoalError::MissingGoal)?;
    if prev.state == GoalState::Cleared {
        return Err(GoalError::GoalCleared);
    }
    Ok(Some(GoalRecord {
        id: prev.id.clone(),
        objective: prev.objective.clone(),
        criteria: prev.criteria.clone(),
        state: next_state,
        note,
        revision: prev.revision.saturating_add(1),
        updated_seq: seq,
    }))
}

/// Deterministically projects the current session goal from `goal_change`
/// payloads inside `log`.
pub fn project_goal(log: &SessionLog) -> Option<GoalRecord> {
    let mut current: Option<GoalRecord> = None;
    for ev in log.events() {
        let Some(raw) = ev.payload.get("goal_change") else {
            continue;
        };
        if let Ok(cmd) = serde_json::from_value::<GoalCommand>(raw.clone()) {
            if let Ok(next) = apply_goal_command(current.as_ref(), cmd, ev.seq) {
                current = next;
            }
        }
    }
    current.filter(|g| g.state != GoalState::Cleared)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::SessionEventKind;
    use serde_json::json;
    use uuid::Uuid;

    #[test]
    fn goal_lifecycle_projects_across_log_events() {
        let mut log = SessionLog::new(Uuid::nil());
        log.append(
            0,
            0,
            "g1",
            SessionEventKind::SystemMessage,
            1,
            json!({
                "goal_change": {
                    "op": "create",
                    "id": "goal-1",
                    "objective": "Verify receipt chain",
                    "criteria": ["all tests green"]
                }
            }),
        );
        log.append(
            1,
            0,
            "g2",
            SessionEventKind::SystemMessage,
            2,
            json!({"goal_change": {"op": "pause", "note": "waiting on operator"}}),
        );
        log.append(
            2,
            0,
            "g3",
            SessionEventKind::SystemMessage,
            3,
            json!({"goal_change": {"op": "complete", "note": "verified"}}),
        );
        let goal = project_goal(&log).expect("goal should be projected");
        assert_eq!(goal.id, "goal-1");
        assert_eq!(goal.state, GoalState::Completed);
        assert_eq!(goal.revision, 3);
        assert_eq!(goal.note.as_deref(), Some("verified"));
    }

    #[test]
    fn goal_clear_hides_projected_goal_and_rejects_empty_objective() {
        assert_eq!(
            apply_goal_command(
                None,
                GoalCommand::Create {
                    id: "g".into(),
                    objective: "   ".into(),
                    criteria: vec![],
                },
                0,
            ),
            Err(GoalError::EmptyObjective)
        );
        let g = apply_goal_command(
            None,
            GoalCommand::Create {
                id: "g".into(),
                objective: "Ship".into(),
                criteria: vec![],
            },
            1,
        )
        .unwrap()
        .unwrap();
        let cleared = apply_goal_command(Some(&g), GoalCommand::Clear, 2)
            .unwrap()
            .unwrap();
        assert_eq!(cleared.state, GoalState::Cleared);
        assert_eq!(
            apply_goal_command(Some(&cleared), GoalCommand::Resume, 3),
            Err(GoalError::GoalCleared)
        );
    }
}
