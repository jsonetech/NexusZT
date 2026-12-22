//! Axum gateway server, routes, and middleware for NEXUS-ZT.

pub mod anchor;
pub mod authn;
pub mod bootstrap;
pub mod error;
pub mod landmark;
pub mod layout;
pub mod lifecycle;
pub mod logging;
pub mod middleware_auth;
pub mod otel;
pub mod profile;
pub mod resilience;
pub mod response_cache;
pub mod routes;
#[cfg(windows)]
pub mod service;
pub mod session_queue;
pub mod smart_router;
pub mod state;
pub mod tsa;

pub use error::GatewayError;
pub use resilience::{into_resilient_service, ResilientService};
pub use state::{AppState, Readiness, SubsystemState};

use std::time::Duration;

use axum::{
    http::StatusCode,
    middleware,
    routing::{get, patch, post, put},
    Router,
};

use authn::context::{require_role, session_auth, ANY_ROLE, OWNER_ONLY};
use tower_http::{
    cors::CorsLayer, limit::RequestBodyLimitLayer, timeout::TimeoutLayer, trace::TraceLayer,
};

/// Maximum accepted request body size (10 MiB).
pub const MAX_REQUEST_BODY_BYTES: usize = 10 * 1024 * 1024;

/// Build the gateway router with authentication, tracing, timeout and body-size limits.
///
/// This is the core application router (v1 health plus the v5 `/ready` and
/// `/v1/chat/completions` endpoints). The resilience layers are applied around
/// it by [`build_app`], because tower-resilience's typed errors and the retry
/// layer's `Clone` bound do not compose with `Router::layer`.
pub fn build_router(state: AppState) -> Router {
    // Session-authenticated routes. They stay inside the bearer-protected
    // router (the legacy middleware is unchanged); within it, `session_auth`
    // resolves the `nxs_` token into an `AuthContext` and `require_role`
    // enforces the matrix documented in `authn::context::ROUTE_ROLES`.
    let session_authed = Router::new()
        .route(
            "/v1/auth/logout",
            post(routes::authn::logout).layer(middleware::from_fn(require_role(ANY_ROLE))),
        )
        .route(
            "/v1/auth/me",
            get(routes::authn::me).layer(middleware::from_fn(require_role(ANY_ROLE))),
        )
        // Tenant administration: Owner-only, and always scoped to the
        // caller's tenant inside the handlers.
        .route(
            "/admin/authn/users",
            get(routes::admin_authn::list_users)
                .post(routes::admin_authn::create_user)
                .layer(middleware::from_fn(require_role(OWNER_ONLY))),
        )
        .route(
            "/admin/authn/users/{id}",
            patch(routes::admin_authn::update_user)
                .layer(middleware::from_fn(require_role(OWNER_ONLY))),
        )
        .route(
            "/admin/authn/users/{id}/revoke-sessions",
            post(routes::admin_authn::revoke_user_sessions)
                .layer(middleware::from_fn(require_role(OWNER_ONLY))),
        )
        // The installation's ACP signing public key (kid + fingerprint).
        .route(
            "/v1/tenant/keys",
            get(routes::admin_authn::tenant_keys)
                .layer(middleware::from_fn(require_role(OWNER_ONLY))),
        )
        // Industry profiles: the tenant's active profile and the catalog any
        // session may read; switching it is Owner-only and tenant-scoped.
        .route(
            "/v1/profile",
            get(routes::profile::get_profile).layer(middleware::from_fn(require_role(ANY_ROLE))),
        )
        .route(
            "/v1/profile/catalog",
            get(routes::profile::get_profile_catalog)
                .layer(middleware::from_fn(require_role(ANY_ROLE))),
        )
        .route(
            "/admin/tenants/{id}/profile",
            put(routes::profile::set_tenant_profile)
                .layer(middleware::from_fn(require_role(OWNER_ONLY))),
        )
        // Layout engine (blueprint UI §2.2): every session manages its own
        // layout; the server validates it against the active profile, the
        // caller's role and the tenant's governance before persisting.
        .route(
            "/v1/ui/layout",
            get(routes::ui_layout::get_layout)
                .put(routes::ui_layout::put_layout)
                .layer(middleware::from_fn(require_role(ANY_ROLE))),
        )
        .route(
            "/v1/ui/layout/reset",
            post(routes::ui_layout::reset_layout)
                .layer(middleware::from_fn(require_role(ANY_ROLE))),
        )
        .route(
            "/v1/ui/layout/export",
            get(routes::ui_layout::export_layout)
                .layer(middleware::from_fn(require_role(ANY_ROLE))),
        )
        .route(
            "/v1/ui/layout/import",
            put(routes::ui_layout::import_layout)
                .layer(middleware::from_fn(require_role(ANY_ROLE))),
        )
        .route_layer(middleware::from_fn_with_state(state.clone(), session_auth));

    let protected = Router::new()
        .route("/ready", get(routes::ready::handler))
        .route("/metrics", get(routes::metrics::handler))
        .route("/v1/models", get(routes::models::handler))
        .route("/v1/acp/receipt", post(routes::receipts::post_receipt))
        .route("/v1/landmarks/latest", get(routes::landmarks::latest))
        .route(
            "/v1/landmarks/standalone",
            get(routes::landmarks::standalone),
        )
        .route(
            "/v1/landmarks/{tree_size}",
            get(routes::landmarks::by_tree_size),
        )
        .route(resilience::MODEL_ROUTE, post(routes::chat::handler))
        .route("/v1/mcp", post(routes::mcp::handler))
        .route("/admin/errors", get(routes::admin::errors_handler))
        .route("/admin/arbiter", get(routes::admin::arbiter_handler))
        .route(
            "/admin/arbiter/preview",
            post(routes::admin::preview_handler),
        )
        .route(
            "/admin/arbiter/toggle",
            post(routes::admin::toggle_arbiter_handler),
        )
        .route("/admin/overview", get(routes::admin::overview_handler))
        .route("/admin/network", get(routes::admin::network_handler))
        .route("/admin/browsers", get(routes::admin::browsers_handler))
        .route(
            "/admin/acp/receipts",
            get(routes::admin::acp_receipts_handler),
        )
        .route(
            "/admin/acp/violations",
            get(routes::admin::acp_violations_handler),
        )
        .route(
            "/admin/acp/receipts/verify",
            post(routes::admin::verify_acp_receipt_handler),
        )
        .route(
            "/admin/acp/correlation",
            get(routes::admin::acp_correlation_handler),
        )
        .route(
            "/admin/acp/posture",
            get(routes::admin::acp_posture_handler),
        )
        .route(
            "/admin/acp/review/queue",
            get(routes::admin::acp_review_queue_handler),
        )
        .route(
            "/admin/acp/review/ack",
            post(routes::admin::acp_review_ack_handler),
        )
        .route(
            "/admin/acp/review/decide",
            post(routes::admin::acp_review_decide_handler),
        )
        .route(
            "/admin/acp-hub/agents",
            get(routes::acp_hub::list_agents_handler),
        )
        .route(
            "/admin/acp-hub/agents/{id}/toggle",
            post(routes::acp_hub::toggle_agent_handler),
        )
        .route(
            "/admin/acp-hub/agents/{id}/mode",
            post(routes::acp_hub::set_mode_handler),
        )
        .route(
            "/admin/acp-hub/agents/{id}/install",
            post(routes::acp_hub::install_agent_handler),
        )
        .route(
            "/admin/acp-hub/config",
            get(routes::acp_hub::get_config_handler).put(routes::acp_hub::put_config_handler),
        )
        .route(
            "/admin/acp-hub/presets",
            post(routes::acp_hub::apply_preset_handler),
        )
        .route(
            "/admin/acp-hub/sync",
            post(routes::acp_hub::sync_registry_handler),
        )
        .merge(session_authed)
        .layer(middleware::from_fn_with_state(
            state.clone(),
            middleware_auth::auth_middleware,
        ));

    Router::new()
        .route("/", get(routes::ui::root_redirect))
        .route("/ui", get(routes::ui::index_handler))
        .route("/ui/", get(routes::ui::index_handler))
        .route("/ui/{*path}", get(routes::ui::asset_handler))
        .route("/fonts/{*path}", get(routes::ui::font_handler))
        .route("/brand/{*path}", get(routes::ui::brand_handler))
        .route("/assets/{*path}", get(routes::ui::assets_handler))
        .route("/health", get(routes::health::handler))
        .route("/v1/auth/register", post(routes::authn::register))
        .route("/v1/auth/login", post(routes::authn::login))
        .merge(protected)
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(state.config.gateway.request_timeout_secs),
        ))
        .layer(RequestBodyLimitLayer::new(MAX_REQUEST_BODY_BYTES))
        .with_state(state)
}

/// Build the full application service: the router with the tower-resilience
/// circuit breaker and time limiter from
/// [`Config::resilience`](nexus_core::config::Config::resilience) and the
/// `gateway.max_concurrent_requests` limit around its model route
/// (`POST /v1/chat/completions`). The other routes are not guarded, so the
/// probes and the admin API keep answering while the model does not.
///
/// # Errors
///
/// Returns [`GatewayError::Resilience`] if a resilience layer cannot be built.
pub fn build_app(state: AppState) -> Result<ResilientService, GatewayError> {
    let resilience = state.config.resilience.clone().unwrap_or_default();
    let max_concurrent_requests = state.config.gateway.max_concurrent_requests;
    let router = build_router(state);
    into_resilient_service(router, &resilience, max_concurrent_requests)
}
