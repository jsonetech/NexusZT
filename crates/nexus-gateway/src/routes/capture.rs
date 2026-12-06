//! Credential capture endpoint.
//!
//! The self-hosted v5 profile does not wire the browser credential-capture flow
//! (F5/F2 cover durable execution and secret resolution, not capture), so this
//! route stays a typed `501 Not Implemented` rather than a panic or an empty
//! success. The choice is deliberate: a typed refusal is honest about the
//! unimplemented capability while keeping the route present and discoverable.

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

/// Report that credential capture is not implemented in this profile.
pub async fn handler() -> Response {
    (
        StatusCode::NOT_IMPLEMENTED,
        Json(json!({
            "error": "not_implemented",
            "feature": "credential_capture",
            "profile": "self-hosted",
        })),
    )
        .into_response()
}
