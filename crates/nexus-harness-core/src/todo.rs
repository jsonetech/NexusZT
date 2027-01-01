// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/todo.md`, MIT).
//!
//! Whole-list `todo_write` snapshot (last-write-wins), pure replay fold, and
//! host-only advisory stale-list reminder projection.

use serde::{Deserialize, Serialize};
use serde_json::json;
use thiserror::Error;

use crate::session::{SessionEventKind, SessionLog};

/// Lifecycle state of one todo entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TodoStatus {
    Pending,
    InProgress,
    Completed,
}

/// One entry in an agent's wholesale-replaced todo list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TodoItem {
    pub content: String,
    pub status: TodoStatus,
}

/// Host-only advisory reminder snapshot when an unfinished list goes stale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TodoReminder {
    pub should_remind: bool,
    pub steps_since_update: usize,
    pub first_unfinished_index: Option<usize>,
    pub unfinished_count: usize,
    pub excerpt: Vec<TodoItem>,
}

/// Errors produced when validating a `todo_write` list.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum TodoError {
    #[error("todo item content must be non-empty")]
    EmptyContent,
}

/// Validates and appends a wholesale replacement `todo_write` snapshot.
pub fn write_todos(
    log: &mut SessionLog,
    todos: Vec<TodoItem>,
    timestamp_ms: u64,
) -> Result<(), TodoError> {
    for item in &todos {
        if item.content.trim().is_empty() {
            return Err(TodoError::EmptyContent);
        }
    }
    let step = log.events().len() as u64;
    log.append(
        0,
        step,
        "todo-write",
        SessionEventKind::SystemMessage,
        timestamp_ms,
        json!({ "todo_write": { "todos": todos } }),
    );
    Ok(())
}

/// Deterministically folds the latest wholesale `todo_write` list from `log`.
#[must_use]
pub fn fold_todos(log: &SessionLog) -> Vec<TodoItem> {
    let mut current = Vec::new();
    for ev in log.events() {
        let Some(raw) = ev.payload.get("todo_write").and_then(|v| v.get("todos")) else {
            continue;
        };
        if let Ok(list) = serde_json::from_value::<Vec<TodoItem>>(raw.clone()) {
            current = list;
        }
    }
    current
}

/// Computes the host-only advisory stale-list reminder projection.
///
/// Disarmed when the list is empty or all items are `completed`. Counts
/// `AssistantMessage` events since the last `todo_write` or `todo_reminder`.
#[must_use]
pub fn todo_reminder_snapshot(
    log: &SessionLog,
    interval_steps: usize,
    max_excerpt: usize,
) -> TodoReminder {
    let mut current: Vec<TodoItem> = Vec::new();
    let mut steps_since = 0usize;
    for ev in log.events() {
        if let Some(raw) = ev.payload.get("todo_write").and_then(|v| v.get("todos")) {
            if let Ok(list) = serde_json::from_value::<Vec<TodoItem>>(raw.clone()) {
                current = list;
                steps_since = 0;
            }
            continue;
        }
        if ev.payload.get("todo_reminder").is_some() {
            steps_since = 0;
            continue;
        }
        if ev.kind == SessionEventKind::AssistantMessage {
            steps_since += 1;
        }
    }

    let unfinished_indices: Vec<usize> = current
        .iter()
        .enumerate()
        .filter(|(_, item)| item.status != TodoStatus::Completed)
        .map(|(idx, _)| idx)
        .collect();
    let first_unfinished_index = unfinished_indices.first().copied();
    let unfinished_count = unfinished_indices.len();
    let should_remind =
        interval_steps > 0 && unfinished_count > 0 && steps_since >= interval_steps;

    let excerpt = if let (Some(center), cap) = (first_unfinished_index, max_excerpt.max(1)) {
        let half = cap / 2;
        let start = center.saturating_sub(half);
        let end = (start + cap).min(current.len());
        let adjusted_start = end.saturating_sub(cap);
        current[adjusted_start..end].to_vec()
    } else {
        Vec::new()
    };

    TodoReminder {
        should_remind,
        steps_since_update: steps_since,
        first_unfinished_index,
        unfinished_count,
        excerpt,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn todo_wholesale_replace_and_reminder_interval() {
        let mut log = SessionLog::new(Uuid::nil());
        assert_eq!(
            write_todos(
                &mut log,
                vec![TodoItem {
                    content: "   ".into(),
                    status: TodoStatus::Pending
                }],
                1
            ),
            Err(TodoError::EmptyContent)
        );

        write_todos(
            &mut log,
            vec![
                TodoItem {
                    content: "Done task".into(),
                    status: TodoStatus::Completed,
                },
                TodoItem {
                    content: "Active task".into(),
                    status: TodoStatus::InProgress,
                },
            ],
            2,
        )
        .unwrap();
        assert_eq!(fold_todos(&log).len(), 2);

        log.append(0, 1, "a1", SessionEventKind::AssistantMessage, 3, json!({}));
        assert!(!todo_reminder_snapshot(&log, 2, 3).should_remind);

        log.append(0, 2, "a2", SessionEventKind::AssistantMessage, 4, json!({}));
        let rem = todo_reminder_snapshot(&log, 2, 3);
        assert!(rem.should_remind);
        assert_eq!(rem.first_unfinished_index, Some(1));
        assert_eq!(rem.unfinished_count, 1);

        write_todos(
            &mut log,
            vec![TodoItem {
                content: "Done task".into(),
                status: TodoStatus::Completed,
            }],
            5,
        )
        .unwrap();
        let disarmed = todo_reminder_snapshot(&log, 2, 3);
        assert!(!disarmed.should_remind);
        assert_eq!(disarmed.unfinished_count, 0);
    }
}
