// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`packages/mcp/mcp-manager` & `mcp-client`, MIT).
//!
//! Covers server validation, unique per-scope namespacing (`mcp__<server>__<tool>`),
//! generation-retaining tool refresh on failures, stage-classified error codes,
//! and lifecycle state snapshots.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Transport configuration for a managed MCP server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum McpTransport {
    Stdio {
        command: String,
        #[serde(default)]
        args: Vec<String>,
    },
    StreamableHttp {
        url: String,
    },
}

/// Stage-classified MCP failure codes matching upstream `McpToolError`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum McpErrorCode {
    McpToolError,
    McpConnectionClosed,
    McpTimeout,
}

/// Live connection status of one managed MCP server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum McpServerState {
    Disabled,
    Connecting { attempt: u32 },
    Ready { tool_generation: u64 },
    Failed { code: McpErrorCode, message: String },
}

/// Metadata describing one tool advertised by an MCP server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpToolEntry {
    pub raw_name: String,
    pub qualified_name: String,
    pub description: String,
}

/// Full management snapshot returned by [`McpServerManager::list`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpManagedServerView {
    pub name: String,
    pub transport: McpTransport,
    pub enabled: bool,
    pub max_instruction_bytes: usize,
    pub state: McpServerState,
    pub tool_generation: u64,
    pub tools: Vec<McpToolEntry>,
}

/// Errors produced by [`McpServerManager`] validation and mutations.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum McpManagerError {
    #[error("server name must be non-empty ASCII alphanumeric, '-' or '_'")]
    InvalidServerName,
    #[error("server '{0}' is already registered in this scope")]
    DuplicateServer(String),
    #[error("server '{0}' is not registered")]
    UnknownServer(String),
    #[error("invalid transport configuration: {0}")]
    InvalidTransport(String),
    #[error("server instruction exceeds max_instruction_bytes ({len} > {max})")]
    InstructionTooLarge { len: usize, max: usize },
}

fn valid_ident(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Produces the collision-free public tool name `mcp__<server>__<tool>`.
pub fn qualify_tool_name(server: &str, raw_tool: &str) -> Result<String, McpManagerError> {
    if !valid_ident(server) || raw_tool.trim().is_empty() {
        return Err(McpManagerError::InvalidServerName);
    }
    Ok(format!("mcp__{server}__{}", raw_tool.trim()))
}

fn validate_transport(transport: &McpTransport) -> Result<(), McpManagerError> {
    match transport {
        McpTransport::Stdio { command, args } => {
            if command.trim().is_empty() || command.contains('\0') {
                return Err(McpManagerError::InvalidTransport(
                    "stdio command must be non-empty without null bytes".into(),
                ));
            }
            if args.iter().any(|a| a.contains('\0')) {
                return Err(McpManagerError::InvalidTransport(
                    "stdio args must not contain null bytes".into(),
                ));
            }
        }
        McpTransport::StreamableHttp { url } => {
            if !(url.starts_with("http://") || url.starts_with("https://")) {
                return Err(McpManagerError::InvalidTransport(
                    "streamable_http url must start with http:// or https://".into(),
                ));
            }
        }
    }
    Ok(())
}

/// Scope-owned MCP server manager preserving tool generations across failed refreshes.
#[derive(Debug, Clone, Default)]
pub struct McpServerManager {
    servers: BTreeMap<String, McpManagedServerView>,
}

impl McpServerManager {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(
        &mut self,
        name: impl Into<String>,
        transport: McpTransport,
        enabled: bool,
        max_instruction_bytes: usize,
    ) -> Result<&McpManagedServerView, McpManagerError> {
        let name = name.into();
        if !valid_ident(&name) {
            return Err(McpManagerError::InvalidServerName);
        }
        if self.servers.contains_key(&name) {
            return Err(McpManagerError::DuplicateServer(name));
        }
        validate_transport(&transport)?;
        let state = if enabled {
            McpServerState::Connecting { attempt: 0 }
        } else {
            McpServerState::Disabled
        };
        self.servers.insert(
            name.clone(),
            McpManagedServerView {
                name: name.clone(),
                transport,
                enabled,
                max_instruction_bytes,
                state,
                tool_generation: 0,
                tools: Vec::new(),
            },
        );
        Ok(&self.servers[&name])
    }

    /// Commits a newly discovered tool generation atomically.
    pub fn commit_tools(
        &mut self,
        name: &str,
        raw_tools: Vec<(String, String)>,
    ) -> Result<u64, McpManagerError> {
        let entry = self
            .servers
            .get_mut(name)
            .ok_or_else(|| McpManagerError::UnknownServer(name.to_owned()))?;
        let mut qualified = Vec::with_capacity(raw_tools.len());
        for (raw, desc) in raw_tools {
            qualified.push(McpToolEntry {
                qualified_name: qualify_tool_name(name, &raw)?,
                raw_name: raw,
                description: desc,
            });
        }
        entry.tool_generation = entry.tool_generation.saturating_add(1);
        entry.tools = qualified;
        entry.state = McpServerState::Ready {
            tool_generation: entry.tool_generation,
        };
        Ok(entry.tool_generation)
    }

    /// Records a failed refresh **without discarding** the previous tool generation.
    pub fn record_failure(
        &mut self,
        name: &str,
        code: McpErrorCode,
        message: impl Into<String>,
    ) -> Result<(), McpManagerError> {
        let entry = self
            .servers
            .get_mut(name)
            .ok_or_else(|| McpManagerError::UnknownServer(name.to_owned()))?;
        entry.state = McpServerState::Failed {
            code,
            message: message.into(),
        };
        Ok(())
    }

    /// Validates server instructions against its configured byte budget.
    pub fn validate_instructions(&self, name: &str, text: &str) -> Result<(), McpManagerError> {
        let entry = self
            .servers
            .get(name)
            .ok_or_else(|| McpManagerError::UnknownServer(name.to_owned()))?;
        if text.len() > entry.max_instruction_bytes {
            return Err(McpManagerError::InstructionTooLarge {
                len: text.len(),
                max: entry.max_instruction_bytes,
            });
        }
        Ok(())
    }

    /// Returns server names still in their initial connection attempt (`attempt == 0`).
    #[must_use]
    pub fn still_connecting_initial(&self) -> Vec<String> {
        self.servers
            .values()
            .filter(|s| matches!(s.state, McpServerState::Connecting { attempt: 0 }))
            .map(|s| s.name.clone())
            .collect()
    }

    pub fn remove(&mut self, name: &str) -> Option<McpManagedServerView> {
        self.servers.remove(name)
    }

    #[must_use]
    pub fn list(&self) -> Vec<&McpManagedServerView> {
        self.servers.values().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mcp_manager_qualifies_tools_and_retains_previous_generation_on_failure() {
        let mut mgr = McpServerManager::new();
        mgr.register(
            "nexus-acp",
            McpTransport::StreamableHttp {
                url: "https://127.0.0.1:3002/mcp".into(),
            },
            true,
            1024,
        )
        .unwrap();
        assert_eq!(mgr.still_connecting_initial(), vec!["nexus-acp"]);

        assert_eq!(
            mgr.register(
                "bad",
                McpTransport::StreamableHttp {
                    url: "ftp://invalid".into()
                },
                true,
                128
            ),
            Err(McpManagerError::InvalidTransport(
                "streamable_http url must start with http:// or https://".into()
            ))
        );

        let gen = mgr
            .commit_tools("nexus-acp", vec![("verify".into(), "Verify receipt".into())])
            .unwrap();
        assert_eq!(gen, 1);
        assert!(mgr.still_connecting_initial().is_empty());

        mgr.record_failure("nexus-acp", McpErrorCode::McpTimeout, "timed out")
            .unwrap();
        let view = mgr.list()[0];
        assert_eq!(view.tool_generation, 1);
        assert_eq!(view.tools[0].qualified_name, "mcp__nexus-acp__verify");
        assert!(matches!(
            view.state,
            McpServerState::Failed {
                code: McpErrorCode::McpTimeout,
                ..
            }
        ));
    }
}
