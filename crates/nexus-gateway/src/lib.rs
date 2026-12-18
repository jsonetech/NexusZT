//! Axum gateway server, routes, and middleware for NEXUS-ZT.

pub mod atelier;
pub mod bootstrap;
pub mod error;
pub mod lifecycle;
pub mod logging;
pub mod middleware_auth;
pub mod resilience;
pub mod response_cache;
pub mod routes;
#[cfg(windows)]
pub mod service;
pub mod session_queue;
pub mod smart_router;
pub mod state;

pub use atelier::{growth_owner_middleware, AiProviderSettings, AtelierRuntime, AtelierSettings};
pub use error::GatewayError;
pub use resilience::{into_resilient_service, ResilientService};
pub use state::{AppState, Readiness, SubsystemState};

use std::time::Duration;

use axum::{
    http::StatusCode,
    middleware,
    routing::{get, post},
    Router,
};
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
///
/// When the state carries an [`AtelierRuntime`](atelier::AtelierRuntime), the
/// Atelier routers are mounted too: the public growth endpoints before the
/// Bearer layer and every other Atelier route inside it, with the configured
/// growth owner inserted after authentication. See [`atelier`] for the policy.
pub fn build_router(state: AppState) -> Router {
    let protected = Router::new()
        .route("/ready", get(routes::ready::handler))
        .route("/metrics", get(routes::metrics::handler))
        .route("/v1/models", get(routes::models::handler))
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
        .layer(middleware::from_fn_with_state(
            state.clone(),
            middleware_auth::auth_middleware,
        ));

    let timeout = Duration::from_secs(state.config.gateway.request_timeout_secs);
    let gateway = Router::new()
        .route("/", get(routes::ui::root_redirect))
        .route("/ui", get(routes::ui::index_handler))
        .route("/ui/", get(routes::ui::index_handler))
        .route("/ui/{*path}", get(routes::ui::asset_handler))
        .route("/fonts/{*path}", get(routes::ui::font_handler))
        .route("/brand/{*path}", get(routes::ui::brand_handler))
        .route("/assets/{*path}", get(routes::ui::assets_handler))
        .route("/health", get(routes::health::handler))
        .merge(protected)
        .layer(CorsLayer::permissive());
    let mut app: Router = request_guards(gateway, timeout).with_state(state.clone());

    // The Atelier routers are merged after the gateway-wide layers: the public
    // growth endpoints bring their own exact CORS allowlist (never `*`), and
    // the protected ones get this gateway's Bearer layer plus the owner
    // middleware. See `atelier` for the route policy.
    if let Some(atelier) = state.atelier.clone() {
        let owner = atelier.owner().clone();
        let protected_atelier = atelier_server::router(atelier.state())
            .layer(middleware::from_fn(move |request, next| {
                let owner = owner.clone();
                async move { atelier::growth_owner_middleware(owner, request, next).await }
            }))
            .layer(middleware::from_fn_with_state(
                state.clone(),
                middleware_auth::auth_middleware,
            ));
        app = app
            .merge(request_guards(
                atelier_server::public_router(atelier.state()),
                timeout,
            ))
            .merge(request_guards(protected_atelier, timeout));
    }

    app
}

/// Layers shared by every served surface: tracing, the per-request timeout,
/// and the maximum request body size.
fn request_guards<S>(router: Router<S>, timeout: Duration) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router
        .layer(TraceLayer::new_for_http())
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            timeout,
        ))
        .layer(RequestBodyLimitLayer::new(MAX_REQUEST_BODY_BYTES))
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
