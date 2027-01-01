// SPDX-License-Identifier: Apache-2.0
//! Clean-room pure-Rust agent preset registry inspired by
//! `deepseek-ai/deepseek-harness` (`packages/preset`, MIT).
//!
//! Each agent selects a preset ID and sees the exact tools, skills, and
//! persona of its pinned immutable revision.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Composable agent persona attached to a preset revision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonaSpec {
    pub name: String,
    pub system_prompt: String,
}

/// Declarative capability bundle for one immutable preset revision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresetRevision {
    pub revision: u64,
    pub description: String,
    pub persona: PersonaSpec,
    pub tools: Vec<String>,
    pub skills: Vec<String>,
}

/// Named agent preset with retained immutable revision history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentPreset {
    pub id: String,
    pub active_revision: u64,
    pub revisions: Vec<PresetRevision>,
}

impl AgentPreset {
    pub fn active(&self) -> Option<&PresetRevision> {
        self.revisions
            .iter()
            .find(|r| r.revision == self.active_revision)
    }

    pub fn revision(&self, rev: u64) -> Option<&PresetRevision> {
        self.revisions.iter().find(|r| r.revision == rev)
    }
}

/// Errors returned by [`PresetRegistry`] mutations.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum PresetError {
    #[error("preset id must not be empty")]
    EmptyId,
    #[error("preset '{0}' not found")]
    NotFound(String),
    #[error("preset '{id}' has no revision {revision}")]
    RevisionNotFound { id: String, revision: u64 },
}

/// Registry owning named presets, their retained revisions, and selection.
#[derive(Debug, Clone, Default)]
pub struct PresetRegistry {
    presets: BTreeMap<String, AgentPreset>,
    selected_id: Option<String>,
}

impl PresetRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a new revision for `id` (creating the preset if absent) and
    /// marks the new revision as active while keeping earlier revisions intact.
    pub fn publish(
        &mut self,
        id: impl Into<String>,
        description: impl Into<String>,
        persona: PersonaSpec,
        tools: Vec<String>,
        skills: Vec<String>,
    ) -> Result<u64, PresetError> {
        let id = id.into();
        if id.trim().is_empty() {
            return Err(PresetError::EmptyId);
        }
        let entry = self
            .presets
            .entry(id.clone())
            .or_insert_with(|| AgentPreset {
                id: id.clone(),
                active_revision: 0,
                revisions: Vec::new(),
            });
        let next_rev = entry.active_revision.saturating_add(1);
        entry.revisions.push(PresetRevision {
            revision: next_rev,
            description: description.into(),
            persona,
            tools,
            skills,
        });
        entry.active_revision = next_rev;
        if self.selected_id.is_none() {
            self.selected_id = Some(id);
        }
        Ok(next_rev)
    }

    pub fn select(&mut self, id: &str) -> Result<&AgentPreset, PresetError> {
        if !self.presets.contains_key(id) {
            return Err(PresetError::NotFound(id.to_owned()));
        }
        self.selected_id = Some(id.to_owned());
        Ok(&self.presets[id])
    }

    pub fn rollback(&mut self, id: &str, revision: u64) -> Result<&PresetRevision, PresetError> {
        let preset = self
            .presets
            .get_mut(id)
            .ok_or_else(|| PresetError::NotFound(id.to_owned()))?;
        if preset.revision(revision).is_none() {
            return Err(PresetError::RevisionNotFound {
                id: id.to_owned(),
                revision,
            });
        }
        preset.active_revision = revision;
        Ok(preset.revision(revision).expect("verified present"))
    }

    pub fn selected(&self) -> Option<&AgentPreset> {
        self.selected_id
            .as_deref()
            .and_then(|id| self.presets.get(id))
    }

    pub fn list(&self) -> Vec<&AgentPreset> {
        self.presets.values().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preset_registry_retains_revisions_and_rolls_back() {
        let mut reg = PresetRegistry::new();
        let r1 = reg
            .publish(
                "sec-auditor",
                "Initial read-only auditor",
                PersonaSpec {
                    name: "Auditor".into(),
                    system_prompt: "Verify only.".into(),
                },
                vec!["read_file".into()],
                vec!["d2-c2sp-verify".into()],
            )
            .unwrap();
        let r2 = reg
            .publish(
                "sec-auditor",
                "Adds AI-Infra-Guard scanner",
                PersonaSpec {
                    name: "Auditor v2".into(),
                    system_prompt: "Verify and scan.".into(),
                },
                vec!["read_file".into(), "ai_guard_scan".into()],
                vec!["d2-c2sp-verify".into()],
            )
            .unwrap();
        assert_eq!(r1, 1);
        assert_eq!(r2, 2);
        assert_eq!(reg.selected().unwrap().active_revision, 2);

        let rolled = reg.rollback("sec-auditor", 1).unwrap();
        assert_eq!(rolled.tools, vec!["read_file".to_owned()]);
        assert_eq!(reg.selected().unwrap().active_revision, 1);
    }
}
