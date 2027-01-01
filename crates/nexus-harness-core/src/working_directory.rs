// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/working-directory.md`, MIT).
//!
//! `workspace_root_change` is the sole event that moves a session's active
//! directory or execution host selection. Legacy `working_directory_change`
//! events are intentionally ignored.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::json;
use thiserror::Error;

use crate::session::{SessionEventKind, SessionLog};

/// Selected remote or alternate execution host handle recorded on a session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkingDirectoryHost {
    pub id: String,
    pub cwd: String,
}

/// Durable payload recorded under `workspace_root_change`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceRootChange {
    pub dir: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<WorkingDirectoryHost>,
}

/// Folded working-directory state for one session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkingDirectoryState {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original_project: Option<String>,
    pub current_dir: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<WorkingDirectoryHost>,
    pub change_count: u64,
}

/// Outcome of a directory or host update.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkingDirectoryUpdate {
    pub dir: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<WorkingDirectoryHost>,
    pub committed: bool,
    pub queue_notice: bool,
}

/// Errors matching the upstream `WORKING_DIRECTORY_*` semantics.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum WorkingDirectoryError {
    #[error("WORKING_DIRECTORY_INVALID: {0}")]
    Invalid(String),
    #[error("WORKING_DIRECTORY_NOT_FOUND: {0}")]
    NotFound(String),
    #[error("WORKING_DIRECTORY_UNAVAILABLE: {0}")]
    Unavailable(String),
}

fn resolve_dir(base: &str, requested: &str) -> Result<String, WorkingDirectoryError> {
    let trimmed = requested.trim();
    if trimmed.is_empty() || trimmed.contains('\0') {
        return Err(WorkingDirectoryError::Invalid(
            "directory path must be non-empty".into(),
        ));
    }
    let req_path = Path::new(trimmed);
    let combined = if req_path.is_absolute() || trimmed.starts_with('/') {
        PathBuf::from(trimmed)
    } else {
        Path::new(base).join(req_path)
    };
    Ok(normalize_slashes(&combined.to_string_lossy()))
}

fn normalize_slashes(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.len() > 1 {
        trimmed.trim_end_matches(['/', '\\']).to_owned()
    } else {
        trimmed.to_owned()
    }
}

/// Deterministically folds `workspace_root_change` events from `log`.
///
/// Legacy `working_directory_change` events are deliberately ignored.
pub fn fold_working_directory(
    log: &SessionLog,
    original_project: Option<&str>,
    fallback: Option<&str>,
) -> Result<WorkingDirectoryState, WorkingDirectoryError> {
    let initial = original_project
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| fallback.map(str::trim).filter(|s| !s.is_empty()))
        .ok_or_else(|| {
            WorkingDirectoryError::Unavailable(
                "session has no original project or fallback directory".into(),
            )
        })?;

    let mut current_dir = normalize_slashes(initial);
    let mut host: Option<WorkingDirectoryHost> = None;
    let mut change_count = 0u64;

    for ev in log.events() {
        // Legacy `working_directory_change` is intentionally ignored per spec.
        let Some(raw) = ev.payload.get("workspace_root_change") else {
            continue;
        };
        if let Ok(change) = serde_json::from_value::<WorkspaceRootChange>(raw.clone()) {
            if !change.dir.trim().is_empty() {
                current_dir = normalize_slashes(&change.dir);
                host = change.host;
                change_count += 1;
            }
        }
    }

    Ok(WorkingDirectoryState {
        original_project: original_project
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(normalize_slashes),
        current_dir,
        host,
        change_count,
    })
}

/// Moves the session's active directory (and optionally its execution host).
///
/// `host`:
/// - `Some(Some(h))` selects execution host `h`
/// - `Some(None)` explicitly selects the local host
/// - `None` selects local host when moving directory, or preserves selection when staying on the same directory
pub fn set_working_directory(
    log: &mut SessionLog,
    original_project: Option<&str>,
    fallback: Option<&str>,
    requested_path: &str,
    host: Option<Option<WorkingDirectoryHost>>,
    timestamp_ms: u64,
) -> Result<WorkingDirectoryUpdate, WorkingDirectoryError> {
    let state = fold_working_directory(log, original_project, fallback)?;
    let next_dir = resolve_dir(&state.current_dir, requested_path)?;
    let dir_changed = next_dir != state.current_dir;
    let next_host = match host {
        Some(explicit) => explicit,
        None if dir_changed => None,
        None => state.host.clone(),
    };
    let host_changed = next_host != state.host;

    if !dir_changed && !host_changed {
        return Ok(WorkingDirectoryUpdate {
            dir: state.current_dir,
            host: state.host,
            committed: false,
            queue_notice: false,
        });
    }

    let change = WorkspaceRootChange {
        dir: next_dir.clone(),
        host: next_host.clone(),
    };
    log.append(
        0,
        0,
        "cwd-change",
        SessionEventKind::SystemMessage,
        timestamp_ms,
        json!({ "workspace_root_change": change }),
    );
    let queue_notice = dir_changed && next_host.is_none();
    Ok(WorkingDirectoryUpdate {
        dir: next_dir,
        host: next_host,
        committed: true,
        queue_notice,
    })
}

/// Updates only the execution host selection without moving the directory or queuing a notice.
pub fn set_execution_host(
    log: &mut SessionLog,
    original_project: Option<&str>,
    fallback: Option<&str>,
    host: Option<WorkingDirectoryHost>,
    timestamp_ms: u64,
) -> Result<WorkingDirectoryUpdate, WorkingDirectoryError> {
    let state = fold_working_directory(log, original_project, fallback)?;
    if host == state.host {
        return Ok(WorkingDirectoryUpdate {
            dir: state.current_dir,
            host: state.host,
            committed: false,
            queue_notice: false,
        });
    }
    let change = WorkspaceRootChange {
        dir: state.current_dir.clone(),
        host: host.clone(),
    };
    log.append(
        0,
        0,
        "cwd-host",
        SessionEventKind::SystemMessage,
        timestamp_ms,
        json!({ "workspace_root_change": change }),
    );
    Ok(WorkingDirectoryUpdate {
        dir: state.current_dir,
        host,
        committed: true,
        queue_notice: false,
    })
}

/// Restores `original_project` when the current directory disappeared, preserving selected host.
pub fn recover_original_project(
    log: &mut SessionLog,
    original_project: Option<&str>,
    fallback: Option<&str>,
    current_exists: bool,
    original_exists: bool,
    timestamp_ms: u64,
) -> Result<WorkingDirectoryUpdate, WorkingDirectoryError> {
    let state = fold_working_directory(log, original_project, fallback)?;
    if current_exists {
        return Ok(WorkingDirectoryUpdate {
            dir: state.current_dir,
            host: state.host,
            committed: false,
            queue_notice: false,
        });
    }
    let Some(orig) = state.original_project.clone() else {
        return Err(WorkingDirectoryError::Unavailable(
            "original project missing".into(),
        ));
    };
    if !original_exists {
        return Err(WorkingDirectoryError::Unavailable(
            "original project is also unavailable".into(),
        ));
    }
    let change = WorkspaceRootChange {
        dir: orig.clone(),
        host: state.host.clone(),
    };
    log.append(
        0,
        0,
        "cwd-recover",
        SessionEventKind::SystemMessage,
        timestamp_ms,
        json!({ "workspace_root_change": change }),
    );
    let queue_notice = state.host.is_none();
    Ok(WorkingDirectoryUpdate {
        dir: orig,
        host: state.host,
        committed: true,
        queue_notice,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn ignores_legacy_events_and_tracks_host_and_recovery() {
        let mut log = SessionLog::new(Uuid::nil());
        log.append(
            0,
            0,
            "legacy",
            SessionEventKind::SystemMessage,
            1,
            json!({"working_directory_change": {"dir": "/evil/legacy"}}),
        );
        let initial = fold_working_directory(&log, Some("/repo/app"), None).unwrap();
        assert_eq!(initial.current_dir, "/repo/app");
        assert_eq!(initial.change_count, 0);

        let moved = set_working_directory(
            &mut log,
            Some("/repo/app"),
            None,
            "packages/core",
            None,
            10,
        )
        .unwrap();
        assert!(moved.committed);
        assert!(moved.queue_notice);
        assert!(moved.dir.ends_with("packages/core") || moved.dir.ends_with("packages\\core"));

        let remote = WorkingDirectoryHost {
            id: "runner-1".into(),
            cwd: "/srv/runner".into(),
        };
        let host_upd = set_execution_host(
            &mut log,
            Some("/repo/app"),
            None,
            Some(remote.clone()),
            20,
        )
        .unwrap();
        assert!(host_upd.committed);
        assert!(!host_upd.queue_notice);
        assert_eq!(host_upd.host, Some(remote.clone()));

        let rec = recover_original_project(
            &mut log,
            Some("/repo/app"),
            None,
            false,
            true,
            30,
        )
        .unwrap();
        assert!(rec.committed);
        assert_eq!(rec.dir, "/repo/app");
        assert_eq!(rec.host, Some(remote));
        assert!(!rec.queue_notice);
    }
}
