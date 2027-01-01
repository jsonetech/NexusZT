// SPDX-License-Identifier: Apache-2.0
//! Clean-room pure-Rust subagent delegation registry inspired by
//! `deepseek-ai/deepseek-harness` (`packages/subagent`, MIT).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// Execution backend mode for a delegated child agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubagentMode {
    SpawnInProcess,
    ForkInProcess,
    AcpExternal,
}

/// Lifecycle state of one delegated subagent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubagentState {
    Running,
    Completed,
    Interrupted,
    Failed,
}

/// Immutable identity and live status of a delegated child agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubagentRecord {
    pub id: Uuid,
    pub parent_session_id: Uuid,
    pub role: String,
    pub provider: String,
    pub mode: SubagentMode,
    pub state: SubagentState,
    pub summary: Option<String>,
}

/// Errors produced by [`SubagentRegistry`] operations.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum SubagentError {
    #[error("subagent role and provider must not be empty")]
    EmptyField,
    #[error("subagent {0} not found")]
    NotFound(Uuid),
    #[error("subagent {0} already exists")]
    Duplicate(Uuid),
}

/// Tracks every child agent created by a parent session across its lifecycle.
#[derive(Debug, Clone, Default)]
pub struct SubagentRegistry {
    children: BTreeMap<Uuid, SubagentRecord>,
}

impl SubagentRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn spawn(
        &mut self,
        id: Uuid,
        parent_session_id: Uuid,
        role: impl Into<String>,
        provider: impl Into<String>,
        mode: SubagentMode,
    ) -> Result<&SubagentRecord, SubagentError> {
        let role = role.into();
        let provider = provider.into();
        if role.trim().is_empty() || provider.trim().is_empty() {
            return Err(SubagentError::EmptyField);
        }
        if self.children.contains_key(&id) {
            return Err(SubagentError::Duplicate(id));
        }
        self.children.insert(
            id,
            SubagentRecord {
                id,
                parent_session_id,
                role,
                provider,
                mode,
                state: SubagentState::Running,
                summary: None,
            },
        );
        Ok(&self.children[&id])
    }

    pub fn finish(
        &mut self,
        id: Uuid,
        state: SubagentState,
        summary: Option<String>,
    ) -> Result<&SubagentRecord, SubagentError> {
        let child = self
            .children
            .get_mut(&id)
            .ok_or(SubagentError::NotFound(id))?;
        child.state = state;
        child.summary = summary;
        Ok(child)
    }

    pub fn interrupt(&mut self, id: Uuid, reason: impl Into<String>) -> Result<&SubagentRecord, SubagentError> {
        self.finish(id, SubagentState::Interrupted, Some(reason.into()))
    }

    pub fn list_for_parent(&self, parent_session_id: Uuid) -> Vec<&SubagentRecord> {
        self.children
            .values()
            .filter(|c| c.parent_session_id == parent_session_id)
            .collect()
    }

    pub fn list_all(&self) -> Vec<&SubagentRecord> {
        self.children.values().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subagent_registry_tracks_parent_discovery_and_interrupt() {
        let parent = Uuid::nil();
        let c1 = Uuid::from_u128(1);
        let c2 = Uuid::from_u128(2);
        let mut reg = SubagentRegistry::new();
        reg.spawn(c1, parent, "Verifier", "nexus-acp", SubagentMode::AcpExternal)
            .unwrap();
        reg.spawn(c2, parent, "Scanner", "ai-guard", SubagentMode::SpawnInProcess)
            .unwrap();

        assert_eq!(reg.list_for_parent(parent).len(), 2);
        reg.finish(c1, SubagentState::Completed, Some("proof valid".into()))
            .unwrap();
        reg.interrupt(c2, "operator cancelled").unwrap();

        let all = reg.list_for_parent(parent);
        assert_eq!(all[0].state, SubagentState::Completed);
        assert_eq!(all[1].state, SubagentState::Interrupted);
    }
}
