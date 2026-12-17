//! Thin Axum handlers for the design-system resource routes.
//!
//! Every handler is a translation layer only: it extracts the query, calls one
//! [`ResourceCatalogPort`](atelier_core::ports::ResourceCatalogPort) method, and
//! maps the domain error to an HTTP status. No asset rules live here.
//!
//! Error mapping mirrors the original Atelier server:
//!
//! - [`ResourceError::InvalidId`] → `400 Bad Request`
//! - [`ResourceError::NotFound`] → `404 Not Found`
//! - [`ResourceError::ReadFailed`] → `500 Internal Server Error`
//!
//! The body is always `{"error": "..."}` with a fixed, path-free message; raw
//! adapter errors and filesystem paths are never serialized.
//!
//! No authentication middleware is registered here. When the router is mounted
//! under `nexus-gateway`, the global Bearer layer protects these routes.

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::{Deserialize, Serialize};

use atelier_core::model::resource::{
    ResourceBundlePayload, ResourceCatalogPayload, StyleSnippetResult,
};
use atelier_core::ports::ResourceError;

use crate::state::AtelierState;

/// Query of `GET /api/resources/bundle`.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BundleQuery {
    theme: Option<String>,
    pattern: Option<String>,
    include_core: Option<String>,
}

/// Query of `GET /api/resources/snippet`.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SnippetQuery {
    style_id: Option<String>,
}

/// `GET /api/resources/catalog`.
pub(crate) async fn catalog(
    State(state): State<AtelierState>,
) -> Result<Json<ResourceCatalogPayload>, ApiError> {
    state.resources().catalog().map(Json).map_err(ApiError)
}

/// `GET /api/resources/bundle?theme=&pattern=&includeCore=`.
pub(crate) async fn bundle(
    State(state): State<AtelierState>,
    Query(query): Query<BundleQuery>,
) -> Result<Json<ResourceBundlePayload>, ApiError> {
    let theme = query.theme.as_deref().unwrap_or("001");
    let pattern = query.pattern.as_deref().unwrap_or("split");
    // The browser server treats only the literal `0` as "skip core CSS".
    let include_core = query.include_core.as_deref() != Some("0");

    state
        .resources()
        .bundle(theme, pattern, include_core)
        .map(Json)
        .map_err(ApiError)
}

/// `GET /api/resources/snippet?styleId=`.
pub(crate) async fn snippet(
    State(state): State<AtelierState>,
    Query(query): Query<SnippetQuery>,
) -> Result<Json<StyleSnippetResult>, ApiError> {
    let style_id = query.style_id.as_deref().unwrap_or("001");
    state
        .resources()
        .snippet(style_id)
        .map(Json)
        .map_err(ApiError)
}

/// HTTP projection of a [`ResourceError`].
pub(crate) struct ApiError(ResourceError);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self.0 {
            ResourceError::InvalidId(_) => (StatusCode::BAD_REQUEST, "invalid resource identifier"),
            ResourceError::NotFound(_) => (StatusCode::NOT_FOUND, "resource not found"),
            ResourceError::ReadFailed(_) => {
                (StatusCode::INTERNAL_SERVER_ERROR, "resource unavailable")
            }
        };
        (status, Json(ErrorBody { error: message })).into_response()
    }
}

#[derive(Debug, Serialize)]
struct ErrorBody {
    error: &'static str,
}
