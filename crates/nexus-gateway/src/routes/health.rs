//! Health endpoint.

use axum::{extract::State, Json};
use serde_json::{json, Value};

use crate::state::AppState;

/// Report gateway liveness.
///
/// This endpoint is a cheap liveness probe: it always answers `200`, and needs
/// no token (it is outside the authentication layer, see `build_router`).
/// `version` is the version of the running build, the same one `/admin/overview`
/// and the MCP `initialize` reply give. Readiness (subsystem checks) is reported
/// by `/ready`.
pub async fn handler(State(_state): State<AppState>) -> Json<Value> {
    Json(json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION"),
    }))
}
