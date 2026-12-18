//! Thin Axum handlers for the AI routes.
//!
//! Every handler is a translation layer only: it rate-limits, parses the body,
//! runs the pure input policy of `atelier-core`, calls one
//! [`AiGateway`](atelier_core::ports::AiGateway) method off the async workers,
//! and maps the domain error to an HTTP status. Prompt assembly and provider
//! access live in `atelier-adapters`; URL validation lives in `atelier-core`.
//!
//! | Method | Route | Owner | Success | Errors |
//! |--------|-------|-------|---------|--------|
//! | `POST` | `/api/agent/compose` | extension | `200` agent result | `400`, `429`, `502`, `503` |
//! | `POST` | `/api/brand/extract` | extension | `200` brand result | `400`, `422`, `429`, `502`, `503` |
//!
//! The caller's [`GrowthOwnerId`] comes from the request extension inserted by
//! the gateway's authentication layer (the same owner the growth routes use)
//! and is the rate-limit key. Bodies are capped by the router at
//! [`AI_BODY_LIMIT`]. Error bodies are `{"error": "..."}` with fixed messages:
//! request details, upstream text, and credentials are never serialized.

use axum::extract::State;
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Extension;
use axum::Json;
use serde::de::DeserializeOwned;
use serde::Serialize;

use atelier_core::net_policy::{validate_brand_source, validate_compose_brief};
use atelier_core::ports::{AiError, BrandExtractRequest, ComposeRequest, GrowthOwnerId};

use crate::state::AtelierState;

/// Request body cap of both AI routes (tighter than the gateway-wide limit).
pub const AI_BODY_LIMIT: usize = 256 * 1024;

/// `POST /api/agent/compose`.
pub(crate) async fn compose(
    Extension(owner): Extension<GrowthOwnerId>,
    State(state): State<AtelierState>,
    body: String,
) -> Response {
    let Some(ai) = state.ai().cloned() else {
        return error_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "AI provider is not configured",
        );
    };
    if let Err(retry_after) = state.rate_limiter().check(owner.as_str()) {
        return rate_limited(retry_after);
    }
    let request: ComposeRequest = match parse_body(&body) {
        Ok(request) => request,
        Err(response) => return response,
    };
    if let Err(error) = validate_compose_brief(&request.brief) {
        return ai_error(error);
    }
    match run_blocking(move || ai.compose(request)).await {
        Ok(result) => Json(result).into_response(),
        Err(error) => ai_error(error),
    }
}

/// `POST /api/brand/extract`.
pub(crate) async fn extract_brand(
    Extension(owner): Extension<GrowthOwnerId>,
    State(state): State<AtelierState>,
    body: String,
) -> Response {
    let Some(ai) = state.ai().cloned() else {
        return error_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "AI provider is not configured",
        );
    };
    if let Err(retry_after) = state.rate_limiter().check(owner.as_str()) {
        return rate_limited(retry_after);
    }
    let request: BrandExtractRequest = match parse_body(&body) {
        Ok(request) => request,
        Err(response) => return response,
    };
    // Validate before spending a provider call. The adapter validates again.
    if let Err(error) = validate_brand_source(&request.input) {
        return ai_error(error);
    }
    match run_blocking(move || ai.extract_brand(request)).await {
        Ok(result) => Json(result).into_response(),
        Err(error) => ai_error(error),
    }
}

/// Runs the synchronous port off the async workers.
async fn run_blocking<T, F>(job: F) -> Result<T, AiError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, AiError> + Send + 'static,
{
    match tokio::task::spawn_blocking(job).await {
        Ok(result) => result,
        Err(_) => Err(AiError::ProviderFailed(
            "the AI task could not be completed".to_string(),
        )),
    }
}

fn parse_body<T: DeserializeOwned>(body: &str) -> Result<T, Response> {
    serde_json::from_str(body)
        .map_err(|_| error_response(StatusCode::BAD_REQUEST, "invalid request body"))
}

/// HTTP projection of an [`AiError`], with fixed messages only.
fn ai_error(error: AiError) -> Response {
    match error {
        AiError::NotConfigured => error_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "AI provider is not configured",
        ),
        AiError::InvalidRequest(_) => error_response(StatusCode::BAD_REQUEST, "invalid AI request"),
        AiError::UnsafeUrl(_) => error_response(
            StatusCode::UNPROCESSABLE_ENTITY,
            "brand source URL is not allowed",
        ),
        AiError::SourceUnavailable(_) => error_response(
            StatusCode::UNPROCESSABLE_ENTITY,
            "brand source could not be read",
        ),
        AiError::ProviderFailed(_) | AiError::InvalidResponse => {
            error_response(StatusCode::BAD_GATEWAY, "AI provider request failed")
        }
    }
}

fn rate_limited(retry_after_seconds: u64) -> Response {
    let mut response = error_response(StatusCode::TOO_MANY_REQUESTS, "too many requests");
    let retry_after = HeaderValue::from_str(&retry_after_seconds.max(1).to_string())
        .unwrap_or_else(|_| HeaderValue::from_static("60"));
    response
        .headers_mut()
        .insert(header::RETRY_AFTER, retry_after);
    response
}

fn error_response(status: StatusCode, message: &'static str) -> Response {
    (status, Json(ErrorBody { error: message })).into_response()
}

#[derive(Debug, Serialize)]
struct ErrorBody {
    error: &'static str,
}
