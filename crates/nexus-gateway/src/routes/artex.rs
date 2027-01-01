//! HTTP endpoints for the clean-room ARTEX API (tenant-scoped SQLite + SSE).
//!
//! - `GET  /api/artex/tasks`
//! - `POST /api/artex/tasks`
//! - `GET  /api/artex/tasks/{task_id}/goals`
//! - `POST /api/artex/tasks/{task_id}/goals`
//! - `GET  /api/artex/tasks/{task_id}/findings`
//! - `POST /api/artex/tasks/{task_id}/findings`
//! - `GET  /api/artex/tasks/{task_id}/findings/{finding_id}/traffic`
//! - `POST /api/artex/tasks/{task_id}/exchanges`
//! - `GET  /api/artex/exchanges/{exchange_id}`
//! - `GET  /api/artex/tasks/{task_id}/assets`
//! - `POST /api/artex/tasks/{task_id}/assets`
//! - `GET  /api/artex/tasks/{task_id}/capabilities`
//! - `GET  /api/artex/tasks/{task_id}/intercept-rules`
//! - `POST /api/artex/tasks/{task_id}/intercept-rules`
//! - `GET  /api/artex/tasks/{task_id}/lessons`
//! - `POST /api/artex/tasks/{task_id}/lessons`
//! - `GET  /api/artex/tasks/{task_id}/anchor`
//! - `GET  /api/artex/events` (SSE stream)

use std::sync::{Arc, OnceLock};

use axum::extract::{Extension, Path};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use nexus_acp::hub;
use nexus_artex_api::{
    ApiError, ArtexApiService, CreateAssetRequest, CreateExchangeRequest, CreateFindingRequest,
    CreateGoalRequest, CreateInterceptRuleRequest, CreateLessonRequest, CreateTaskRequest,
};
use nexus_artex_store::SqliteStore;
use serde_json::json;
use tokio::sync::broadcast;
use uuid::Uuid;

use crate::authn::context::AuthContext;
use crate::tenant_scope::TenantScope;

/// Broadcast channel for live ARTEX UI events (SSE).
fn event_bus() -> &'static broadcast::Sender<(String, String)> {
    static BUS: OnceLock<broadcast::Sender<(String, String)>> = OnceLock::new();
    BUS.get_or_init(|| broadcast::channel(128).0)
}

fn publish_event(tenant_id: &str, event: serde_json::Value) {
    let _ = event_bus().send((tenant_id.to_owned(), event.to_string()));
}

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
    Ok(ArtexApiService::with_sqlite(Arc::new(store)))
}

fn map_api_error(err: ApiError) -> Response {
    match err {
        ApiError::Validation(detail) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "validation_error", "detail": detail })),
        )
            .into_response(),
        ApiError::NotFound(detail) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "not_found", "detail": detail })),
        )
            .into_response(),
        ApiError::Store(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": "store_error", "detail": e.to_string() })),
        )
            .into_response(),
    }
}

fn parse_uuid(raw: &str, label: &str) -> Result<Uuid, Response> {
    Uuid::parse_str(raw).map_err(|_| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_id", "detail": format!("invalid {label} uuid") })),
        )
            .into_response()
    })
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
        Ok(task) => {
            publish_event(&context.tenant_id, json!({ "kind": "task_created", "id": task.id }));
            (StatusCode::CREATED, Json(task)).into_response()
        }
        Err(err) => map_api_error(err),
    }
}

/// `GET /api/artex/tasks/{task_id}/goals`
pub async fn list_goals(
    Extension(context): Extension<AuthContext>,
    Path(task_id): Path<String>,
) -> Response {
    let task_id = match parse_uuid(&task_id, "task_id") {
        Ok(id) => id,
        Err(r) => return r,
    };
    let service = match open_tenant_service(&context.tenant_id) {
        Ok(s) => s,
        Err(r) => return r,
    };
    match service.list_goals(task_id).await {
        Ok(goals) => (StatusCode::OK, Json(json!({ "goals": goals }))).into_response(),
        Err(err) => map_api_error(err),
    }
}

/// `POST /api/artex/tasks/{task_id}/goals`
pub async fn create_goal(
    Extension(context): Extension<AuthContext>,
    Path(task_id): Path<String>,
    Json(req): Json<CreateGoalRequest>,
) -> Response {
    let task_id = match parse_uuid(&task_id, "task_id") {
        Ok(id) => id,
        Err(r) => return r,
    };
    let service = match open_tenant_service(&context.tenant_id) {
        Ok(s) => s,
        Err(r) => return r,
    };
    match service.create_goal(task_id, req).await {
        Ok(goal) => {
            publish_event(
                &context.tenant_id,
                json!({ "kind": "goal_created", "task_id": task_id, "id": goal.id }),
            );
            (StatusCode::CREATED, Json(goal)).into_response()
        }
        Err(err) => map_api_error(err),
    }
}

/// `GET /api/artex/tasks/{task_id}/findings`
pub async fn list_findings(
    Extension(context): Extension<AuthContext>,
    Path(task_id): Path<String>,
) -> Response {
    let task_id = match parse_uuid(&task_id, "task_id") {
        Ok(id) => id,
        Err(r) => return r,
    };
    let service = match open_tenant_service(&context.tenant_id) {
        Ok(s) => s,
        Err(r) => return r,
    };
    match service.list_findings(task_id).await {
        Ok(findings) => (StatusCode::OK, Json(json!({ "findings": findings }))).into_response(),
        Err(err) => map_api_error(err),
    }
}

/// `POST /api/artex/tasks/{task_id}/findings`
pub async fn create_finding(
    Extension(context): Extension<AuthContext>,
    Path(task_id): Path<String>,
    Json(req): Json<CreateFindingRequest>,
) -> Response {
    let task_id = match parse_uuid(&task_id, "task_id") {
        Ok(id) => id,
        Err(r) => return r,
    };
    let service = match open_tenant_service(&context.tenant_id) {
        Ok(s) => s,
        Err(r) => return r,
    };
    match service.create_finding(task_id, req).await {
        Ok(finding) => {
            publish_event(
                &context.tenant_id,
                json!({ "kind": "finding_recorded", "task_id": task_id, "id": finding.id }),
            );
            (StatusCode::CREATED, Json(finding)).into_response()
        }
        Err(err) => map_api_error(err),
    }
}

/// `GET /api/artex/tasks/{task_id}/findings/{finding_id}/traffic`
pub async fn list_finding_traffic(
    Extension(context): Extension<AuthContext>,
    Path((_task_id, finding_id)): Path<(String, String)>,
) -> Response {
    let finding_id = match parse_uuid(&finding_id, "finding_id") {
        Ok(id) => id,
        Err(r) => return r,
    };
    let service = match open_tenant_service(&context.tenant_id) {
        Ok(s) => s,
        Err(r) => return r,
    };
    match service.list_finding_traffic(finding_id).await {
        Ok(traffic) => (StatusCode::OK, Json(json!({ "traffic": traffic }))).into_response(),
        Err(err) => map_api_error(err),
    }
}

/// `POST /api/artex/tasks/{task_id}/exchanges`
pub async fn create_exchange(
    Extension(context): Extension<AuthContext>,
    Path(task_id): Path<String>,
    Json(req): Json<CreateExchangeRequest>,
) -> Response {
    let task_id = match parse_uuid(&task_id, "task_id") {
        Ok(id) => id,
        Err(r) => return r,
    };
    let service = match open_tenant_service(&context.tenant_id) {
        Ok(s) => s,
        Err(r) => return r,
    };
    match service.create_exchange(task_id, req).await {
        Ok(ex) => {
            publish_event(
                &context.tenant_id,
                json!({ "kind": "exchange_recorded", "task_id": task_id, "id": ex.id }),
            );
            (StatusCode::CREATED, Json(ex)).into_response()
        }
        Err(err) => map_api_error(err),
    }
}

/// `GET /api/artex/exchanges/{exchange_id}`
pub async fn get_exchange(
    Extension(context): Extension<AuthContext>,
    Path(exchange_id): Path<String>,
) -> Response {
    let exchange_id = match parse_uuid(&exchange_id, "exchange_id") {
        Ok(id) => id,
        Err(r) => return r,
    };
    let service = match open_tenant_service(&context.tenant_id) {
        Ok(s) => s,
        Err(r) => return r,
    };
    match service.get_exchange(exchange_id).await {
        Ok(ex) => (StatusCode::OK, Json(ex)).into_response(),
        Err(err) => map_api_error(err),
    }
}

/// `GET /api/artex/tasks/{task_id}/assets`
pub async fn list_assets(
    Extension(context): Extension<AuthContext>,
    Path(task_id): Path<String>,
) -> Response {
    let task_id = match parse_uuid(&task_id, "task_id") {
        Ok(id) => id,
        Err(r) => return r,
    };
    let service = match open_tenant_service(&context.tenant_id) {
        Ok(s) => s,
        Err(r) => return r,
    };
    match service.list_assets(task_id).await {
        Ok(assets) => (StatusCode::OK, Json(json!({ "assets": assets }))).into_response(),
        Err(err) => map_api_error(err),
    }
}

/// `POST /api/artex/tasks/{task_id}/assets`
pub async fn create_asset(
    Extension(context): Extension<AuthContext>,
    Path(task_id): Path<String>,
    Json(req): Json<CreateAssetRequest>,
) -> Response {
    let task_id = match parse_uuid(&task_id, "task_id") {
        Ok(id) => id,
        Err(r) => return r,
    };
    let service = match open_tenant_service(&context.tenant_id) {
        Ok(s) => s,
        Err(r) => return r,
    };
    match service.create_asset(task_id, req).await {
        Ok(asset) => (StatusCode::CREATED, Json(asset)).into_response(),
        Err(err) => map_api_error(err),
    }
}

/// `GET /api/artex/tasks/{task_id}/capabilities`
pub async fn list_capabilities(
    Extension(context): Extension<AuthContext>,
    Path(task_id): Path<String>,
) -> Response {
    let task_id = match parse_uuid(&task_id, "task_id") {
        Ok(id) => id,
        Err(r) => return r,
    };
    let service = match open_tenant_service(&context.tenant_id) {
        Ok(s) => s,
        Err(r) => return r,
    };
    match service.list_capabilities(task_id).await {
        Ok(capabilities) => {
            (StatusCode::OK, Json(json!({ "capabilities": capabilities }))).into_response()
        }
        Err(err) => map_api_error(err),
    }
}

/// `GET /api/artex/tasks/{task_id}/intercept-rules`
pub async fn list_intercept_rules(
    Extension(context): Extension<AuthContext>,
    Path(task_id): Path<String>,
) -> Response {
    let task_id = match parse_uuid(&task_id, "task_id") {
        Ok(id) => id,
        Err(r) => return r,
    };
    let service = match open_tenant_service(&context.tenant_id) {
        Ok(s) => s,
        Err(r) => return r,
    };
    match service.list_intercept_rules(task_id).await {
        Ok(rules) => (StatusCode::OK, Json(json!({ "rules": rules }))).into_response(),
        Err(err) => map_api_error(err),
    }
}

/// `POST /api/artex/tasks/{task_id}/intercept-rules`
pub async fn create_intercept_rule(
    Extension(context): Extension<AuthContext>,
    Path(task_id): Path<String>,
    Json(req): Json<CreateInterceptRuleRequest>,
) -> Response {
    let task_id = match parse_uuid(&task_id, "task_id") {
        Ok(id) => id,
        Err(r) => return r,
    };
    let service = match open_tenant_service(&context.tenant_id) {
        Ok(s) => s,
        Err(r) => return r,
    };
    match service.create_intercept_rule(task_id, req).await {
        Ok(rule) => (StatusCode::CREATED, Json(rule)).into_response(),
        Err(err) => map_api_error(err),
    }
}

/// `GET /api/artex/tasks/{task_id}/lessons`
pub async fn list_lessons(
    Extension(context): Extension<AuthContext>,
    Path(task_id): Path<String>,
) -> Response {
    let task_id = match parse_uuid(&task_id, "task_id") {
        Ok(id) => id,
        Err(r) => return r,
    };
    let service = match open_tenant_service(&context.tenant_id) {
        Ok(s) => s,
        Err(r) => return r,
    };
    match service.list_lessons(task_id).await {
        Ok(lessons) => (StatusCode::OK, Json(json!({ "lessons": lessons }))).into_response(),
        Err(err) => map_api_error(err),
    }
}

/// `POST /api/artex/tasks/{task_id}/lessons`
pub async fn create_lesson(
    Extension(context): Extension<AuthContext>,
    Path(task_id): Path<String>,
    Json(req): Json<CreateLessonRequest>,
) -> Response {
    let task_id = match parse_uuid(&task_id, "task_id") {
        Ok(id) => id,
        Err(r) => return r,
    };
    let service = match open_tenant_service(&context.tenant_id) {
        Ok(s) => s,
        Err(r) => return r,
    };
    match service.create_lesson(task_id, req).await {
        Ok(lesson) => (StatusCode::CREATED, Json(lesson)).into_response(),
        Err(err) => map_api_error(err),
    }
}

/// `GET /api/artex/tasks/{task_id}/anchor`
pub async fn get_anchor(
    Extension(context): Extension<AuthContext>,
    Path(task_id): Path<String>,
) -> Response {
    let task_id = match parse_uuid(&task_id, "task_id") {
        Ok(id) => id,
        Err(r) => return r,
    };
    let service = match open_tenant_service(&context.tenant_id) {
        Ok(s) => s,
        Err(r) => return r,
    };
    match service.get_anchor(task_id).await {
        Ok(anchor) => (StatusCode::OK, Json(json!({ "anchor": anchor }))).into_response(),
        Err(err) => map_api_error(err),
    }
}

/// `GET /api/artex/events`: tenant-scoped Server-Sent Events endpoint.
///
/// Emits a `connected` SSE frame immediately and drains any queued tenant
/// events currently buffered on the broadcast channel. Zero extra crate deps.
pub async fn events(Extension(context): Extension<AuthContext>) -> Response {
    let mut rx = event_bus().subscribe();
    let mut body = String::from("event: connected\ndata: {\"status\":\"ok\"}\n\n");
    while let Ok((ev_tenant, payload)) = rx.try_recv() {
        if ev_tenant == context.tenant_id {
            body.push_str("data: ");
            body.push_str(&payload);
            body.push_str("\n\n");
        }
    }
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/event-stream; charset=utf-8"),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        body,
    )
        .into_response()
}

// --- Human-in-the-loop Approvals Queue (tenant-scoped) ---

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PendingApproval {
    pub id: Uuid,
    pub task_id: Uuid,
    pub target: String,
    pub goal: String,
    pub status: String,
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApprovalDecisionRequest {
    pub decision: String,
}

fn approvals_store() -> &'static std::sync::Mutex<std::collections::HashMap<String, Vec<PendingApproval>>> {
    static STORE: OnceLock<std::sync::Mutex<std::collections::HashMap<String, Vec<PendingApproval>>>> =
        OnceLock::new();
    STORE.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
}

/// `GET /api/artex/approvals`: list pending ARTEX approvals for the caller's tenant.
pub async fn list_approvals(Extension(context): Extension<AuthContext>) -> Response {
    let guard = approvals_store().lock().unwrap_or_else(|e| e.into_inner());
    let items: Vec<PendingApproval> = guard
        .get(&context.tenant_id)
        .cloned()
        .unwrap_or_default();
    (StatusCode::OK, Json(json!({ "approvals": items }))).into_response()
}

/// `POST /api/artex/approvals/{approval_id}/decide`: approve or reject one pending intent.
pub async fn decide_approval(
    Extension(context): Extension<AuthContext>,
    Path(approval_id): Path<String>,
    Json(req): Json<ApprovalDecisionRequest>,
) -> Response {
    let id = match parse_uuid(&approval_id, "approval_id") {
        Ok(id) => id,
        Err(r) => return r,
    };
    let decision = req.decision.trim().to_ascii_lowercase();
    if decision != "approve" && decision != "reject" && decision != "deny" {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_decision", "detail": "decision must be approve, reject, or deny" })),
        )
            .into_response();
    }
    let mut guard = approvals_store().lock().unwrap_or_else(|e| e.into_inner());
    let list = guard.entry(context.tenant_id.clone()).or_default();
    let Some(pos) = list.iter().position(|item| item.id == id) else {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "not_found", "detail": "approval not found" })),
        )
            .into_response();
    };
    let mut item = list.remove(pos);
    item.status = if decision == "approve" {
        "approved".into()
    } else {
        "rejected".into()
    };
    let _ = event_bus().send((context.tenant_id, json!({ "type": "approval", "item": item }).to_string()));
    (StatusCode::OK, Json(item)).into_response()
}
