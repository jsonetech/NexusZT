//! Axum routers of the Atelier HTTP surface.
//!
//! The routers are mounted by `nexus-gateway` and ship no authentication layer
//! of their own:
//!
//! - [`public_router`] holds the two public growth endpoints: `POST`/`OPTIONS
//!   /api/growth/collect` and `GET /api/growth/tracker.js`. The gateway mounts
//!   it BEFORE its Bearer layer, so a website can beacon events and serve its
//!   tracker without a token.
//! - [`router`] holds every protected route: the resource catalog, the studio
//!   library, and the owner-scoped growth management endpoints. The gateway
//!   mounts it INSIDE its Bearer layer, and that layer inserts the caller's
//!   `GrowthOwnerId` into the request extensions; the handlers read it from
//!   there and never from a body or query string.
//! - [`all_routes`] merges both for tests and single-app consumers that do
//!   their own auth wiring.
//!
//! The public growth CORS allowlist lives in [`AtelierState`] and is exact
//! match: no endpoint ever answers `Access-Control-Allow-Origin: *`.

use axum::extract::DefaultBodyLimit;
use axum::routing::{delete, get, post};
use axum::Router;

use crate::ai::{self, AI_BODY_LIMIT};
use crate::freelancer;
use crate::growth;
use crate::projects;
use crate::resources;
use crate::state::AtelierState;

/// Builds the public Atelier router over the given state.
///
/// It contains only the growth collector and tracker, which are public by
/// design and must be mounted before the gateway's authentication layer. The
/// collector body is capped at 64 KiB, matching the TypeScript server.
pub fn public_router(state: AtelierState) -> Router {
    let mut router: Router<AtelierState> = Router::new();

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
            .route("/api/growth/tracker.js", get(growth::tracker));
    }

    router.with_state(state)
}

/// Builds the protected Atelier router over the given state.
///
/// It contains the resource catalog, the studio library, the growth
/// management endpoints, and the AI routes. Mount it inside the gateway's
/// Bearer layer, which must insert a `GrowthOwnerId` into the request
/// extensions for every request that reaches a growth or AI handler.
///
/// The AI routes are always mounted: without a configured AI gateway they
/// answer `503`, so the surface is honest instead of missing. Their bodies are
/// capped at [`AI_BODY_LIMIT`] individually, leaving the larger library import
/// route on the gateway-wide limit.
pub fn router(state: AtelierState) -> Router {
    let mut router: Router<AtelierState> = Router::new()
        .route("/api/resources/catalog", get(resources::catalog))
        .route("/api/resources/bundle", get(resources::bundle))
        .route("/api/resources/snippet", get(resources::snippet))
        .route(
            "/api/agent/compose",
            post(ai::compose).layer(DefaultBodyLimit::max(AI_BODY_LIMIT)),
        )
        .route(
            "/api/brand/extract",
            post(ai::extract_brand).layer(DefaultBodyLimit::max(AI_BODY_LIMIT)),
        )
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

    // Owner-scoped growth management: every handler reads the owner from the
    // request extension inserted by the auth layer above this router.
    if state.growth().is_some() {
        router = router
            .route(
                "/api/growth/sites",
                get(growth::list_sites).post(growth::register_site),
            )
            .route("/api/growth/sites/{site_id}", delete(growth::delete_site))
            .route("/api/growth/report", get(growth::report))
            .route("/api/growth/events", delete(growth::clear));
    }

    router.with_state(state)
}

/// Merges the public and protected routers into one application.
///
/// Convenience for tests and single-app consumers: production wiring mounts
/// [`public_router`] before its auth layer and [`router`] inside it, never
/// this combined router.
pub fn all_routes(state: AtelierState) -> Router {
    public_router(state.clone()).merge(router(state))
}
