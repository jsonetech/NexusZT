//! Credential capture endpoint.
//!
//! Accepts a captured browser session (provider, account, user, cookies and
//! user-agent) and persists it through the encrypted [`CaptureStore`]
//! (F9 / gap-analysis item #3). The store is the broker-less fallback: captured
//! cookies are sealed at rest with a master key from the OS keyring or a key
//! file, so capture works without a Basil broker.
//!
//! The route stays behind bearer-token auth (applied by the router). When no
//! store is wired (no key source available) the endpoint returns a typed
//! `503 capture_unavailable`; a persistence failure returns a typed
//! `500 capture_error`. It never panics.

use axum::{extract::State, response::IntoResponse, Json};
use base64::Engine;
use serde::Deserialize;
use serde_json::json;

use crate::error::GatewayError;
use crate::state::AppState;
use nexus_secrets::CaptureRecord;

/// Request body accepted by `/admin/capture`.
#[derive(Debug, Deserialize)]
pub struct CaptureRequest {
    /// Provider the session belongs to (e.g. a model provider id).
    pub provider: String,
    /// Account identifier within the provider.
    pub account_id: String,
    /// End user the session was captured for.
    pub user_id: String,
    /// Base64-encoded cookie-jar bytes captured from the browser.
    pub cookies: String,
    /// Optional user-agent string captured alongside the cookies.
    pub user_agent: Option<String>,
}

/// Decode the base64 cookie payload into raw bytes.
fn decode_cookies(encoded: &str) -> Vec<u8> {
    // The cookie jar is opaque bytes; if it is not valid base64 we still store
    // the raw bytes so a capture is never silently dropped. A typed error is
    // reserved for store failures, not for payload encoding.
    base64::engine::general_purpose::STANDARD
        .decode(encoded.as_bytes())
        .unwrap_or_else(|_| encoded.as_bytes().to_vec())
}

/// Persist a captured session and report the stored record's key.
pub async fn handler(
    State(state): State<AppState>,
    Json(req): Json<CaptureRequest>,
) -> Result<impl IntoResponse, GatewayError> {
    let store = state
        .capture
        .clone()
        .ok_or(GatewayError::CaptureUnavailable)?;

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64());

    let record = CaptureRecord {
        provider: req.provider.clone(),
        account_id: req.account_id.clone(),
        user_id: req.user_id.clone(),
        cookies: decode_cookies(&req.cookies),
        user_agent: req.user_agent,
        captured_at: now,
    };

    store.put(record).await.map_err(GatewayError::Capture)?;

    Ok(Json(json!({
        "status": "captured",
        "provider": req.provider,
        "account_id": req.account_id,
        "user_id": req.user_id,
    })))
}
