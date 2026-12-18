//! Thin Axum handlers for the freelancer workspace routes.
//!
//! Every handler is a translation layer only: it parses the body, calls one
//! [`FreelancerRepository`](atelier_core::ports::FreelancerRepository) method,
//! and maps the domain error to an HTTP status. No workspace rule lives here.
//!
//! These routes are new to the Rust server; the original Angular app persisted
//! the workspace in `localStorage` (`kitkraft_*_v1` keys) and had no HTTP
//! surface for it. Each collection is replaced as a whole, matching the
//! replace-all writes of the browser service.
//!
//! | Method | Route | Body | Success | Errors |
//! |--------|-------|------|---------|--------|
//! | `GET` | `/api/atelier/freelancer/clients` | — | `200` client list | `500` |
//! | `PUT` | `/api/atelier/freelancer/clients` | `ClientContact[]` | `204` | `400`, `500` |
//! | `GET` | `/api/atelier/freelancer/tasks` | — | `200` task list | `500` |
//! | `PUT` | `/api/atelier/freelancer/tasks` | `KanbanTask[]` | `204` | `400`, `500` |
//! | `GET` | `/api/atelier/freelancer/habits` | — | `200` habit list | `500` |
//! | `PUT` | `/api/atelier/freelancer/habits` | `HabitItem[]` | `204` | `400`, `500` |
//! | `GET` | `/api/atelier/freelancer/calendar` | — | `200` event list | `500` |
//! | `PUT` | `/api/atelier/freelancer/calendar` | `CalendarEventItem[]` | `204` | `400`, `500` |
//!
//! Error bodies are always `{"error": "..."}` with a fixed, detail-free
//! message: malformed request JSON is `400` and storage failures are `500`.
//! Raw adapter errors and database paths are never serialized.
//!
//! No authentication middleware is registered here. When the router is mounted
//! under `nexus-gateway`, the global Bearer layer protects these routes.

use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;

use atelier_core::model::freelancer::{CalendarEventItem, ClientContact, HabitItem, KanbanTask};

use crate::projects::{parse_body, ApiError};
use crate::state::AtelierState;

/// `GET /api/atelier/freelancer/clients`.
pub(crate) async fn list_clients(
    State(state): State<AtelierState>,
) -> Result<Json<Vec<ClientContact>>, ApiError> {
    Ok(Json(state.freelancer().clients()?))
}

/// `PUT /api/atelier/freelancer/clients`.
pub(crate) async fn save_clients(
    State(state): State<AtelierState>,
    body: String,
) -> Result<StatusCode, ApiError> {
    let clients: Vec<ClientContact> = parse_body(&body)?;
    state.freelancer().save_clients(clients)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /api/atelier/freelancer/tasks`.
pub(crate) async fn list_tasks(
    State(state): State<AtelierState>,
) -> Result<Json<Vec<KanbanTask>>, ApiError> {
    Ok(Json(state.freelancer().tasks()?))
}

/// `PUT /api/atelier/freelancer/tasks`.
pub(crate) async fn save_tasks(
    State(state): State<AtelierState>,
    body: String,
) -> Result<StatusCode, ApiError> {
    let tasks: Vec<KanbanTask> = parse_body(&body)?;
    state.freelancer().save_tasks(tasks)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /api/atelier/freelancer/habits`.
pub(crate) async fn list_habits(
    State(state): State<AtelierState>,
) -> Result<Json<Vec<HabitItem>>, ApiError> {
    Ok(Json(state.freelancer().habits()?))
}

/// `PUT /api/atelier/freelancer/habits`.
pub(crate) async fn save_habits(
    State(state): State<AtelierState>,
    body: String,
) -> Result<StatusCode, ApiError> {
    let habits: Vec<HabitItem> = parse_body(&body)?;
    state.freelancer().save_habits(habits)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /api/atelier/freelancer/calendar`.
pub(crate) async fn list_calendar(
    State(state): State<AtelierState>,
) -> Result<Json<Vec<CalendarEventItem>>, ApiError> {
    Ok(Json(state.freelancer().calendar()?))
}

/// `PUT /api/atelier/freelancer/calendar`.
pub(crate) async fn save_calendar(
    State(state): State<AtelierState>,
    body: String,
) -> Result<StatusCode, ApiError> {
    let events: Vec<CalendarEventItem> = parse_body(&body)?;
    state.freelancer().save_calendar(events)?;
    Ok(StatusCode::NO_CONTENT)
}
