//! Chat completions endpoint; Kimi forwarding is implemented in P6.

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

/// Temporary stub that keeps the route present without implementing P6 behavior.
pub async fn handler() -> Response {
    (
        StatusCode::NOT_IMPLEMENTED,
        Json(json!({ "error": "not_implemented", "phase": "P6" })),
    )
        .into_response()
}
