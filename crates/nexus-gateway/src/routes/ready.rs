//! Readiness endpoint backed by a real [`AppState::is_ready`] probe.

use axum::{extract::State, http::StatusCode, Json};
use serde_json::{json, Value};

use crate::state::AppState;

/// Report gateway readiness.
///
/// Returns `200` when the gateway is ready and `503` when it is degraded (a
/// required subsystem such as the crypto provider or durable backend is
/// absent). This handler never panics when a subsystem is missing.
pub async fn handler(State(state): State<AppState>) -> (StatusCode, Json<Value>) {
    let readiness = state.is_ready();
    let status = if readiness.ready {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };

    (
        status,
        Json(json!({
            "ready": readiness.ready,
            "crypto": readiness.crypto.as_str(),
            "durable": readiness.durable.as_str(),
            "secrets": readiness.secrets.as_str(),
            "agent": readiness.agent.as_str(),
        })),
    )
}
