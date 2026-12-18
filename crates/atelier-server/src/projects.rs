//! Thin Axum handlers for the studio library routes.
//!
//! Every handler is a translation layer only: it parses the body, calls one
//! [`ProjectRepository`](atelier_core::ports::ProjectRepository) method, and
//! maps the domain error to an HTTP status. No library rule lives here.
//!
//! These routes are new to the Rust server; the original Angular app persisted
//! the library in `localStorage` and had no HTTP surface for it. The JSON
//! documents are the same ones the browser service stores, so a backup exported
//! by the web app imports here unchanged.
//!
//! | Method | Route | Body | Success | Errors |
//! |--------|-------|------|---------|--------|
//! | `GET` | `/api/atelier/projects` | — | `200` project list | `500` |
//! | `POST` | `/api/atelier/projects` | `SavedStudioProject` | `201` saved project | `400`, `500` |
//! | `DELETE` | `/api/atelier/projects/{id}` | — | `204` | `404`, `500` |
//! | `GET` | `/api/atelier/brand-dna` | — | `200` brand DNA | `500` |
//! | `PUT` | `/api/atelier/brand-dna` | `BrandKitDna` | `204` | `400`, `500` |
//! | `GET` | `/api/atelier/favorites` | — | `200` favorites | `500` |
//! | `PUT` | `/api/atelier/favorites` | `Favorites` | `204` | `400`, `500` |
//! | `GET` | `/api/atelier/library/backup` | — | `200` backup JSON | `500` |
//! | `POST` | `/api/atelier/library/import` | backup JSON | `204` | `400`, `500` |
//!
//! Error bodies are always `{"error": "..."}` with a fixed, detail-free
//! message: malformed request JSON is `400`, an unknown project id is `404`,
//! and storage failures are `500`. Raw adapter errors and database paths are
//! never serialized.
//!
//! The handlers read the body as text and parse it themselves, so malformed
//! JSON maps to the same `400` body on every write route instead of axum's
//! extractor-specific rejection.
//!
//! No authentication middleware is registered here. When the router is mounted
//! under `nexus-gateway`, the global Bearer layer protects these routes.

use axum::extract::{Path, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::de::DeserializeOwned;
use serde::Serialize;

use atelier_core::model::studio::{BrandKitDna, SavedStudioProject};
use atelier_core::ports::{Favorites, StoreError};

use crate::state::AtelierState;

/// `GET /api/atelier/projects`.
pub(crate) async fn list_projects(
    State(state): State<AtelierState>,
) -> Result<Json<Vec<SavedStudioProject>>, ApiError> {
    state.projects().list().map(Json).map_err(ApiError)
}

/// `POST /api/atelier/projects`.
pub(crate) async fn save_project(
    State(state): State<AtelierState>,
    body: String,
) -> Result<(StatusCode, Json<SavedStudioProject>), ApiError> {
    let project: SavedStudioProject = parse_body(&body)?;
    state.projects().save(project.clone()).map_err(ApiError)?;
    Ok((StatusCode::CREATED, Json(project)))
}

/// `DELETE /api/atelier/projects/{id}`.
pub(crate) async fn delete_project(
    State(state): State<AtelierState>,
    Path(project_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    state.projects().delete(&project_id).map_err(ApiError)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /api/atelier/brand-dna`.
pub(crate) async fn brand_dna(
    State(state): State<AtelierState>,
) -> Result<Json<BrandKitDna>, ApiError> {
    state.projects().brand_dna().map(Json).map_err(ApiError)
}

/// `PUT /api/atelier/brand-dna`.
pub(crate) async fn save_brand_dna(
    State(state): State<AtelierState>,
    body: String,
) -> Result<StatusCode, ApiError> {
    let brand_dna: BrandKitDna = parse_body(&body)?;
    state
        .projects()
        .save_brand_dna(brand_dna)
        .map_err(ApiError)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /api/atelier/favorites`.
pub(crate) async fn favorites(
    State(state): State<AtelierState>,
) -> Result<Json<Favorites>, ApiError> {
    state.projects().favorites().map(Json).map_err(ApiError)
}

/// `PUT /api/atelier/favorites`.
pub(crate) async fn save_favorites(
    State(state): State<AtelierState>,
    body: String,
) -> Result<StatusCode, ApiError> {
    let favorites: Favorites = parse_body(&body)?;
    state
        .projects()
        .save_favorites(favorites)
        .map_err(ApiError)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /api/atelier/library/backup`.
///
/// The repository already returns the pretty-printed backup document, so it is
/// served verbatim as `application/json`.
pub(crate) async fn backup(State(state): State<AtelierState>) -> Result<Response, ApiError> {
    let backup = state.projects().export_backup().map_err(ApiError)?;
    Ok(([(header::CONTENT_TYPE, "application/json")], backup).into_response())
}

/// `POST /api/atelier/library/import`.
pub(crate) async fn import(
    State(state): State<AtelierState>,
    body: String,
) -> Result<StatusCode, ApiError> {
    state.projects().import_backup(&body).map_err(ApiError)?;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) fn parse_body<T: DeserializeOwned>(body: &str) -> Result<T, ApiError> {
    serde_json::from_str(body).map_err(|_| {
        ApiError(StoreError::InvalidPayload(
            "invalid request body".to_string(),
        ))
    })
}

/// HTTP projection of a [`StoreError`].
pub(crate) struct ApiError(StoreError);

impl From<StoreError> for ApiError {
    fn from(error: StoreError) -> Self {
        Self(error)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self.0 {
            StoreError::NotFound(_) => (StatusCode::NOT_FOUND, "project not found"),
            StoreError::InvalidPayload(_) => (StatusCode::BAD_REQUEST, "invalid payload"),
            StoreError::ReadFailed(_) | StoreError::WriteFailed(_) => {
                (StatusCode::INTERNAL_SERVER_ERROR, "storage unavailable")
            }
        };
        (status, Json(ErrorBody { error: message })).into_response()
    }
}

#[derive(Debug, Serialize)]
struct ErrorBody {
    error: &'static str,
}
