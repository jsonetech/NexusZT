//! Prometheus `/metrics` exposition endpoint.

use axum::extract::State;
use axum::http::header::CONTENT_TYPE;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use prometheus::{Encoder, TextEncoder};

use crate::state::AppState;

/// `GET /metrics` — Prometheus text exposition of gateway & TOON cache metrics.
pub async fn handler(State(state): State<AppState>) -> impl IntoResponse {
    if let Some(cm) = &state.cache_metrics {
        cm.entries
            .set(i64::try_from(state.arbiter.cache_size()).unwrap_or(i64::MAX));
    }
    let encoder = TextEncoder::new();
    let metric_families = state.metrics_registry.gather();
    let mut buffer = Vec::new();
    if let Err(err) = encoder.encode(&metric_families, &mut buffer) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            [(CONTENT_TYPE, "text/plain; charset=utf-8")],
            format!("metrics encoding error: {err}"),
        );
    }
    let body = String::from_utf8(buffer).unwrap_or_default();
    (
        StatusCode::OK,
        [(CONTENT_TYPE, "text/plain; version=0.0.4; charset=utf-8")],
        body,
    )
}
