// SPDX-License-Identifier: Apache-2.0
//! Clean-room pure-Rust declarative skill catalog inspired by
//! `deepseek-ai/deepseek-harness` (`packages/skill`, MIT).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Declarative metadata for one registered agent skill.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillSpec {
    pub id: String,
    pub description: String,
    pub capabilities: Vec<String>,
    pub enabled: bool,
}

/// Errors produced by [`SkillCatalog`] mutations.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum SkillError {
    #[error("skill id must not be empty")]
    EmptyId,
    #[error("skill '{0}' not found")]
    NotFound(String),
}

/// Registry controlling which skills are active in a harness composition.
#[derive(Debug, Clone, Default)]
pub struct SkillCatalog {
    skills: BTreeMap<String, SkillSpec>,
}

impl SkillCatalog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, spec: SkillSpec) -> Result<(), SkillError> {
        if spec.id.trim().is_empty() {
            return Err(SkillError::EmptyId);
        }
        self.skills.insert(spec.id.clone(), spec);
        Ok(())
    }

    pub fn set_enabled(&mut self, id: &str, enabled: bool) -> Result<(), SkillError> {
        let entry = self
            .skills
            .get_mut(id)
            .ok_or_else(|| SkillError::NotFound(id.to_owned()))?;
        entry.enabled = enabled;
        Ok(())
    }

    pub fn enabled(&self) -> Vec<&SkillSpec> {
        self.skills.values().filter(|s| s.enabled).collect()
    }

    pub fn list(&self) -> Vec<&SkillSpec> {
        self.skills.values().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skill_catalog_filters_enabled_and_rejects_empty_id() {
        let mut cat = SkillCatalog::new();
        assert_eq!(
            cat.register(SkillSpec {
                id: " ".into(),
                description: "bad".into(),
                capabilities: vec![],
                enabled: true,
            }),
            Err(SkillError::EmptyId)
        );
        cat.register(SkillSpec {
            id: "d2-verify".into(),
            description: "Verify receipts".into(),
            capabilities: vec!["verify".into()],
            enabled: true,
        })
        .unwrap();
        cat.set_enabled("d2-verify", false).unwrap();
        assert!(cat.enabled().is_empty());
        assert_eq!(cat.list().len(), 1);
    }
}
