//! Axum router of the Atelier HTTP surface.
//!
//! The router is mounted by `nexus-gateway`. It intentionally ships no
//! authentication layer of its own: when mounted under the gateway, the global
//! Bearer layer protects every route, including the `/api/resources/*`,
//! `/api/atelier/*`, and the growth report/delete handlers composed here. The
//! growth collector and tracker are public by design (their CORS allowlist
//! lives in [`AtelierState`]), so the gateway wiring must exempt exactly those
//! two paths and protect every other route.

use axum::extract::DefaultBodyLimit;
use axum::routing::{delete, get, post};
use axum::Router;

use crate::freelancer;
use crate::growth;
use crate::projects;
use crate::resources;
use crate::state::AtelierState;

/// Builds the Atelier router over the given state.
pub fn router(state: AtelierState) -> Router {
    let mut router = Router::new()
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
        .route(
            "/api/atelier/freelancer/clients",
            get(freelancer::list_clients).put(freelancer::save_clients),
        )
        .route(
            "/api/atelier/freelancer/tasks",
            get(freelancer::list_tasks).put(freelancer::save_tasks),
        )
        .route(
            "/api/atelier/freelancer/habits",
            get(freelancer::list_habits).put(freelancer::save_habits),
        )
        .route(
            "/api/atelier/freelancer/calendar",
            get(freelancer::list_calendar).put(freelancer::save_calendar),
        );

    // The growth routes need the analytics store; without it they stay
    // unmounted instead of answering with a half-configured surface.
    if state.growth().is_some() {
        router = router
            .route(
                "/api/growth/collect",
                post(growth::collect)
                    .options(growth::collect_options)
                    // The TypeScript server capped collector bodies at 64kb.
                    .layer(DefaultBodyLimit::max(64 * 1024)),
            )
            .route("/api/growth/report", get(growth::report))
            .route("/api/growth/events", delete(growth::clear))
            .route("/api/growth/tracker.js", get(growth::tracker));
    }

    router.with_state(state)
}
