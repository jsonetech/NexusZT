//! Health endpoint.

use axum::{extract::State, Json};
use serde_json::{json, Value};

use crate::state::AppState;

/// Report gateway readiness.
///
/// Browser-pool fields are stable placeholders until P3 provides the real pool.
pub async fn handler(State(_state): State<AppState>) -> Json<Value> {
    Json(json!({
        "status": "ok",
        "version": "1.0.0",
        "chromium": "pending",
        "contexts": 0,
    }))
}
