//! Operational `/admin/errors` and `/admin/arbiter` endpoints.

use axum::extract::State;
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::state::AppState;

/// Request body for `POST /admin/arbiter/preview`.
#[derive(Debug, Deserialize)]
pub struct PreviewRequest {
    /// Optional block id for cache keying.
    pub block_id: Option<u64>,
    /// Raw JSON, YAML, or TOON input to arbitrate.
    pub input: String,
}

/// `GET /admin/errors` — bounded recent errors ring and error rate (`C6`).
pub async fn errors_handler(State(state): State<AppState>) -> Json<Value> {
    let entries: Vec<Value> = state
        .arbiter
        .recent_errors()
        .into_iter()
        .map(|entry| {
            json!({
                "error": entry.error.to_string(),
                "byte_offset": entry.error.byte_offset(),
                "recovery": entry.error.recovery().as_str(),
            })
        })
        .collect();
    Json(json!({
        "count": entries.len(),
        "rate_per_second": state.arbiter.error_rate_per_second(),
        "recent_errors": entries,
    }))
}

/// `GET /admin/arbiter` — `FormatArbiter` cache, self-test, and network/auth state.
pub async fn arbiter_handler(State(state): State<AppState>) -> Json<Value> {
    let hit_ratio = state.cache_metrics.as_ref().map_or(0.0, |m| m.hit_ratio());
    Json(json!({
        "toon_disabled": state.arbiter.is_toon_disabled(),
        "cache_size": state.arbiter.cache_size(),
        "cache_hit_ratio": hit_ratio,
        "network_healthy": state.network.is_healthy(),
        "auth_store_ready": state.auth.is_some(),
    }))
}

/// `POST /admin/arbiter/preview` — dry-run `FormatArbiter` conversion without
/// invoking an upstream LLM.
pub async fn preview_handler(
    State(state): State<AppState>,
    Json(req): Json<PreviewRequest>,
) -> Json<Value> {
    let block_id = req.block_id.unwrap_or(1);
    let out = state.arbiter.arbitrate_or_original(block_id, &req.input);
    if let Some(cm) = &state.cache_metrics {
        if out.converted {
            cm.hits.inc();
            cm.estimated_tokens_saved.inc_by(out.estimate.saved as u64);
        } else {
            cm.misses.inc();
        }
    }
    let blockers: Vec<&str> = out.decision.blockers.iter().map(|b| b.as_str()).collect();
    Json(json!({
        "format": out.format.as_str(),
        "converted": out.converted,
        "text": out.text,
        "tokens_before": out.estimate.before,
        "tokens_after": out.estimate.after,
        "tokens_saved": out.estimate.saved,
        "score": out.decision.score,
        "factors": {
            "size": out.decision.factors.size,
            "uniformity": out.decision.factors.uniformity,
            "provider": out.decision.factors.provider,
            "reliability": out.decision.factors.reliability,
            "savings": out.decision.factors.savings,
            "roundtrip": out.decision.factors.roundtrip,
        },
        "blockers": blockers,
    }))
}

/// Optional body for `POST /admin/arbiter/toggle`.
#[derive(Debug, Deserialize, Default)]
pub struct ToggleArbiterRequest {
    /// Explicit disabled state; when omitted, flips the current value.
    pub disabled: Option<bool>,
}

/// Effective policy hash for the enforcement mode produced by
/// [`toggle_arbiter_handler`].
///
/// The hash covers the canonical JSON of the resulting mode only, so the
/// pass-through and enforcing states always hash to distinct values. This is
/// the same derivation shape as `nexus_acp_wire::PolicyGate`: a mode change is
/// never silent, the caller can compare the hash before and after.
fn effective_policy_hash(toon_disabled: bool) -> String {
    let policy = serde_json::json!({
        "formatArbiter": if toon_disabled { "pass_through" } else { "enforcing" },
    });
    nexus_acp::sha256_hex(&nexus_acp::canonical(&policy))
}

/// `POST /admin/arbiter/toggle` — toggle or set the `toon_disabled` kill-switch.
///
/// The response reports the resulting mode (`enforcing` / `pass_through`) and
/// the effective `policyHash` for that mode so an operator can verify the
/// transition that was just applied.
pub async fn toggle_arbiter_handler(
    State(state): State<AppState>,
    req: Option<Json<ToggleArbiterRequest>>,
) -> Json<Value> {
    let next = match req.and_then(|j| j.0.disabled) {
        Some(v) => v,
        None => !state.arbiter.is_toon_disabled(),
    };
    state.arbiter.set_toon_disabled(next);
    let toon_disabled = state.arbiter.is_toon_disabled();
    Json(json!({
        "toon_disabled": toon_disabled,
        "mode": if toon_disabled { "pass_through" } else { "enforcing" },
        "policyHash": effective_policy_hash(toon_disabled),
    }))
}

/// `GET /admin/overview` — aggregated sanitized status across all gateway subsystems.
pub async fn overview_handler(State(state): State<AppState>) -> Json<Value> {
    let readiness = state.is_ready();
    let hit_ratio = state.cache_metrics.as_ref().map_or(0.0, |m| m.hit_ratio());
    let recent: Vec<Value> = state
        .arbiter
        .recent_errors()
        .into_iter()
        .map(|entry| {
            json!({
                "error": entry.error.to_string(),
                "byte_offset": entry.error.byte_offset(),
                "recovery": entry.error.recovery().as_str(),
            })
        })
        .collect();
    let durable_kind = if state.config.durable.is_some() {
        "SelfHosted"
    } else {
        "None"
    };
    let fips_enabled = state.config.crypto.as_ref().is_some_and(|c| c.fips_enabled);
    let pqc_enabled = state.config.crypto.as_ref().is_some_and(|c| c.pqc_enabled);
    let agent_max_iterations = state.config.agent.as_ref().map(|a| a.max_iterations);
    let context_manager = state
        .config
        .agent
        .as_ref()
        .map(|a| format!("{:?}", a.context_manager));
    Json(json!({
        "version": env!("CARGO_PKG_VERSION"),
        "ready": {
            "ready": readiness.ready,
            "crypto": readiness.crypto.as_str(),
            "durable": readiness.durable.as_str(),
            "secrets": readiness.secrets.as_str(),
            "agent": readiness.agent.as_str(),
        },
        "config": {
            "host": state.config.gateway.host,
            "port": state.config.gateway.port,
            "max_concurrent_requests": state.config.gateway.max_concurrent_requests,
            "request_timeout_secs": state.config.gateway.request_timeout_secs,
            "fips_enabled": fips_enabled,
            "pqc_enabled": pqc_enabled,
            "agent_max_iterations": agent_max_iterations,
            "context_manager": context_manager,
            "durable_backend": durable_kind,
        },
        "arbiter": {
            "toon_disabled": state.arbiter.is_toon_disabled(),
            "cache_size": state.arbiter.cache_size(),
            "cache_hit_ratio": hit_ratio,
        },
        "network_healthy": state.network.is_healthy(),
        "auth_store_ready": state.auth.is_some(),
        "acp_hub_enabled_count": nexus_acp::hub::load_hub_state_default().agents.iter().filter(|a| a.enabled).count(),
        "response_cache_entries": state.response_cache.as_ref().map_or(0, |c| c.len()),
        "errors": {
            "count": recent.len(),
            "rate_per_second": state.arbiter.error_rate_per_second(),
            "recent_errors": recent,
        }
    }))
}

/// `GET /admin/network` — outbound WireGuard & Shadowsocks transport status.
pub async fn network_handler(State(state): State<AppState>) -> Json<Value> {
    Json(json!({
        "healthy": state.network.is_healthy(),
        "wireguard_configured": state.network.wireguard().is_some(),
        "shadowsocks_configured": state.network.shadowsocks().is_some(),
        "outbound_proxy_addr": state.network.outbound_proxy_addr(),
    }))
}

/// `GET /admin/browsers` — Browser pool disabled (ACP Hub mode).
pub async fn browsers_handler() -> Json<Value> {
    Json(json!({
        "chromium_pool_ready": false,
        "acp_hub_enabled": true,
    }))
}

/// Resolves the default ACP receipt JSONL log path.
fn default_acp_receipt_log_path() -> std::path::PathBuf {
    if let Ok(path) = std::env::var("NEXUS_ACP_RECEIPT_LOG") {
        if !path.trim().is_empty() {
            return std::path::PathBuf::from(path);
        }
    }
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    home.join(".nexus-zt").join("acp-receipts.jsonl")
}

/// `GET /admin/acp/receipts` — inspect recent Ed25519-signed ACP receipts and their verification status.
pub async fn acp_receipts_handler() -> Json<Value> {
    let path = default_acp_receipt_log_path();
    let store = nexus_acp::ReceiptStore::new(&path);
    match store.read_recent(50) {
        Ok(items) => {
            let entries: Vec<Value> = items
                .into_iter()
                .map(|signed| {
                    let verification = nexus_acp::verify_receipt_strict(&signed, None);
                    json!({
                        "valid": verification.is_ok(),
                        "error": verification.err().map(|e| e.to_string()),
                        "kid": signed.kid,
                        "alg": signed.alg,
                        "payloadSha256": signed.payload_sha256,
                        "publicKeyHex": signed.public_key_hex,
                        "signatureHex": signed.signature_hex,
                        "receipt": signed.receipt,
                    })
                })
                .collect();
            Json(json!({
                "available": true,
                "path": path.to_string_lossy(),
                "count": entries.len(),
                "receipts": entries,
            }))
        }
        Err(err) => Json(json!({
            "available": false,
            "path": path.to_string_lossy(),
            "error": err.to_string(),
            "receipts": [],
        })),
    }
}

/// `GET /admin/acp/violations` — surface `O3.binding_violation` governance events with `decisionRef`.
pub async fn acp_violations_handler() -> Json<Value> {
    let path = default_acp_receipt_log_path();
    let store = nexus_acp::ReceiptStore::new(&path);
    match store.read_recent(200) {
        Ok(items) => {
            let violations: Vec<Value> = items
                .into_iter()
                .filter(|signed| signed.receipt["ruleId"].as_str() == Some("O3.binding_violation"))
                .map(|signed| {
                    let verification = nexus_acp::verify_receipt_strict(&signed, None);
                    json!({
                        "severity": "governance",
                        "ruleId": "O3.binding_violation",
                        "valid": verification.is_ok(),
                        "sessionId": signed.receipt["sessionId"],
                        "seq": signed.receipt["seq"],
                        "requestHash": signed.receipt["requestHash"],
                        "decisionRef": signed.receipt["decisionRef"],
                        "payloadSha256": signed.payload_sha256,
                        "kid": signed.kid,
                    })
                })
                .collect();
            Json(json!({
                "available": true,
                "count": violations.len(),
                "violations": violations,
            }))
        }
        Err(err) => Json(json!({
            "available": false,
            "error": err.to_string(),
            "count": 0,
            "violations": [],
        })),
    }
}

/// `POST /admin/acp/receipts/verify` — verify an Ed25519-signed ACP receipt payload.
pub async fn verify_acp_receipt_handler(
    Json(signed): Json<nexus_acp::SignedReceipt>,
) -> Json<Value> {
    match nexus_acp::verify_receipt_strict(&signed, None) {
        Ok(()) => Json(json!({
            "valid": true,
            "kid": signed.kid,
            "alg": signed.alg,
            "payloadSha256": signed.payload_sha256,
            "publicKeyHex": signed.public_key_hex,
        })),
        Err(err) => Json(json!({
            "valid": false,
            "error": err.to_string(),
        })),
    }
}

/// Query parameters for `GET /admin/acp/correlation`.
#[derive(Debug, Deserialize)]
pub struct CorrelationQuery {
    /// Trace identifier to join across `spans`, `receipts`, and `proc`.
    pub trace_id: String,
}

/// `GET /admin/acp/correlation` — query redacted SQLite correlation rows for `trace_id`.
pub async fn acp_correlation_handler(
    axum::extract::Query(q): axum::extract::Query<CorrelationQuery>,
) -> Json<Value> {
    let db_path = nexus_acp::hub::default_state_dir().join("acp-correlation.db");
    if !db_path.exists() {
        return Json(json!({
            "available": false,
            "traceId": q.trace_id,
            "rows": [],
        }));
    }
    match nexus_acp_nexus::CorrelationStore::open(&db_path) {
        Ok(store) => match store.query_trace(&q.trace_id) {
            Ok(rows) => Json(json!({
                "available": true,
                "traceId": q.trace_id,
                "rows": rows,
            })),
            Err(err) => Json(json!({
                "available": false,
                "error": err.to_string(),
                "rows": [],
            })),
        },
        Err(err) => Json(json!({
            "available": false,
            "error": err.to_string(),
            "rows": [],
        })),
    }
}
