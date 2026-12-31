//! HTTP endpoints for the clean-room ARTEX task API (tenant-scoped SQLite).
//!
//! - `GET  /api/artex/tasks`
//! - `POST /api/artex/tasks`

use std::sync::Arc;

use axum::extract::Extension;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use nexus_acp::hub;
use nexus_artex_api::{ApiError, ArtexApiService, CreateTaskRequest};
use nexus_artex_store::SqliteStore;
use serde_json::json;

use crate::authn::context::AuthContext;
use crate::tenant_scope::TenantScope;

fn open_tenant_service(tenant_id: &str) -> Result<ArtexApiService, Response> {
    let state_dir = hub::try_default_state_dir().map_err(|err| {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": "state_dir_unavailable", "detail": err.to_string() })),
        )
            .into_response()
    })?;
    let scope = TenantScope::for_tenant(&state_dir, tenant_id).map_err(|err| {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": "tenant_scope_unavailable", "detail": err.to_string() })),
        )
            .into_response()
    })?;
    std::fs::create_dir_all(scope.directory()).map_err(|err| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": "store_dir_unavailable", "detail": err.to_string() })),
        )
            .into_response()
    })?;
    let db_path = scope.directory().join("artex.sqlite3");
    let db_str = db_path.to_str().ok_or_else(|| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": "invalid_store_path", "detail": "non-utf8 path" })),
        )
            .into_response()
    })?;
    let store = SqliteStore::new(db_str).map_err(|err| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": "store_unavailable", "detail": err.to_string() })),
        )
            .into_response()
    })?;
    Ok(ArtexApiService::new(Arc::new(store)))
}

fn map_api_error(err: ApiError) -> Response {
    match err {
        ApiError::Validation(detail) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "validation_error", "detail": detail })),
        )
            .into_response(),
        ApiError::Store(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": "store_error", "detail": e.to_string() })),
        )
            .into_response(),
    }
}

/// `GET /api/artex/tasks`: list all tasks in the caller's tenant store.
pub async fn list_tasks(Extension(context): Extension<AuthContext>) -> Response {
    let service = match open_tenant_service(&context.tenant_id) {
        Ok(s) => s,
        Err(resp) => return resp,
    };
    match service.list_tasks().await {
        Ok(tasks) => (StatusCode::OK, Json(json!({ "tasks": tasks }))).into_response(),
        Err(err) => map_api_error(err),
    }
}

/// `POST /api/artex/tasks`: create a new task in the caller's tenant store.
pub async fn create_task(
    Extension(context): Extension<AuthContext>,
    Json(req): Json<CreateTaskRequest>,
) -> Response {
    let service = match open_tenant_service(&context.tenant_id) {
        Ok(s) => s,
        Err(resp) => return resp,
    };
    match service.create_task(req).await {
        Ok(task) => (StatusCode::CREATED, Json(task)).into_response(),
        Err(err) => map_api_error(err),
    }
}
