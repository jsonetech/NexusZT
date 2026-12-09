//! Native Model Context Protocol (MCP) JSON-RPC 2.0 endpoint (`POST /v1/mcp`).
//!
//! Exposes gateway capabilities (`nexus_arbitrate_toon`, `nexus_list_captures`,
//! `nexus_gateway_overview`) as MCP tools for Hermes Agent, OpenCode, and
//! Claude Code.

use axum::{extract::State, Json};
use nexus_desk::intelligence::{analyze_options_macro, OptionsMacroInput};
use nexus_desk::AutonomyLevel;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::cme_sim::{self, CmeSimOrderRequest};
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
                    },
                    {
                        "name": "desk_fdia_options_analyze",
                        "description": "Run FDIA options-oriented macro, VRP, term structure, and skew analysis to rank top options strategies.",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "macro_input": { "type": "object", "description": "OptionsMacroInput payload" }
                            },
                            "required": ["macro_input"]
                        }
                    },
                    {
                        "name": "desk_cme_sim_summary",
                        "description": "Read Practice/Challenge funds, P/L, Margin, and Available balance from the live CME Group Simulator over CDP.",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "cdp_url": { "type": "string" }
                            }
                        }
                    },
                    {
                        "name": "desk_cme_sim_positions",
                        "description": "Read open positions from the live CME Group Simulator over CDP.",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "cdp_url": { "type": "string" }
                            }
                        }
                    },
                    {
                        "name": "desk_cme_sim_trade",
                        "description": "Submit or shadow-simulate (L0) a Futures/Options order on the live CME Group Simulator, governed by Kill-Switch R-13.",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "instrument_mode": { "type": "string" },
                                "side": { "type": "string" },
                                "quantity": { "type": "integer" },
                                "order_type": { "type": "string" },
                                "time_in_force": { "type": "string" },
                                "limit_price": { "type": "number" },
                                "put_call": { "type": "string" },
                                "strike_price": { "type": "number" },
                                "cdp_url": { "type": "string" }
                            },
                            "required": ["instrument_mode", "side", "quantity", "order_type"]
                        }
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
                "desk_fdia_options_analyze" => {
                    let raw = args
                        .get("macro_input")
                        .cloned()
                        .unwrap_or_else(|| args.clone());
                    match serde_json::from_value::<OptionsMacroInput>(raw) {
                        Ok(input) => {
                            let analysis = analyze_options_macro(&input);
                            ok_rpc(
                                id,
                                json!({
                                    "isError": false,
                                    "content": [{ "type": "text", "text": json!(analysis).to_string() }]
                                }),
                            )
                        }
                        Err(e) => err_rpc(id, -32602, &format!("invalid macro_input: {e}")),
                    }
                }
                "desk_cme_sim_summary" => {
                    let cdp = args.get("cdp_url").and_then(Value::as_str);
                    match cme_sim::get_account_summary(cdp).await {
                        Ok(val) => ok_rpc(
                            id,
                            json!({
                                "isError": false,
                                "content": [{ "type": "text", "text": val.to_string() }]
                            }),
                        ),
                        Err(e) => ok_rpc(
                            id,
                            json!({
                                "isError": true,
                                "content": [{ "type": "text", "text": e.to_string() }]
                            }),
                        ),
                    }
                }
                "desk_cme_sim_positions" => {
                    let cdp = args.get("cdp_url").and_then(Value::as_str);
                    match cme_sim::list_positions(cdp).await {
                        Ok(val) => ok_rpc(
                            id,
                            json!({
                                "isError": false,
                                "content": [{ "type": "text", "text": val.to_string() }]
                            }),
                        ),
                        Err(e) => ok_rpc(
                            id,
                            json!({
                                "isError": true,
                                "content": [{ "type": "text", "text": e.to_string() }]
                            }),
                        ),
                    }
                }
                "desk_cme_sim_trade" => {
                    if state.desk.is_kill_switch_active() {
                        return ok_rpc(
                            id,
                            json!({
                                "isError": true,
                                "content": [{ "type": "text", "text": "R-13: human kill-switch is active" }]
                            }),
                        );
                    }
                    match serde_json::from_value::<CmeSimOrderRequest>(args.clone()) {
                        Ok(order_req) => {
                            let dry_run = state.desk.autonomy_level() == AutonomyLevel::L0;
                            match cme_sim::submit_order(&order_req, dry_run).await {
                                Ok(val) => ok_rpc(
                                    id,
                                    json!({
                                        "isError": false,
                                        "content": [{ "type": "text", "text": val.to_string() }]
                                    }),
                                ),
                                Err(e) => ok_rpc(
                                    id,
                                    json!({
                                        "isError": true,
                                        "content": [{ "type": "text", "text": e.to_string() }]
                                    }),
                                ),
                            }
                        }
                        Err(e) => err_rpc(id, -32602, &format!("invalid order arguments: {e}")),
                    }
                }
                other => err_rpc(id, -32602, &format!("unknown tool: {other}")),
            }
        }
        other => err_rpc(id, -32601, &format!("method not found: {other}")),
    }
}
