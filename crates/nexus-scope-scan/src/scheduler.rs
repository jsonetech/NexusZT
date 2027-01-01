// SPDX-License-Identifier: Apache-2.0
//! Bounded priority scheduler enforcing [`TargetScope`] on enqueue.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::target::{ScanStage, TargetScope};
use crate::ScopeScanError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScanStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScanTask {
    pub id: Uuid,
    pub target: String,
    pub stage: ScanStage,
    pub priority: u32,
    pub status: ScanStatus,
}

/// Deterministic, bounded priority queue for scope-verified scan tasks.
#[derive(Debug)]
pub struct ScanScheduler {
    scope: TargetScope,
    max_pending: usize,
    queue: VecDeque<ScanTask>,
}

impl ScanScheduler {
    #[must_use]
    pub fn new(scope: TargetScope, max_pending: usize) -> Self {
        Self {
            scope,
            max_pending,
            queue: VecDeque::new(),
        }
    }

    /// Validate `target` against `scope` and enqueue a task if below capacity.
    pub fn enqueue(
        &mut self,
        target: &str,
        stage: ScanStage,
        priority: u32,
    ) -> Result<ScanTask, ScopeScanError> {
        let normalized = self.scope.validate(target)?;
        if self.queue.len() >= self.max_pending {
            return Err(ScopeScanError::QueueFull(self.max_pending));
        }
        let task = ScanTask {
            id: Uuid::new_v4(),
            target: normalized,
            stage,
            priority,
            status: ScanStatus::Pending,
        };
        self.queue.push_back(task.clone());
        Ok(task)
    }

    /// Pop the highest-priority pending task and mark it `Running`.
    pub fn next_task(&mut self) -> Option<ScanTask> {
        if self.queue.is_empty() {
            return None;
        }
        let mut best_idx = 0usize;
        for (idx, item) in self.queue.iter().enumerate().skip(1) {
            if item.priority > self.queue[best_idx].priority {
                best_idx = idx;
            }
        }
        let mut task = self.queue.remove(best_idx)?;
        task.status = ScanStatus::Running;
        Some(task)
    }

    #[must_use]
    pub fn pending(&self) -> usize {
        self.queue.len()
    }
}
