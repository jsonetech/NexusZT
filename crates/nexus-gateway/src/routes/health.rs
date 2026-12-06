//! Health endpoint.

use axum::{extract::State, Json};
use serde_json::{json, Value};

use crate::state::AppState;

/// Report gateway liveness.
///
/// This endpoint is a cheap liveness probe: it always answers `200` for an
/// authenticated caller. Readiness (subsystem checks) is reported by `/ready`.
pub async fn handler(State(_state): State<AppState>) -> Json<Value> {
    Json(json!({
        "status": "ok",
        "version": "5.0.0",
    }))
}
