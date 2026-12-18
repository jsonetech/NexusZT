// SPDX-License-Identifier: Apache-2.0
//! Lightweight stdio JSON-RPC 2.0 <-> HTTP `POST /v1/mcp` shim.
//!
//! Allows stdio-only ACP agents to invoke NEXUS-ZT's HTTP MCP tools
//! (`nexus_arbitrate_toon`, `nexus_list_acp_agents`, `nexus_gateway_overview`).

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// Errors produced by the MCP stdio shim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpShimError {
    /// Input line was not valid JSON-RPC 2.0.
    InvalidJson(String),
}

impl std::fmt::Display for McpShimError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidJson(msg) => write!(f, "invalid JSON-RPC line: {msg}"),
        }
    }
}

impl std::error::Error for McpShimError {}

/// Validates a single stdio JSON-RPC 2.0 line and prepares an HTTP body for `POST /v1/mcp`,
/// returning an immediate JSON-RPC error frame if the line is malformed.
///
/// # Errors
///
/// Returns [`McpShimError::InvalidJson`] if `line` is not valid JSON.
pub fn translate_mcp_line(line: &str) -> Result<Value, McpShimError> {
    let val: Value =
        serde_json::from_str(line).map_err(|e| McpShimError::InvalidJson(e.to_string()))?;
    if val.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
        return Ok(json!({
            "jsonrpc": "2.0",
            "id": val.get("id").cloned().unwrap_or(Value::Null),
            "error": { "code": -32600, "message": "Invalid Request: expected jsonrpc 2.0" }
        }));
    }
    Ok(val)
}
