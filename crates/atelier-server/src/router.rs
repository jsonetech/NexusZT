//! Axum router of the Atelier HTTP surface.
//!
//! The router is mounted by `nexus-gateway`. It intentionally ships no
//! authentication layer of its own: when mounted under the gateway, the global
//! Bearer layer protects every route, including the `/api/resources/*` handlers
//! composed here.

use axum::routing::get;
use axum::Router;

use crate::resources;
use crate::state::AtelierState;

/// Builds the Atelier router over the given state.
pub fn router(state: AtelierState) -> Router {
    Router::new()
        .route("/api/resources/catalog", get(resources::catalog))
        .route("/api/resources/bundle", get(resources::bundle))
        .route("/api/resources/snippet", get(resources::snippet))
        .with_state(state)
}
