// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`packages/core/tools`, MIT).
//!
//! Enforces strict model-facing schema projection (`project_tool_schema` never
//! leaks host-only fields like `timeout_ms`, `host_mode`, or `concurrency_safe`),
//! scope resolution, and explicit host-compatibility checking (`HOST_UNSUPPORTED`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

/// How a tool relates to the target machine of an invocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolHostMode {
    /// Local host only; calls targeting a remote host fail as `HostUnsupported`.
    Local,
    /// Runs on whichever host the call targets.
    Bound,
    /// Takes explicit host arguments.
    Explicit,
    /// Host-independent (e.g., planning, questions, web).
    Independent,
}

/// Strictly allowlisted model-facing tool schema (zero host-only metadata).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolSchema {
    pub name: String,
    pub description: String,
    pub parameters: Value,
}

/// Complete registered tool definition including host-only scheduler metadata.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    pub parameters: Value,
    #[serde(default)]
    pub timeout_ms: Option<u64>,
    #[serde(default = "default_host_mode")]
    pub host_mode: ToolHostMode,
    #[serde(default)]
    pub concurrency_safe: bool,
}

fn default_host_mode() -> ToolHostMode {
    ToolHostMode::Local
}

impl ToolDefinition {
    /// Explicit allowlist projection keeping **only** `name`, `description`,
    /// and `parameters` for model requests.
    #[must_use]
    pub fn project_schema(&self) -> ToolSchema {
        ToolSchema {
            name: self.name.clone(),
            description: self.description.clone(),
            parameters: self.parameters.clone(),
        }
    }
}

/// Errors returned by [`ToolRegistry`] validation and dispatch checks.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ToolRegistryError {
    #[error("tool name must not be empty")]
    EmptyName,
    #[error("tool '{0}' is already registered")]
    DuplicateTool(String),
    #[error("unknown tool '{0}'")]
    UnknownTool(String),
    #[error("HOST_UNSUPPORTED: tool '{tool}' cannot run on remote host")]
    HostUnsupported { tool: String },
}

/// Authoritative tool definition registry with deterministic schema projection.
#[derive(Debug, Clone, Default)]
pub struct ToolRegistry {
    tools: BTreeMap<String, ToolDefinition>,
}

impl ToolRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, def: ToolDefinition) -> Result<(), ToolRegistryError> {
        if def.name.trim().is_empty() {
            return Err(ToolRegistryError::EmptyName);
        }
        if self.tools.contains_key(&def.name) {
            return Err(ToolRegistryError::DuplicateTool(def.name));
        }
        self.tools.insert(def.name.clone(), def);
        Ok(())
    }

    /// Validates whether `name` may execute against a local or remote host target.
    pub fn authorize_dispatch(
        &self,
        name: &str,
        targets_remote_host: bool,
    ) -> Result<&ToolDefinition, ToolRegistryError> {
        let def = self
            .tools
            .get(name)
            .ok_or_else(|| ToolRegistryError::UnknownTool(name.to_owned()))?;
        if targets_remote_host && def.host_mode == ToolHostMode::Local {
            return Err(ToolRegistryError::HostUnsupported {
                tool: name.to_owned(),
            });
        }
        Ok(def)
    }

    /// Returns all model-facing schemas in deterministic name order.
    #[must_use]
    pub fn project_schemas(&self) -> Vec<ToolSchema> {
        self.tools.values().map(ToolDefinition::project_schema).collect()
    }

    #[must_use]
    pub fn known_names(&self) -> Vec<String> {
        self.tools.keys().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn tool_registry_projects_only_allowlisted_fields_and_blocks_remote_local_tool() {
        let mut reg = ToolRegistry::new();
        reg.register(ToolDefinition {
            name: "read_file".into(),
            description: "Read a file".into(),
            parameters: json!({"type": "object"}),
            timeout_ms: Some(15_000),
            host_mode: ToolHostMode::Local,
            concurrency_safe: true,
        })
        .unwrap();
        reg.register(ToolDefinition {
            name: "plan".into(),
            description: "Update plan".into(),
            parameters: json!({"type": "object"}),
            timeout_ms: None,
            host_mode: ToolHostMode::Independent,
            concurrency_safe: false,
        })
        .unwrap();

        let schemas = reg.project_schemas();
        assert_eq!(schemas.len(), 2);
        let serialized = serde_json::to_string(&schemas[0]).unwrap();
        assert!(!serialized.contains("timeout_ms"));
        assert!(!serialized.contains("concurrency_safe"));
        assert!(!serialized.contains("host_mode"));

        assert_eq!(
            reg.authorize_dispatch("read_file", true),
            Err(ToolRegistryError::HostUnsupported {
                tool: "read_file".into()
            })
        );
        assert!(reg.authorize_dispatch("plan", true).is_ok());
    }
}
