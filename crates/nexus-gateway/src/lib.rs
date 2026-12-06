//! Axum gateway server, routes, and middleware for NEXUS-ZT.

pub mod middleware_auth;
pub mod routes;
pub mod state;

pub use state::AppState;

use std::time::Duration;

use axum::{
    http::StatusCode,
    middleware,
    routing::{get, post},
    Router,
};
use tower_http::{limit::RequestBodyLimitLayer, timeout::TimeoutLayer, trace::TraceLayer};

/// Maximum accepted request body size (10 MiB).
pub const MAX_REQUEST_BODY_BYTES: usize = 10 * 1024 * 1024;

/// Build the gateway router with authentication, tracing, timeout and body-size limits.
pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(routes::health::handler))
        .route("/v1/chat/completions", post(routes::chat::handler))
        .route("/admin/capture", post(routes::capture::handler))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            middleware_auth::auth_middleware,
        ))
        .layer(TraceLayer::new_for_http())
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(state.config.gateway.request_timeout_secs),
        ))
        .layer(RequestBodyLimitLayer::new(MAX_REQUEST_BODY_BYTES))
        .with_state(state)
}
