//! Native Model Context Protocol (MCP) JSON-RPC 2.0 endpoint (`POST /v1/mcp`).
//!
//! Exposes gateway capabilities (`nexus_arbitrate_toon`, `nexus_list_captures`,
//! `nexus_gateway_overview`) as MCP tools for Hermes Agent, OpenCode, and
//! Claude Code.

use axum::{extract::State, Json};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::state::AppState;

/// JSON-RPC 2.0 request envelope accepted by `POST /v1/mcp`.
#[derive(Debug, Deserialize)]
pub struct McpRequest {
    /// JSON-RPC version (`"2.0"`).
    #[serde(default)]
    pub jsonrpc: Option<String>,
    /// Request correlation identifier.
    #[serde(default)]
    pub id: Option<Value>,
    /// MCP method name (`initialize`, `tools/list`, `tools/call`).
    pub method: String,
    /// Optional method parameters.
    #[serde(default)]
    pub params: Value,
}

fn ok_rpc(id: Value, result: Value) -> Json<Value> {
    Json(json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": result,
    }))
}

fn err_rpc(id: Value, code: i64, message: &str) -> Json<Value> {
    Json(json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": { "code": code, "message": message },
    }))
}

/// `POST /v1/mcp` — JSON-RPC 2.0 MCP tool server.
pub async fn handler(State(state): State<AppState>, Json(req): Json<McpRequest>) -> Json<Value> {
    let id = req.id.unwrap_or(Value::Null);
    match req.method.as_str() {
        "initialize" => ok_rpc(
            id,
            json!({
                "protocolVersion": "2025-03-26",
                "capabilities": { "tools": { "listChanged": false } },
                "serverInfo": {
                    "name": "nexus-zt-gateway",
                    "version": env!("CARGO_PKG_VERSION"),
                }
            }),
        ),
        "notifications/initialized" => ok_rpc(id, json!({})),
        "tools/list" => ok_rpc(
            id,
            json!({
                "tools": [
                    {
                        "name": "nexus_arbitrate_toon",
                        "description": "Compress structured JSON or YAML into TOON using FormatArbiter and report token savings.",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "input": { "type": "string", "description": "Raw JSON or YAML payload" }
                            },
                            "required": ["input"]
                        }
                    },
                    {
                        "name": "nexus_list_captures",
                        "description": "List captured web-LLM session metadata (provider, account_id, user_id) available for zero-API-key routing.",
                        "inputSchema": { "type": "object", "properties": {} }
                    },
                    {
                        "name": "nexus_gateway_overview",
                        "description": "Return gateway subsystem readiness, arbiter cache stats, and response cache entry count.",
                        "inputSchema": { "type": "object", "properties": {} }
                    }
                ]
            }),
        ),
        "tools/call" => {
            let name = req
                .params
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let args = req.params.get("arguments").cloned().unwrap_or(json!({}));
            match name {
                "nexus_arbitrate_toon" => {
                    let Some(input) = args.get("input").and_then(Value::as_str) else {
                        return ok_rpc(
                            id,
                            json!({
                                "isError": true,
                                "content": [{ "type": "text", "text": "missing required argument: input" }]
                            }),
                        );
                    };
                    let out = state.arbiter.arbitrate_or_original(1, input);
                    let payload = json!({
                        "format": out.format.as_str(),
                        "converted": out.converted,
                        "text": out.text,
                        "tokens_before": out.estimate.before,
                        "tokens_after": out.estimate.after,
                        "tokens_saved": out.estimate.saved,
                        "score": out.decision.score,
                    });
                    ok_rpc(
                        id,
                        json!({
                            "isError": false,
                            "content": [{ "type": "text", "text": payload.to_string() }]
                        }),
                    )
                }
                "nexus_list_captures" => {
                    let captures = match &state.capture {
                        Some(store) => store.list_metadata().await.unwrap_or_default(),
                        None => Vec::new(),
                    };
                    let payload = json!({
                        "available": state.capture.is_some(),
                        "captures": captures,
                    });
                    ok_rpc(
                        id,
                        json!({
                            "isError": false,
                            "content": [{ "type": "text", "text": payload.to_string() }]
                        }),
                    )
                }
                "nexus_gateway_overview" => {
                    let r = state.is_ready();
                    let payload = json!({
                        "ready": r.ready,
                        "crypto": r.crypto.as_str(),
                        "durable": r.durable.as_str(),
                        "agent": r.agent.as_str(),
                        "network_healthy": state.network.is_healthy(),
                        "capture_store_ready": state.capture.is_some(),
                        "response_cache_entries": state.response_cache.as_ref().map_or(0, |c| c.len()),
                    });
                    ok_rpc(
                        id,
                        json!({
                            "isError": false,
                            "content": [{ "type": "text", "text": payload.to_string() }]
                        }),
                    )
                }
                other => err_rpc(id, -32602, &format!("unknown tool: {other}")),
            }
        }
        other => err_rpc(id, -32601, &format!("method not found: {other}")),
    }
}
