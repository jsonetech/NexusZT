// SPDX-License-Identifier: Apache-2.0
//! Clean-room pure-Rust host-owned task scheduler inspired by
//! `deepseek-ai/deepseek-harness` (`packages/schedule`, MIT).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// Delivery destination for a due scheduled task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ScheduleTarget {
    ExistingSession { session_id: Uuid },
    NewSession { title: String },
}

/// Recurrence rule for a scheduled task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ScheduleRule {
    OnceAtMs { at_ms: u64 },
    EveryMs { interval_ms: u64 },
}

/// Lifecycle state of a scheduled task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScheduleState {
    Active,
    Paused,
    Ended,
}

/// One host-owned persistent scheduled task record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleRecord {
    pub id: String,
    pub label: String,
    pub prompt: String,
    pub target: ScheduleTarget,
    pub rule: ScheduleRule,
    pub state: ScheduleState,
    pub next_run_ms: Option<u64>,
    pub last_run_ms: Option<u64>,
    pub run_count: u64,
}

/// Errors produced by [`ScheduleRegistry`] mutations.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ScheduleError {
    #[error("schedule id and label must not be empty")]
    EmptyField,
    #[error("interval_ms must be greater than zero")]
    ZeroInterval,
    #[error("schedule '{0}' not found")]
    NotFound(String),
    #[error("schedule '{0}' already exists")]
    DuplicateId(String),
}

/// Deterministic in-memory registry for host-owned scheduled tasks.
#[derive(Debug, Clone, Default)]
pub struct ScheduleRegistry {
    tasks: BTreeMap<String, ScheduleRecord>,
}

impl ScheduleRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn create(
        &mut self,
        id: impl Into<String>,
        label: impl Into<String>,
        prompt: impl Into<String>,
        target: ScheduleTarget,
        rule: ScheduleRule,
        now_ms: u64,
    ) -> Result<&ScheduleRecord, ScheduleError> {
        let id = id.into();
        let label = label.into();
        if id.trim().is_empty() || label.trim().is_empty() {
            return Err(ScheduleError::EmptyField);
        }
        if self.tasks.contains_key(&id) {
            return Err(ScheduleError::DuplicateId(id));
        }
        let next_run_ms = match rule {
            ScheduleRule::OnceAtMs { at_ms } => Some(at_ms),
            ScheduleRule::EveryMs { interval_ms } => {
                if interval_ms == 0 {
                    return Err(ScheduleError::ZeroInterval);
                }
                Some(now_ms.saturating_add(interval_ms))
            }
        };
        let rec = ScheduleRecord {
            id: id.clone(),
            label,
            prompt: prompt.into(),
            target,
            rule,
            state: ScheduleState::Active,
            next_run_ms,
            last_run_ms: None,
            run_count: 0,
        };
        self.tasks.insert(id.clone(), rec);
        Ok(&self.tasks[&id])
    }

    pub fn pause(&mut self, id: &str) -> Result<&ScheduleRecord, ScheduleError> {
        let task = self
            .tasks
            .get_mut(id)
            .ok_or_else(|| ScheduleError::NotFound(id.to_owned()))?;
        if task.state == ScheduleState::Active {
            task.state = ScheduleState::Paused;
        }
        Ok(task)
    }

    pub fn resume(&mut self, id: &str) -> Result<&ScheduleRecord, ScheduleError> {
        let task = self
            .tasks
            .get_mut(id)
            .ok_or_else(|| ScheduleError::NotFound(id.to_owned()))?;
        if task.state == ScheduleState::Paused {
            task.state = ScheduleState::Active;
        }
        Ok(task)
    }

    pub fn delete(&mut self, id: &str) -> Result<ScheduleRecord, ScheduleError> {
        self.tasks
            .remove(id)
            .ok_or_else(|| ScheduleError::NotFound(id.to_owned()))
    }

    /// Collects all active tasks due at or before `now_ms`, advancing their
    /// `next_run_ms` (or ending one-shot tasks).
    pub fn drain_due(&mut self, now_ms: u64) -> Vec<ScheduleRecord> {
        let mut fired = Vec::new();
        for task in self.tasks.values_mut() {
            if task.state != ScheduleState::Active {
                continue;
            }
            let Some(next) = task.next_run_ms else {
                continue;
            };
            if next <= now_ms {
                task.last_run_ms = Some(now_ms);
                task.run_count = task.run_count.saturating_add(1);
                match task.rule {
                    ScheduleRule::OnceAtMs { .. } => {
                        task.state = ScheduleState::Ended;
                        task.next_run_ms = None;
                    }
                    ScheduleRule::EveryMs { interval_ms } => {
                        task.next_run_ms = Some(now_ms.saturating_add(interval_ms));
                    }
                }
                fired.push(task.clone());
            }
        }
        fired
    }

    pub fn list(&self) -> Vec<&ScheduleRecord> {
        self.tasks.values().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schedule_fires_once_and_repeats_deterministically() {
        let mut reg = ScheduleRegistry::new();
        reg.create(
            "once-1",
            "Snapshot check",
            "check receipts",
            ScheduleTarget::NewSession {
                title: "Audit".into(),
            },
            ScheduleRule::OnceAtMs { at_ms: 100 },
            0,
        )
        .unwrap();
        reg.create(
            "rep-1",
            "Heartbeat",
            "ping",
            ScheduleTarget::ExistingSession {
                session_id: Uuid::nil(),
            },
            ScheduleRule::EveryMs { interval_ms: 50 },
            0,
        )
        .unwrap();

        assert!(reg.drain_due(49).is_empty());
        let d1 = reg.drain_due(60);
        assert_eq!(d1.len(), 1);
        assert_eq!(d1[0].id, "rep-1");

        let d2 = reg.drain_due(120);
        assert_eq!(d2.len(), 2);
        let once = d2.iter().find(|r| r.id == "once-1").unwrap();
        assert_eq!(once.state, ScheduleState::Ended);
        assert_eq!(once.next_run_ms, None);
    }

    #[test]
    fn schedule_rejects_zero_interval_and_respects_pause() {
        let mut reg = ScheduleRegistry::new();
        assert_eq!(
            reg.create(
                "bad",
                "Bad",
                "x",
                ScheduleTarget::NewSession { title: "t".into() },
                ScheduleRule::EveryMs { interval_ms: 0 },
                0,
            ),
            Err(ScheduleError::ZeroInterval)
        );
        reg.create(
            "p1",
            "Paused",
            "x",
            ScheduleTarget::NewSession { title: "t".into() },
            ScheduleRule::OnceAtMs { at_ms: 10 },
            0,
        )
        .unwrap();
        reg.pause("p1").unwrap();
        assert!(reg.drain_due(100).is_empty());
        reg.resume("p1").unwrap();
        assert_eq!(reg.drain_due(100).len(), 1);
    }
}
