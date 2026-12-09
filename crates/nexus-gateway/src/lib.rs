//! Axum gateway server, routes, and middleware for NEXUS-ZT.

pub mod cme_sim;
pub mod error;
pub mod middleware_auth;
pub mod resilience;
pub mod response_cache;
pub mod routes;
#[cfg(windows)]
pub mod service;
pub mod session_queue;
pub mod smart_router;
pub mod state;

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
pub fn build_router(state: AppState) -> Router {
    let protected = Router::new()
        .route("/ready", get(routes::ready::handler))
        .route("/metrics", get(routes::metrics::handler))
        .route("/v1/models", get(routes::models::handler))
        .route("/v1/chat/completions", post(routes::chat::handler))
        .route("/v1/mcp", post(routes::mcp::handler))
        .route("/v1/desk/state", get(routes::desk::state_handler))
        .route(
            "/v1/desk/kill-switch",
            post(routes::desk::kill_switch_handler),
        )
        .route("/v1/desk/autonomy", post(routes::desk::autonomy_handler))
        .route(
            "/v1/desk/intelligence/analyze",
            post(routes::desk::intelligence_analyze_handler),
        )
        .route(
            "/v1/desk/corpus/ingest",
            post(routes::desk::corpus_ingest_handler),
        )
        .route("/v1/desk/cycle", post(routes::desk::cycle_handler))
        .route(
            "/v1/desk/options/analyze",
            post(routes::desk::options_analyze_handler),
        )
        .route(
            "/v1/desk/tastytrade/status",
            get(routes::desk::tastytrade_status_handler),
        )
        .route(
            "/v1/desk/tastytrade/accounts",
            get(routes::desk::tastytrade_accounts_handler),
        )
        .route(
            "/v1/desk/tastytrade/accounts/{account_number}/balances",
            get(routes::desk::tastytrade_balances_handler),
        )
        .route(
            "/v1/desk/tastytrade/accounts/{account_number}/positions",
            get(routes::desk::tastytrade_positions_handler),
        )
        .route(
            "/v1/desk/tastytrade/accounts/{account_number}/transactions",
            get(routes::desk::tastytrade_transactions_handler),
        )
        .route(
            "/v1/desk/tastytrade/option-chains/{symbol}",
            get(routes::desk::tastytrade_option_chain_handler),
        )
        .route(
            "/v1/desk/tastytrade/orders/dry-run",
            post(routes::desk::tastytrade_dry_run_handler),
        )
        .route(
            "/v1/desk/tastytrade/orders",
            post(routes::desk::tastytrade_submit_order_handler),
        )
        .route(
            "/v1/desk/finra/status",
            get(routes::desk::finra_status_handler),
        )
        .route(
            "/v1/desk/finra/query",
            post(routes::desk::finra_query_handler),
        )
        .route("/v1/desk/cme/status", get(routes::desk::cme_status_handler))
        .route(
            "/v1/desk/cme/options-analytics",
            post(routes::desk::cme_options_analytics_handler),
        )
        .route(
            "/v1/desk/cme/option-series/{product_code}",
            get(routes::desk::cme_option_series_handler),
        )
        .route(
            "/v1/desk/cme/trading-hours/{exchange}",
            get(routes::desk::cme_trading_hours_handler),
        )
        .route(
            "/v1/desk/cme/settlements/{product_code}",
            get(routes::desk::cme_settlements_handler),
        )
        .route(
            "/v1/desk/cme/volume-oi/{product_code}",
            get(routes::desk::cme_volume_oi_handler),
        )
        .route(
            "/v1/desk/cme-sim/summary",
            post(routes::desk::cme_sim_summary_handler),
        )
        .route(
            "/v1/desk/cme-sim/positions",
            post(routes::desk::cme_sim_positions_handler),
        )
        .route(
            "/v1/desk/cme-sim/orders",
            post(routes::desk::cme_sim_orders_handler),
        )
        .route(
            "/v1/desk/cme-sim/options-grid",
            post(routes::desk::cme_sim_options_grid_handler),
        )
        .route(
            "/v1/desk/cme-sim/trade",
            post(routes::desk::cme_sim_trade_handler),
        )
        .route(
            "/v1/desk/cme-sim/flatten-all",
            post(routes::desk::cme_sim_flatten_handler),
        )
        .route(
            "/v1/desk/cme-sim/cancel-all",
            post(routes::desk::cme_sim_cancel_handler),
        )
        .route(
            "/v1/desk/cme-sim/run-cycle",
            post(routes::desk::cme_sim_run_cycle_handler),
        )
        .route("/admin/capture", post(routes::capture::handler))
        .route(
            "/admin/captures",
            get(routes::admin::list_captures_handler).delete(routes::admin::delete_capture_handler),
        )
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
        .route("/admin/hermes/attach", post(routes::hermes::attach_handler))
        .route(
            "/admin/hermes/runs",
            post(routes::hermes::start_run_handler),
        )
        .route(
            "/admin/hermes/runs/{id}",
            get(routes::hermes::get_run_handler),
        )
        .route(
            "/admin/hermes/runs/{id}/steer",
            post(routes::hermes::steer_run_handler),
        )
        .route(
            "/admin/hermes/runs/{id}/stop",
            post(routes::hermes::stop_run_handler),
        )
        .route(
            "/admin/hermes/runs/{id}/approval",
            post(routes::hermes::approval_run_handler),
        )
        .route("/admin/overview", get(routes::admin::overview_handler))
        .route("/admin/network", get(routes::admin::network_handler))
        .route("/admin/browsers", get(routes::admin::browsers_handler))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            middleware_auth::auth_middleware,
        ));

    Router::new()
        .route("/", get(routes::ui::root_redirect))
        .route("/ui", get(routes::ui::index_handler))
        .route("/ui/", get(routes::ui::index_handler))
        .route("/ui/{*path}", get(routes::ui::asset_handler))
        .route("/health", get(routes::health::handler))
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

/// Build the full application service: the router wrapped with the
/// tower-resilience circuit-breaker and time-limiter layers from
/// [`Config::resilience`](nexus_core::config::Config::resilience).
///
/// # Errors
///
/// Returns [`GatewayError::Resilience`] if a resilience layer cannot be built.
pub fn build_app(state: AppState) -> Result<ResilientService, GatewayError> {
    let resilience = state.config.resilience.clone().unwrap_or_default();
    let router = build_router(state);
    into_resilient_service(router, &resilience)
}
