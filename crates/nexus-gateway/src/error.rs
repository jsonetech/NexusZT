//! Typed error surface for the gateway.
//!
//! Every fallible handler returns a [`GatewayError`], which renders itself as a
//! JSON HTTP response via [`IntoResponse`]. No production path unwraps, expects,
//! panics, or uses `unsafe`.

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

/// Errors produced while serving gateway requests.
#[derive(Debug, thiserror::Error)]
pub enum GatewayError {
    /// The agent engine is not wired into the shared state.
    #[error("agent engine is not configured")]
    AgentUnavailable,

    /// The durable backend is not wired into the shared state.
    #[error("durable backend is not configured")]
    DurableUnavailable,

    /// The agent invocation failed (for example, no live model is reachable).
    #[error("agent invocation failed: {0}")]
    Agent(#[from] nexus_agent::AgentError),

    /// The upstream model provider call failed.
    #[error("provider call failed: {0}")]
    Provider(#[from] nexus_providers::ProviderError),

    /// A durable step failed.
    #[error("durable step failed: {0}")]
    Durable(#[from] nexus_durable::DurableBackendError),

    /// A resilience layer could not be built from configuration.
    #[error("resilience layer misconfigured: {0}")]
    Resilience(String),

    /// The encrypted capture store is not wired into the shared state.
    #[error("capture store is not configured")]
    CaptureUnavailable,

    /// Persisting a captured session failed.
    #[error("capture store error: {0}")]
    Capture(#[from] nexus_secrets::StoreError),
}

impl GatewayError {
    /// The HTTP status and stable machine-readable code for this error.
    fn parts(&self) -> (StatusCode, &'static str) {
        match self {
            Self::AgentUnavailable => (StatusCode::SERVICE_UNAVAILABLE, "agent_unavailable"),
            Self::DurableUnavailable => (StatusCode::SERVICE_UNAVAILABLE, "durable_unavailable"),
            Self::Agent(_) => (StatusCode::BAD_GATEWAY, "agent_error"),
            Self::Provider(_) => (StatusCode::BAD_GATEWAY, "provider_error"),
            Self::Durable(_) => (StatusCode::INTERNAL_SERVER_ERROR, "durable_error"),
            Self::Resilience(_) => (StatusCode::INTERNAL_SERVER_ERROR, "resilience_error"),
            Self::CaptureUnavailable => (StatusCode::SERVICE_UNAVAILABLE, "capture_unavailable"),
            Self::Capture(_) => (StatusCode::INTERNAL_SERVER_ERROR, "capture_error"),
        }
    }
}

impl IntoResponse for GatewayError {
    fn into_response(self) -> Response {
        let (status, code) = self.parts();
        (
            status,
            Json(json!({ "error": code, "message": self.to_string() })),
        )
            .into_response()
    }
}
