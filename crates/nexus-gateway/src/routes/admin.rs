//! Operational `/admin/errors` and `/admin/arbiter` endpoints.

use axum::extract::State;
use axum::Json;
use serde_json::{json, Value};

use crate::state::AppState;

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
