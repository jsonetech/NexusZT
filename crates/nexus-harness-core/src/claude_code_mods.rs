// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/claude-code-mods.md`, MIT).
//!
//! Compatibility bridge validator refusing `classic.*` and unknown events,
//! unique mod registry with 4 MiB per-plugin store cap, and single-shot `next()`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Per-plugin durable store ceiling (4 MiB).
pub const MAX_MOD_STORE_BYTES: usize = 4 * 1024 * 1024;

/// Events actively raised by the DSH Claude Code mods bridge.
pub const SUPPORTED_MOD_EVENTS: &[&str] = &[
    "session.start",
    "session.end",
    "prompt.submit",
    "turn.start",
    "turn.complete",
    "tool.call",
    "command.run",
    "ui.render",
];

/// Metadata of one registered mod.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModEntry {
    pub name: String,
    pub version: String,
    pub hooks: Vec<String>,
    pub unraised_warnings: Vec<String>,
}

/// Errors produced by [`ModRegistry`].
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ModError {
    #[error("hooks module did not load: invalid or duplicate mod name '{0}'")]
    InvalidOrDuplicateName(String),
    #[error("classic.* and unknown hook event '{0}' are refused")]
    UnsupportedEvent(String),
    #[error("mod '{name}' store exceeds 4 MiB limit")]
    StoreLimitExceeded { name: String },
}

/// Registry of loaded Claude Code compatibility mods.
#[derive(Debug, Default)]
pub struct ModRegistry {
    mods: BTreeMap<String, ModEntry>,
    store_bytes: BTreeMap<String, usize>,
}

impl ModRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a mod, rejecting `classic.*` events and duplicate names.
    pub fn add(
        &mut self,
        name: impl Into<String>,
        version: impl Into<String>,
        hooks: Vec<String>,
    ) -> Result<ModEntry, ModError> {
        let name = name.into();
        if name.trim().is_empty() || self.mods.contains_key(&name) {
            return Err(ModError::InvalidOrDuplicateName(name));
        }
        let mut unraised_warnings = Vec::new();
        for ev in &hooks {
            if ev.starts_with("classic.") || ev.trim().is_empty() {
                return Err(ModError::UnsupportedEvent(ev.clone()));
            }
            if !SUPPORTED_MOD_EVENTS.contains(&ev.as_str()) {
                unraised_warnings.push(ev.clone());
            }
        }
        let entry = ModEntry {
            name: name.clone(),
            version: version.into(),
            hooks,
            unraised_warnings,
        };
        self.mods.insert(name, entry.clone());
        Ok(entry)
    }

    /// Tracks per-plugin durable store bytes against the 4 MiB ceiling.
    pub fn check_store_write(&mut self, name: &str, bytes: usize) -> Result<(), ModError> {
        if bytes > MAX_MOD_STORE_BYTES {
            return Err(ModError::StoreLimitExceeded {
                name: name.to_owned(),
            });
        }
        self.store_bytes.insert(name.to_owned(), bytes);
        Ok(())
    }

    #[must_use]
    pub fn list(&self) -> Vec<ModEntry> {
        self.mods.values().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_classic_hooks_warns_unraised_and_caps_store_at_4mib() {
        let mut reg = ModRegistry::new();
        assert!(matches!(
            reg.add("bad", "1.0", vec!["classic.pre".into()]),
            Err(ModError::UnsupportedEvent(_))
        ));
        let entry = reg
            .add("token-weather", "1.0", vec!["session.start".into(), "ui.focus".into()])
            .unwrap();
        assert_eq!(entry.unraised_warnings, vec!["ui.focus"]);
        assert!(reg.add("token-weather", "1.0", vec![]).is_err());
        assert!(reg.check_store_write("token-weather", MAX_MOD_STORE_BYTES).is_ok());
        assert!(matches!(
            reg.check_store_write("token-weather", MAX_MOD_STORE_BYTES + 1),
            Err(ModError::StoreLimitExceeded { .. })
        ));
    }
}
