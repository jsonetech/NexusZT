// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/worktrees.md`, MIT).
//!
//! Pure domain state machine and pool-containment validator; OS `git worktree`
//! subprocess execution stays strictly outside this pure crate.

use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::session::{SessionEventKind, SessionLog};

/// Default relative directory holding managed worktree checkouts.
pub const DEFAULT_WORKTREE_POOL: &str = ".agents/worktrees";

/// One open pre-first-turn worktree request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreeRequest {
    pub from: Option<String>,
    pub name: Option<String>,
}

/// Created and entered worktree metadata recorded for a session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionWorktree {
    pub path: String,
    pub branch: String,
    pub from: Option<String>,
    pub base_commit: String,
    pub repository_root: String,
}

/// Durable payload of `worktree_event` log entries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum WorktreeRecord {
    Request {
        from: Option<String>,
        #[serde(default)]
        name: Option<String>,
    },
    Cancel,
    Created {
        worktree: SessionWorktree,
    },
    Restoring,
    Restored,
}

/// Folded lifecycle snapshot of a session's managed worktree.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionWorktreeState {
    pub open_request: Option<WorktreeRequest>,
    pub created: Option<SessionWorktree>,
    pub restoring: bool,
    pub first_turn_started: bool,
}

/// Errors carrying the upstream `WORKTREE_*` semantics.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum WorktreeError {
    #[error("WORKTREE_NOT_FOUND: invalid or escaping worktree name '{0}'")]
    NotFound(String),
    #[error("WORKTREE_SESSION_BUSY: cannot modify worktree request after turn started or creation completed")]
    SessionBusy,
}

/// Validates and resolves `name` strictly inside `<checkout_root>/.agents/worktrees/<name>`.
pub fn resolve_pool_path(checkout_root: &Path, name: &str) -> Result<PathBuf, WorktreeError> {
    let trimmed = name.trim();
    if trimmed.is_empty()
        || trimmed.contains('\0')
        || trimmed.starts_with('/')
        || trimmed.starts_with('\\')
    {
        return Err(WorktreeError::NotFound(name.to_owned()));
    }
    let pool = checkout_root.join(DEFAULT_WORKTREE_POOL);
    let mut out = pool;
    let mut depth = 0usize;
    for comp in Path::new(trimmed).components() {
        match comp {
            Component::Normal(seg) => {
                depth += 1;
                out.push(seg);
            }
            Component::CurDir => {}
            Component::ParentDir | Component::Prefix(_) | Component::RootDir => {
                return Err(WorktreeError::NotFound(name.to_owned()));
            }
        }
    }
    if depth == 0 {
        return Err(WorktreeError::NotFound(name.to_owned()));
    }
    Ok(out)
}

/// Deterministically folds `worktree_event` entries and turn boundaries from `log`.
#[must_use]
pub fn fold_session_worktree(log: &SessionLog) -> SessionWorktreeState {
    let mut state = SessionWorktreeState::default();
    for ev in log.events() {
        if ev.kind == SessionEventKind::TurnStart {
            state.first_turn_started = true;
        }
        let Some(raw) = ev.payload.get("worktree_event") else {
            continue;
        };
        if let Ok(rec) = serde_json::from_value::<WorktreeRecord>(raw.clone()) {
            match rec {
                WorktreeRecord::Request { from, name } => {
                    state.open_request = Some(WorktreeRequest { from, name });
                }
                WorktreeRecord::Cancel => {
                    state.open_request = None;
                }
                WorktreeRecord::Created { worktree } => {
                    state.open_request = None;
                    state.created = Some(worktree);
                    state.restoring = false;
                }
                WorktreeRecord::Restoring => {
                    state.restoring = true;
                }
                WorktreeRecord::Restored => {
                    state.restoring = false;
                }
            }
        }
    }
    state
}

/// Validates whether a new worktree request or cancellation is permitted.
pub fn validate_request_mutation(state: &SessionWorktreeState) -> Result<(), WorktreeError> {
    if state.first_turn_started || state.created.is_some() || state.restoring {
        return Err(WorktreeError::SessionBusy);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use uuid::Uuid;

    #[test]
    fn worktree_pool_blocks_escape_and_folds_session_lifecycle() {
        let root = Path::new("repo");
        let ok = resolve_pool_path(root, "feat-audit").unwrap();
        assert!(ok.ends_with(Path::new(".agents").join("worktrees").join("feat-audit")));
        assert_eq!(
            resolve_pool_path(root, "../escape"),
            Err(WorktreeError::NotFound("../escape".into()))
        );
        assert_eq!(
            resolve_pool_path(root, "/abs"),
            Err(WorktreeError::NotFound("/abs".into()))
        );

        let mut log = SessionLog::new(Uuid::nil());
        assert!(validate_request_mutation(&fold_session_worktree(&log)).is_ok());

        log.append(
            0,
            0,
            "wt1",
            SessionEventKind::SystemMessage,
            10,
            json!({"worktree_event": {"action": "request", "from": "main", "name": "wt-a"}}),
        );
        let s1 = fold_session_worktree(&log);
        assert_eq!(s1.open_request.as_ref().unwrap().name.as_deref(), Some("wt-a"));

        log.append(0, 1, "t0", SessionEventKind::TurnStart, 20, json!({}));
        assert_eq!(
            validate_request_mutation(&fold_session_worktree(&log)),
            Err(WorktreeError::SessionBusy)
        );
    }
}
