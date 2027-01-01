// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/terminal.md`, MIT).
//!
//! Persistent PTY session registry with exact-owner authorization, single
//! active send exclusivity, orthogonal `TerminalWaitReason` vs
//! `TerminalSessionStatus`, and backend type uniqueness.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// Why one interactive send returned control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TerminalWaitReason {
    StdinRead,
    InferredIdle,
    Timeout,
    SessionExit,
}

/// Top-level PTY process status (independent of `TerminalWaitReason`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum TerminalSessionStatus {
    Running,
    Exited {
        exit_code: Option<i32>,
        signal: Option<String>,
    },
}

/// Snapshot of one owner-scoped PTY session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TerminalSessionSnapshot {
    pub id: String,
    pub owner_session_id: Uuid,
    pub backend_type: String,
    pub status: TerminalSessionStatus,
    pub send_active: bool,
}

/// Errors produced by [`TerminalRegistry`].
#[derive(Debug, Error, PartialEq, Eq)]
pub enum TerminalError {
    #[error("duplicate terminal backend '{0}'")]
    DuplicateBackend(String),
    #[error("unknown terminal backend '{0}'")]
    UnknownBackend(String),
    #[error("terminal session '{0}' not found")]
    NotFound(String),
    #[error("owner mismatch for terminal session '{0}'")]
    OwnerMismatch(String),
    #[error("terminal session '{0}' already has an active send")]
    SendBusy(String),
}

/// Registry enforcing backend uniqueness, owner fencing, and exclusive sends.
#[derive(Debug, Default)]
pub struct TerminalRegistry {
    backends: BTreeSet<String>,
    sessions: BTreeMap<String, TerminalSessionSnapshot>,
    next_id: u64,
}

impl TerminalRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_backend(&mut self, backend_type: &str) -> Result<(), TerminalError> {
        let key = backend_type.trim();
        if key.is_empty() || !self.backends.insert(key.to_owned()) {
            return Err(TerminalError::DuplicateBackend(backend_type.to_owned()));
        }
        Ok(())
    }

    pub fn spawn(
        &mut self,
        owner_session_id: Uuid,
        backend_type: &str,
    ) -> Result<TerminalSessionSnapshot, TerminalError> {
        if !self.backends.contains(backend_type.trim()) {
            return Err(TerminalError::UnknownBackend(backend_type.to_owned()));
        }
        self.next_id += 1;
        let id = format!("pty-{}", self.next_id);
        let snap = TerminalSessionSnapshot {
            id: id.clone(),
            owner_session_id,
            backend_type: backend_type.trim().to_owned(),
            status: TerminalSessionStatus::Running,
            send_active: false,
        };
        self.sessions.insert(id, snap.clone());
        Ok(snap)
    }

    pub fn begin_send(&mut self, owner: Uuid, id: &str) -> Result<(), TerminalError> {
        let s = self
            .sessions
            .get_mut(id)
            .ok_or_else(|| TerminalError::NotFound(id.to_owned()))?;
        if s.owner_session_id != owner {
            return Err(TerminalError::OwnerMismatch(id.to_owned()));
        }
        if s.send_active {
            return Err(TerminalError::SendBusy(id.to_owned()));
        }
        s.send_active = true;
        Ok(())
    }

    pub fn finish_send(&mut self, owner: Uuid, id: &str) -> Result<(), TerminalError> {
        let s = self
            .sessions
            .get_mut(id)
            .ok_or_else(|| TerminalError::NotFound(id.to_owned()))?;
        if s.owner_session_id != owner {
            return Err(TerminalError::OwnerMismatch(id.to_owned()));
        }
        s.send_active = false;
        Ok(())
    }

    #[must_use]
    pub fn list(&self, owner: Uuid) -> Vec<TerminalSessionSnapshot> {
        self.sessions
            .values()
            .filter(|s| s.owner_session_id == owner)
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_owner_fencing_and_single_active_send() {
        let owner = Uuid::from_u128(1);
        let other = Uuid::from_u128(2);
        let mut reg = TerminalRegistry::new();
        reg.register_backend("conpty").unwrap();
        let snap = reg.spawn(owner, "conpty").unwrap();
        assert_eq!(reg.list(other).len(), 0);
        assert_eq!(reg.list(owner).len(), 1);
        assert!(reg.begin_send(owner, &snap.id).is_ok());
        assert_eq!(
            reg.begin_send(owner, &snap.id),
            Err(TerminalError::SendBusy(snap.id.clone()))
        );
        assert_eq!(
            reg.finish_send(other, &snap.id),
            Err(TerminalError::OwnerMismatch(snap.id.clone()))
        );
        assert!(reg.finish_send(owner, &snap.id).is_ok());
    }
}
