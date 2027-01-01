// SPDX-License-Identifier: Apache-2.0
//! Clean-room pure-Rust owner-fenced background-job registry inspired by
//! `deepseek-ai/deepseek-harness` (`packages/jobs`, MIT).
//!
//! Every job belongs to the `owner_session_id` that started it; cross-session
//! reads or cancellations fail closed with [`JobError::AccessDenied`].

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// Lifecycle state of one background job.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobState {
    Running,
    Completed,
    Failed,
    Cancelled,
}

/// Snapshot of one owner-fenced background job.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobRecord {
    pub id: Uuid,
    pub owner_session_id: Uuid,
    pub label: String,
    pub state: JobState,
    pub output_tail: String,
    pub exit_code: Option<i32>,
    pub started_at_ms: u64,
    pub finished_at_ms: Option<u64>,
}

/// Completion notice emitted when a job reaches a terminal state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobCompletionNotice {
    pub job_id: Uuid,
    pub owner_session_id: Uuid,
    pub state: JobState,
    pub exit_code: Option<i32>,
}

/// Errors produced by [`JobRegistry`] operations.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum JobError {
    #[error("job label must not be empty")]
    EmptyLabel,
    #[error("job {0} not found")]
    NotFound(Uuid),
    #[error("job {job_id} belongs to another session")]
    AccessDenied { job_id: Uuid },
    #[error("job {0} already finished")]
    AlreadyFinished(Uuid),
}

/// Owner-fenced background-job registry with bounded output tails.
#[derive(Debug, Clone)]
pub struct JobRegistry {
    max_tail_bytes: usize,
    jobs: BTreeMap<Uuid, JobRecord>,
    notices: Vec<JobCompletionNotice>,
}

impl Default for JobRegistry {
    fn default() -> Self {
        Self::new(4096)
    }
}

fn trim_utf8_tail(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes {
        return s.to_owned();
    }
    let start = s.len().saturating_sub(max_bytes);
    let safe = s
        .char_indices()
        .map(|(i, _)| i)
        .find(|&i| i >= start)
        .unwrap_or(s.len());
    s[safe..].to_owned()
}

impl JobRegistry {
    #[must_use]
    pub fn new(max_tail_bytes: usize) -> Self {
        Self {
            max_tail_bytes: max_tail_bytes.max(16),
            jobs: BTreeMap::new(),
            notices: Vec::new(),
        }
    }

    pub fn start(
        &mut self,
        id: Uuid,
        owner_session_id: Uuid,
        label: impl Into<String>,
        started_at_ms: u64,
    ) -> Result<&JobRecord, JobError> {
        let label = label.into();
        if label.trim().is_empty() {
            return Err(JobError::EmptyLabel);
        }
        self.jobs.insert(
            id,
            JobRecord {
                id,
                owner_session_id,
                label,
                state: JobState::Running,
                output_tail: String::new(),
                exit_code: None,
                started_at_ms,
                finished_at_ms: None,
            },
        );
        Ok(&self.jobs[&id])
    }

    pub fn append_output(&mut self, id: Uuid, owner: Uuid, chunk: &str) -> Result<(), JobError> {
        let max_tail = self.max_tail_bytes;
        let job = self.get_mut_owned(id, owner)?;
        if job.state != JobState::Running {
            return Err(JobError::AlreadyFinished(id));
        }
        job.output_tail.push_str(chunk);
        job.output_tail = trim_utf8_tail(&job.output_tail, max_tail);
        Ok(())
    }

    pub fn finish(
        &mut self,
        id: Uuid,
        owner: Uuid,
        state: JobState,
        exit_code: Option<i32>,
        finished_at_ms: u64,
    ) -> Result<JobCompletionNotice, JobError> {
        let job = self.get_mut_owned(id, owner)?;
        if job.state != JobState::Running {
            return Err(JobError::AlreadyFinished(id));
        }
        job.state = state;
        job.exit_code = exit_code;
        job.finished_at_ms = Some(finished_at_ms);
        let notice = JobCompletionNotice {
            job_id: id,
            owner_session_id: owner,
            state,
            exit_code,
        };
        self.notices.push(notice.clone());
        Ok(notice)
    }

    pub fn cancel(&mut self, id: Uuid, owner: Uuid, now_ms: u64) -> Result<JobCompletionNotice, JobError> {
        self.finish(id, owner, JobState::Cancelled, None, now_ms)
    }

    #[must_use]
    pub fn list_for_session(&self, owner: Uuid) -> Vec<&JobRecord> {
        self.jobs
            .values()
            .filter(|j| j.owner_session_id == owner)
            .collect()
    }

    pub fn drain_notices_for_session(&mut self, owner: Uuid) -> Vec<JobCompletionNotice> {
        let mut out = Vec::new();
        let mut keep = Vec::new();
        for n in self.notices.drain(..) {
            if n.owner_session_id == owner {
                out.push(n);
            } else {
                keep.push(n);
            }
        }
        self.notices = keep;
        out
    }

    fn get_mut_owned(&mut self, id: Uuid, owner: Uuid) -> Result<&mut JobRecord, JobError> {
        let job = self.jobs.get_mut(&id).ok_or(JobError::NotFound(id))?;
        if job.owner_session_id != owner {
            return Err(JobError::AccessDenied { job_id: id });
        }
        Ok(job)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jobs_fence_ownership_cap_utf8_tail_and_emit_notices() {
        let s1 = Uuid::from_u128(1);
        let s2 = Uuid::from_u128(2);
        let j1 = Uuid::from_u128(100);
        let mut reg = JobRegistry::new(16);
        reg.start(j1, s1, "cargo test", 10).unwrap();

        assert_eq!(
            reg.cancel(j1, s2, 20),
            Err(JobError::AccessDenied { job_id: j1 })
        );
        assert!(reg.list_for_session(s2).is_empty());

        reg.append_output(j1, s1, "0123456789abcdefghij").unwrap();
        assert!(reg.list_for_session(s1)[0].output_tail.len() <= 16);

        let notice = reg.finish(j1, s1, JobState::Completed, Some(0), 50).unwrap();
        assert_eq!(notice.exit_code, Some(0));
        assert_eq!(reg.drain_notices_for_session(s1).len(), 1);
        assert!(reg.drain_notices_for_session(s1).is_empty());
    }
}
