//! Axum router of the Atelier HTTP surface.
//!
//! The router is mounted by `nexus-gateway`. It intentionally ships no
//! authentication layer of its own: when mounted under the gateway, the global
//! Bearer layer protects every route, including the `/api/resources/*` and
//! `/api/atelier/*` handlers composed here.

use axum::routing::{delete, get, post};
use axum::Router;

use crate::projects;
use crate::resources;
use crate::state::AtelierState;

/// Builds the Atelier router over the given state.
pub fn router(state: AtelierState) -> Router {
    Router::new()
        .route("/api/resources/catalog", get(resources::catalog))
        .route("/api/resources/bundle", get(resources::bundle))
        .route("/api/resources/snippet", get(resources::snippet))
        .route(
            "/api/atelier/projects",
            get(projects::list_projects).post(projects::save_project),
        )
        .route(
            "/api/atelier/projects/{id}",
            delete(projects::delete_project),
        )
        .route(
            "/api/atelier/brand-dna",
            get(projects::brand_dna).put(projects::save_brand_dna),
        )
        .route(
            "/api/atelier/favorites",
            get(projects::favorites).put(projects::save_favorites),
        )
        .route("/api/atelier/library/backup", get(projects::backup))
        .route("/api/atelier/library/import", post(projects::import))
        .with_state(state)
}
