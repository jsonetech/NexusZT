//! Thin Axum handlers for the first-party growth analytics routes.
//!
//! Every handler is a translation layer only: it parses the request, calls one
//! [`GrowthRepository`](atelier_core::ports::GrowthRepository) method, and maps
//! the domain error to an HTTP status. Sanitization, bot classification,
//! aggregation, and the tracker body live in `atelier-core`.
//!
//! # Ownership
//!
//! The protected routes take the caller's
//! [`GrowthOwnerId`](atelier_core::ports::GrowthOwnerId) from an
//! `axum::Extension<GrowthOwnerId>` inserted by the gateway's authentication
//! layer; it is never read from a body or a query string. Every read or
//! destructive operation is scoped to that owner, and a site owned by somebody
//! else answers `404`, exactly like a missing one, so ownership never leaks.
//!
//! When a protected handler is reached without the extension (the router was
//! mounted outside the auth layer), axum's `ExtensionRejection` answers `500`:
//! that is a wiring bug, never a client error, and it never panics.
//!
//! | Method | Route | Owner | Success | Errors |
//! |--------|-------|-------|---------|--------|
//! | `OPTIONS` | `/api/growth/collect` | — | `204` | — |
//! | `POST` | `/api/growth/collect` | — | `201` `{ok,id,quality}` | `400`, `404`, `413`, `500` |
//! | `GET` | `/api/growth/tracker.js?siteId` | — | `200` JavaScript | `404`, `500` |
//! | `POST` | `/api/growth/sites` | extension | `201` `{siteId,label}` | `400`, `409`, `500` |
//! | `GET` | `/api/growth/sites` | extension | `200` site list | `500` |
//! | `DELETE` | `/api/growth/sites/{site_id}` | extension | `204` | `404`, `500` |
//! | `GET` | `/api/growth/report?siteId&range&quality` | extension | `200` report | `404`, `500` |
//! | `DELETE` | `/api/growth/events?siteId` | extension | `204` | `404`, `500` |
//!
//! The collect body may be JSON (`application/json`) or JSON text
//! (`text/plain`, what `navigator.sendBeacon` sends); an empty body is treated
//! as `{}` and malformed JSON is `400`. Collection never registers a site
//! implicitly: an event for an unknown site is `404`.
//!
//! CORS is an explicit allowlist, never `*`: the collector and the tracker echo
//! `Access-Control-Allow-Origin` only when the request `Origin` is listed in
//! [`AtelierState::growth_public_origins`], and the owner-scoped routes emit no
//! CORS headers at all.

use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use serde::{Deserialize, Serialize};

use atelier_core::growth::{
    collector_input, parse_quality_param, parse_range_param, sanitize_site_id,
};
use atelier_core::model::growth::{GrowthReportSummary, GrowthTrafficClass};
use atelier_core::ports::{CollectedEvent, GrowthError, GrowthOwnerId, GrowthSite};

use crate::state::AtelierState;

/// Methods advertised on the collector preflight.
const COLLECT_METHODS: &str = "POST, OPTIONS";

/// Website-script MIME type of the tracker.
const TRACKER_CONTENT_TYPE: &str = "application/javascript; charset=utf-8";

// ── Public handlers ────────────────────────────────────────────────────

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

/// `GET /api/growth/tracker.js?siteId`.
///
/// The script only embeds the public site identifier, so this route is
/// owner-agnostic; an unknown site is a plain `404`.
pub(crate) async fn tracker(
    State(state): State<AtelierState>,
    headers: HeaderMap,
    Query(query): Query<SiteQuery>,
) -> Response {
    let site_id = sanitize_site_id(query.site_id.as_deref().unwrap_or(""));
    let script =
        growth(&state).and_then(|repository| repository.tracker_script(&site_id).map_err(ApiError));
    let mut response = match script {
        Ok(Some(script)) => (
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
        Ok(None) => ApiError(GrowthError::SiteNotFound(site_id)).into_response(),
        Err(error) => error.into_response(),
    };
    apply_cors(&mut response, &state, &headers, CorsMode::Simple);
    response
}

// ── Owner-scoped handlers ──────────────────────────────────────────────

/// `POST /api/growth/sites`.
pub(crate) async fn register_site(
    Extension(owner): Extension<GrowthOwnerId>,
    State(state): State<AtelierState>,
    Json(request): Json<RegisterSiteRequest>,
) -> Result<(StatusCode, Json<SiteResponse>), ApiError> {
    let site = growth(&state)?
        .register_site(&owner, &request.site_id, &request.label)
        .map_err(ApiError)?;
    Ok((
        StatusCode::CREATED,
        Json(SiteResponse {
            site_id: site.site_id,
            label: site.label,
        }),
    ))
}

/// `GET /api/growth/sites`.
pub(crate) async fn list_sites(
    Extension(owner): Extension<GrowthOwnerId>,
    State(state): State<AtelierState>,
) -> Result<Json<Vec<GrowthSite>>, ApiError> {
    growth(&state)?
        .list_sites(&owner)
        .map(Json)
        .map_err(ApiError)
}

/// `DELETE /api/growth/sites/{site_id}`.
pub(crate) async fn delete_site(
    Extension(owner): Extension<GrowthOwnerId>,
    State(state): State<AtelierState>,
    Path(site_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    growth(&state)?
        .delete_site(&owner, &site_id)
        .map_err(ApiError)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /api/growth/report?siteId&range&quality`.
pub(crate) async fn report(
    Extension(owner): Extension<GrowthOwnerId>,
    State(state): State<AtelierState>,
    Query(query): Query<ReportQuery>,
) -> Result<Json<GrowthReportSummary>, ApiError> {
    let site_id = sanitize_site_id(query.site_id.as_deref().unwrap_or(""));
    let range = parse_range_param(query.range.as_deref().unwrap_or(""));
    let quality = parse_quality_param(query.quality.as_deref().unwrap_or(""));
    growth(&state)?
        .report(&owner, &site_id, range, quality)
        .map(Json)
        .map_err(ApiError)
}

/// `DELETE /api/growth/events?siteId`.
pub(crate) async fn clear(
    Extension(owner): Extension<GrowthOwnerId>,
    State(state): State<AtelierState>,
    Query(query): Query<SiteQuery>,
) -> Result<StatusCode, ApiError> {
    let site_id = sanitize_site_id(query.site_id.as_deref().unwrap_or(""));
    growth(&state)?.clear(&owner, &site_id).map_err(ApiError)?;
    Ok(StatusCode::NO_CONTENT)
}

// ── Request parsing ────────────────────────────────────────────────────

/// Body of `POST /api/growth/sites`.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RegisterSiteRequest {
    #[serde(default)]
    site_id: String,
    #[serde(default)]
    label: String,
}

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

/// Body of a successful site registration.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SiteResponse {
    site_id: String,
    label: String,
}

/// HTTP projection of a [`GrowthError`].
///
/// Messages are fixed and detail-free: adapter messages, database paths, and
/// site or owner identifiers are never serialized back to the client.
pub(crate) struct ApiError(GrowthError);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self.0 {
            GrowthError::InvalidEvent(_) => (StatusCode::BAD_REQUEST, "invalid event payload"),
            GrowthError::InvalidOwner(_) => (StatusCode::BAD_REQUEST, "invalid owner"),
            GrowthError::InvalidSiteId(_) => (StatusCode::BAD_REQUEST, "invalid site id"),
            GrowthError::SiteNotFound(_) => (StatusCode::NOT_FOUND, "growth site not found"),
            GrowthError::SiteAlreadyExists(_) => {
                (StatusCode::CONFLICT, "growth site already exists")
            }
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
