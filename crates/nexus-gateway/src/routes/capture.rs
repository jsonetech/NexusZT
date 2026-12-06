//! Credential capture endpoint; the credential store is implemented in P5.

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

/// Temporary stub that keeps the route present without implementing P5 behavior.
pub async fn handler() -> Response {
    (
        StatusCode::NOT_IMPLEMENTED,
        Json(json!({ "error": "not_implemented", "phase": "P5" })),
    )
        .into_response()
}
