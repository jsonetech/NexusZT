//! Thin Axum handlers for the first-party growth analytics routes.
//!
//! Every handler is a translation layer only: it parses the request, calls one
//! [`GrowthRepository`](atelier_core::ports::GrowthRepository) method, and maps
//! the domain error to an HTTP status. Sanitization, bot classification,
//! aggregation, and the tracker body live in `atelier-core`.
//!
//! | Method | Route | Success | Errors |
//! |--------|-------|---------|--------|
//! | `OPTIONS` | `/api/growth/collect` | `204` | — |
//! | `POST` | `/api/growth/collect` | `201` `{ok,id,quality}` | `400`, `500` |
//! | `GET` | `/api/growth/report?siteId&range&quality` | `200` report | `500` |
//! | `DELETE` | `/api/growth/events?siteId` | `200` `{ok,siteId}` | `500` |
//! | `GET` | `/api/growth/tracker.js?siteId` | `200` JavaScript | `500` |
//!
//! The collect body may be JSON (`application/json`) or JSON text
//! (`text/plain`, what `navigator.sendBeacon` sends); an empty body is treated
//! as `{}` and malformed JSON is `400`.
//!
//! CORS is an explicit allowlist, never `*`: the collector and the tracker echo
//! `Access-Control-Allow-Origin` only when the request `Origin` is listed in
//! [`AtelierState::growth_public_origins`], and the report and delete routes
//! emit no CORS headers at all. The router ships no authentication layer:
//! when mounted under `nexus-gateway`, the gateway's Bearer layer must protect
//! report and delete while leaving the collector and tracker publicly
//! reachable.

use axum::extract::{Query, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::{Deserialize, Serialize};

use atelier_core::growth::{
    collector_input, parse_quality_param, parse_range_param, sanitize_site_id,
};
use atelier_core::model::growth::{GrowthReportSummary, GrowthTrafficClass};
use atelier_core::ports::{CollectedEvent, GrowthError};

use crate::state::AtelierState;

/// Methods advertised on the collector preflight.
const COLLECT_METHODS: &str = "POST, OPTIONS";

/// Website-script MIME type of the tracker.
const TRACKER_CONTENT_TYPE: &str = "application/javascript; charset=utf-8";

// ── Handlers ────────────────────────────────────────────────────────────

/// `OPTIONS /api/growth/collect`.
pub(crate) async fn collect_options(
    State(state): State<AtelierState>,
    headers: HeaderMap,
) -> Response {
    let mut response = StatusCode::NO_CONTENT.into_response();
    apply_cors(&mut response, &state, &headers, CorsMode::Preflight);
    response
}

/// `POST /api/growth/collect`.
pub(crate) async fn collect(
    State(state): State<AtelierState>,
    headers: HeaderMap,
    body: String,
) -> Response {
    let mut response = match store_event(&state, &headers, &body) {
        Ok(collected) => (
            StatusCode::CREATED,
            Json(CollectResponse {
                ok: true,
                id: collected.id,
                quality: collected.quality,
            }),
        )
            .into_response(),
        Err(error) => error.into_response(),
    };
    apply_cors(&mut response, &state, &headers, CorsMode::Simple);
    response
}

/// `GET /api/growth/report?siteId&range&quality`.
pub(crate) async fn report(
    State(state): State<AtelierState>,
    Query(query): Query<ReportQuery>,
) -> Result<Json<GrowthReportSummary>, ApiError> {
    let site_id = sanitize_site_id(query.site_id.as_deref().unwrap_or(""));
    let range = parse_range_param(query.range.as_deref().unwrap_or(""));
    let quality = parse_quality_param(query.quality.as_deref().unwrap_or(""));
    growth(&state)?
        .report(&site_id, range, quality)
        .map(Json)
        .map_err(ApiError)
}

/// `DELETE /api/growth/events?siteId`.
pub(crate) async fn clear(
    State(state): State<AtelierState>,
    Query(query): Query<SiteQuery>,
) -> Result<Json<ClearResponse>, ApiError> {
    let site_id = sanitize_site_id(query.site_id.as_deref().unwrap_or(""));
    growth(&state)?.clear(&site_id).map_err(ApiError)?;
    Ok(Json(ClearResponse { ok: true, site_id }))
}

/// `GET /api/growth/tracker.js?siteId`.
pub(crate) async fn tracker(
    State(state): State<AtelierState>,
    headers: HeaderMap,
    Query(query): Query<SiteQuery>,
) -> Response {
    let site_id = sanitize_site_id(query.site_id.as_deref().unwrap_or(""));
    let mut response = match growth(&state)
        .and_then(|repository| repository.tracker_script(&site_id).map_err(ApiError))
    {
        Ok(script) => (
            [
                (
                    header::CONTENT_TYPE,
                    HeaderValue::from_static(TRACKER_CONTENT_TYPE),
                ),
                (header::CACHE_CONTROL, HeaderValue::from_static("no-store")),
            ],
            script,
        )
            .into_response(),
        Err(error) => error.into_response(),
    };
    apply_cors(&mut response, &state, &headers, CorsMode::Simple);
    response
}

// ── Request parsing ────────────────────────────────────────────────────

/// Query of `GET /api/growth/report`.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReportQuery {
    site_id: Option<String>,
    range: Option<String>,
    quality: Option<String>,
}

/// Query of the delete and tracker routes.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SiteQuery {
    site_id: Option<String>,
}

/// Parses the collect body and stores the event.
fn store_event(
    state: &AtelierState,
    headers: &HeaderMap,
    body: &str,
) -> Result<CollectedEvent, ApiError> {
    let value = parse_body(body)?;
    let mut input = collector_input(&value);
    input.user_agent = headers
        .get(header::USER_AGENT)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string);
    growth(state)?.collect(input).map_err(ApiError)
}

/// Parses the body like the TypeScript handler.
///
/// An empty body is `{}` (what Express's JSON parser produces), malformed JSON
/// is `400`, and any valid non-object JSON is treated as `{}` because the
/// handler only reads object bodies.
fn parse_body(body: &str) -> Result<serde_json::Value, ApiError> {
    if body.trim().is_empty() {
        return Ok(serde_json::Value::Object(serde_json::Map::new()));
    }
    match serde_json::from_str::<serde_json::Value>(body).map_err(|_| {
        ApiError(GrowthError::InvalidEvent(
            "invalid request body".to_string(),
        ))
    })? {
        value @ serde_json::Value::Object(_) => Ok(value),
        _ => Ok(serde_json::Value::Object(serde_json::Map::new())),
    }
}

/// Resolves the growth port, configured by the gateway wiring.
fn growth(
    state: &AtelierState,
) -> Result<&std::sync::Arc<dyn atelier_core::ports::GrowthRepository>, ApiError> {
    state.growth().ok_or_else(|| {
        ApiError(GrowthError::StorageFailed(
            "growth collector is not configured".to_string(),
        ))
    })
}

// ── CORS ───────────────────────────────────────────────────────────────

/// How much of the CORS header set a response advertises.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CorsMode {
    /// Only `Access-Control-Allow-Origin` (actual requests).
    Simple,
    /// Origin, methods, and headers (the collector preflight).
    Preflight,
}

/// Adds the CORS headers of an allowlisted origin.
///
/// `Vary: Origin` is set whenever the request carries an `Origin`, even a
/// rejected one, so shared caches never reuse an allowed response for another
/// origin.
fn apply_cors(response: &mut Response, state: &AtelierState, headers: &HeaderMap, mode: CorsMode) {
    if headers.contains_key(header::ORIGIN) {
        response
            .headers_mut()
            .insert(header::VARY, HeaderValue::from_static("Origin"));
    }
    let Some(origin) = headers
        .get(header::ORIGIN)
        .and_then(|value| value.to_str().ok())
        .filter(|origin| {
            state
                .growth_public_origins()
                .iter()
                .any(|allowed| allowed == origin)
        })
    else {
        return;
    };
    let Ok(origin) = HeaderValue::from_str(origin) else {
        return;
    };
    let response_headers = response.headers_mut();
    response_headers.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, origin);
    if mode == CorsMode::Preflight {
        response_headers.insert(
            header::ACCESS_CONTROL_ALLOW_METHODS,
            HeaderValue::from_static(COLLECT_METHODS),
        );
        response_headers.insert(
            header::ACCESS_CONTROL_ALLOW_HEADERS,
            HeaderValue::from_static("Content-Type"),
        );
    }
}

// ── Responses ─────────────────────────────────────────────────────────

/// Body of a successful collect.
#[derive(Debug, Serialize)]
struct CollectResponse {
    ok: bool,
    id: String,
    quality: GrowthTrafficClass,
}

/// Body of a successful delete.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClearResponse {
    ok: bool,
    site_id: String,
}

/// HTTP projection of a [`GrowthError`].
pub(crate) struct ApiError(GrowthError);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self.0 {
            GrowthError::InvalidEvent(_) => (StatusCode::BAD_REQUEST, "invalid event payload"),
            GrowthError::StorageFailed(_) | GrowthError::ReportFailed(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "growth storage unavailable",
            ),
        };
        (status, Json(ErrorBody { error: message })).into_response()
    }
}

#[derive(Debug, Serialize)]
struct ErrorBody {
    error: &'static str,
}
