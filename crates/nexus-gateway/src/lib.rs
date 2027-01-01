//! Axum gateway server, routes, and middleware for NEXUS-ZT.

pub mod anchor;
pub mod authn;
pub mod backup;
pub mod bootstrap;
pub mod bundle;
pub mod bundle_verify;
pub mod counter_reporter;
pub mod error;
pub mod evidence;
pub mod ha;
pub mod harness_adapters;
pub mod key_custody;
pub mod landmark;
pub mod landmark_scheduler;
pub mod layout;
pub mod lifecycle;
pub mod logging;
pub mod middleware_auth;
pub mod ops_store;
pub mod otel;
pub mod payload_store;
pub mod policy;
pub mod profile;
pub mod rate_limit;
mod receipt_ledger;
pub mod resilience;
pub mod response_cache;
pub mod routes;
#[cfg(windows)]
pub mod service;
pub mod session_queue;
pub mod smart_router;
pub mod state;
pub mod tenant_policy;
pub mod tenant_scope;
pub mod tsa;

pub use error::GatewayError;
pub use resilience::{into_resilient_service, ResilientService};
pub use state::{AppState, Readiness, SubsystemState};

use std::time::Duration;

use axum::{
    extract::DefaultBodyLimit,
    http::{header, HeaderValue, Method, StatusCode},
    middleware,
    routing::{get, patch, post, put},
    Router,
};

use authn::context::session_auth;
use tower_http::{
    cors::{AllowOrigin, CorsLayer},
    limit::RequestBodyLimitLayer,
    timeout::TimeoutLayer,
    trace::TraceLayer,
};

/// Maximum accepted request body size (10 MiB).
pub const MAX_REQUEST_BODY_BYTES: usize = 10 * 1024 * 1024;

/// The CORS policy of the gateway.
///
/// Cross-origin access is off unless an origin is configured: with an empty
/// `gateway.cors_allowed_origins` the browser gets no
/// `Access-Control-Allow-Origin` header, so a foreign page cannot read the
/// gateway or send a preflighted request to it. Each configured origin is
/// admitted exactly, with the gateway's methods and the headers a client needs
/// (the bearer credential and a JSON body).
fn cors_layer(origins: &[String]) -> CorsLayer {
    let allowed: Vec<HeaderValue> = origins
        .iter()
        .filter_map(|origin| match HeaderValue::from_str(origin.trim()) {
            Ok(value) => Some(value),
            Err(_) => {
                tracing::warn!(origin = %origin, "ignoring an invalid CORS origin");
                None
            }
        })
        .collect();
    if allowed.is_empty() {
        return CorsLayer::new();
    }
    CorsLayer::new()
        .allow_origin(AllowOrigin::list(allowed))
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
        ])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE])
}

/// Build the gateway router with authentication, tracing, timeout and body-size limits.
///
/// This is the core application router (v1 health plus the v5 `/ready` and
/// `/v1/chat/completions` endpoints). The resilience layers are applied around
/// it by [`build_app`], because tower-resilience's typed errors and the retry
/// layer's `Clone` bound do not compose with `Router::layer`.
pub fn build_router(state: AppState) -> Router {
    // The cross-origin policy is read once: an empty allowlist denies every
    // foreign origin.
    let cors = cors_layer(&state.config.gateway.cors_allowed_origins);
    // One bearer layer for every protected route: it accepts the configured
    // static operator token (the legacy shared token, unchanged) or a live
    // `nxs_` session token. Inside it, `session_auth` resolves a session into
    // an `AuthContext` (the operator token passes through without one), and
    // `policy::guard` enforces the plane and role matrix of
    // `policy::ROUTE_POLICIES`: every route below is classified there, and an
    // unclassified route is refused.
    let protected = Router::new()
        // Operator plane: global administration of the installation.
        .route("/ready", get(routes::ready::handler))
        .route("/metrics", get(routes::metrics::handler))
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
        .route("/admin/backup", post(routes::admin::backup_create_handler))
        .route(
            "/admin/backup/verify",
            post(routes::admin::backup_verify_handler),
        )
        // Tenant plane: session-scoped routes that read the caller's identity.
        .route("/v1/auth/logout", post(routes::authn::logout))
        .route("/v1/auth/me", get(routes::authn::me))
        // Invitations: an Owner admits a user while registration is closed.
        .route(
            "/v1/invitations",
            post(routes::invitations::create_invitation),
        )
        .route(
            "/admin/authn/users",
            get(routes::admin_authn::list_users).post(routes::admin_authn::create_user),
        )
        .route(
            "/admin/authn/users/{id}",
            patch(routes::admin_authn::update_user),
        )
        .route(
            "/admin/authn/users/{id}/revoke-sessions",
            post(routes::admin_authn::revoke_user_sessions),
        )
        // The installation's ACP signing public key (kid + fingerprint).
        .route("/v1/tenant/keys", get(routes::admin_authn::tenant_keys))
        // API keys: machine credentials of the tenant, administered by an
        // Owner over a user session (the token is shown once).
        .route(
            "/v1/tenant/api-keys",
            get(routes::api_keys::list_api_keys).post(routes::api_keys::create_api_key),
        )
        .route(
            "/v1/tenant/api-keys/{id}/revoke",
            post(routes::api_keys::revoke_api_key),
        )
        // Industry profiles: the tenant's active profile, the catalog any
        // session may read, and the Owner-only switch.
        .route("/v1/profile", get(routes::profile::get_profile))
        .route(
            "/v1/profile/catalog",
            get(routes::profile::get_profile_catalog),
        )
        .route(
            "/admin/tenants/{id}/profile",
            put(routes::profile::set_tenant_profile),
        )
        // Layout engine (blueprint UI §2.2): every session manages its own
        // layout; the server validates it against the active profile, the
        // caller's role and the tenant's governance before persisting.
        .route(
            "/v1/ui/layout",
            get(routes::ui_layout::get_layout).put(routes::ui_layout::put_layout),
        )
        .route("/v1/ui/layout/reset", post(routes::ui_layout::reset_layout))
        .route(
            "/v1/ui/layout/export",
            get(routes::ui_layout::export_layout),
        )
        .route(
            "/v1/ui/layout/import",
            put(routes::ui_layout::import_layout),
        )
        // Tenant plane, legacy operator token admitted: these routes do not
        // read an `AuthContext`, so the pre-session credential still serves
        // them (legacy operator mode unchanged).
        .route("/v1/models", get(routes::models::handler))
        .route("/v1/landmarks/latest", get(routes::landmarks::latest))
        .route("/v1/landmarks/status", get(routes::landmarks::status))
        .route(
            "/v1/landmarks/standalone",
            get(routes::landmarks::standalone),
        )
        .route(
            "/v1/landmarks/{tree_size}",
            get(routes::landmarks::by_tree_size),
        )
        .route("/v1/anchor", post(routes::anchor::post_anchor))
        .route("/v1/anchor/status", get(routes::anchor::anchor_status))
        .route("/v1/acp/receipt", post(routes::receipts::post_receipt))
        .route("/v1/acp/receipts", get(routes::receipts::list_receipts))
        // Typed domain records: the body names a payload schema of the active
        // profile and is validated against it before sealing; a correction
        // appends a new receipt citing the corrected one.
        .route("/v1/records", post(routes::records::post_record))
        .route(
            "/v1/records/corrections",
            post(routes::records::post_correction),
        )
        .route(
            "/v1/records/salted-commitment",
            post(routes::salted::create_commitment),
        )
        .route(
            "/v1/records/verify-commitment",
            post(routes::salted::verify_commitment),
        )
        .route(
            "/v1/records/salted-commitments",
            get(routes::salted::list_commitments),
        )
        // Clean-room ARTEX API (tenant-scoped SQLite + SSE).
        .route(
            "/api/artex/tasks",
            get(routes::artex::list_tasks).post(routes::artex::create_task),
        )
        .route(
            "/api/artex/tasks/{task_id}/goals",
            get(routes::artex::list_goals).post(routes::artex::create_goal),
        )
        .route(
            "/api/artex/tasks/{task_id}/findings",
            get(routes::artex::list_findings).post(routes::artex::create_finding),
        )
        .route(
            "/api/artex/tasks/{task_id}/findings/{finding_id}/traffic",
            get(routes::artex::list_finding_traffic),
        )
        .route(
            "/api/artex/tasks/{task_id}/exchanges",
            post(routes::artex::create_exchange),
        )
        .route(
            "/api/artex/exchanges/{exchange_id}",
            get(routes::artex::get_exchange),
        )
        .route(
            "/api/artex/tasks/{task_id}/assets",
            get(routes::artex::list_assets).post(routes::artex::create_asset),
        )
        .route(
            "/api/artex/tasks/{task_id}/capabilities",
            get(routes::artex::list_capabilities),
        )
        .route(
            "/api/artex/tasks/{task_id}/intercept-rules",
            get(routes::artex::list_intercept_rules).post(routes::artex::create_intercept_rule),
        )
        .route(
            "/api/artex/tasks/{task_id}/lessons",
            get(routes::artex::list_lessons).post(routes::artex::create_lesson),
        )
        .route(
            "/api/artex/tasks/{task_id}/anchor",
            get(routes::artex::get_anchor),
        )
        .route("/api/artex/events", get(routes::artex::events))
        .route("/api/artex/approvals", get(routes::artex::list_approvals))
        .route(
            "/api/artex/approvals/{approval_id}/decide",
            post(routes::artex::decide_approval),
        )
        // Clean-room AI-Infra-Guard scanner (MIT YAML rules, snapshot evaluation).
        .route("/api/ai-guard/rules", get(routes::ai_guard::list_rules))
        .route("/api/ai-guard/scan", post(routes::ai_guard::scan_snapshots))
        // Opt-in, Owner-only local terminal (fail-closed unless NEXUS_ZT_TERMINAL_ENABLED=1).
        .route("/api/terminal/status", get(routes::terminal::status))
        .route("/api/terminal/exec", post(routes::terminal::exec_command))
        // Clean-room ScopeSentry orchestration (validate & shell-free argv preview).
        .route("/api/scope/status", get(routes::scope::status))
        .route("/api/scope/validate", post(routes::scope::validate_target))
        .route("/api/scope/prepare", post(routes::scope::prepare_adapter))
        // Clean-room DeepSeek Harness core (plugins, slots, dock, conversation views).
        .route("/api/harness/manifest", get(routes::harness::manifest))
        .route("/api/harness/layout", get(routes::harness::get_layout))
        .route(
            "/api/harness/layout/op",
            post(routes::harness::apply_layout_op),
        )
        .route("/api/harness/sessions", get(routes::harness::list_sessions))
        .route(
            "/api/harness/sessions/{session_id}/conversation",
            get(routes::harness::get_conversation),
        )
        .route(
            "/api/harness/sessions/{session_id}/search",
            get(routes::harness::search_session),
        )
        .route(
            "/api/harness/sessions/{session_id}/plan",
            get(routes::harness::get_plan),
        )
        .route(
            "/api/harness/sessions/{session_id}/events",
            get(routes::harness::list_events).post(routes::harness::append_event),
        )
        .route(
            "/api/harness/sessions/{session_id}/goal",
            get(routes::harness::get_goal).post(routes::harness::mutate_goal),
        )
        .route("/api/harness/presets", get(routes::harness::list_presets))
        .route("/api/harness/guards", get(routes::harness::get_guards))
        .route(
            "/api/harness/schedules",
            get(routes::harness::list_schedules).post(routes::harness::mutate_schedule),
        )
        .route("/api/harness/subagents", get(routes::harness::list_subagents))
        .route(
            "/api/harness/sessions/{session_id}/deliverables",
            get(routes::harness::get_deliverables),
        )
        .route(
            "/api/harness/interactions",
            get(routes::harness::list_interactions),
        )
        .route("/api/harness/feedback", get(routes::harness::list_feedback))
        .route(
            "/api/harness/attachments",
            get(routes::harness::list_attachments),
        )
        .route("/api/harness/identity", get(routes::harness::get_identity))
        .route("/api/harness/settings", get(routes::harness::list_settings))
        .route(
            "/api/harness/sessions/{session_id}/jobs",
            get(routes::harness::list_jobs).post(routes::harness::mutate_job),
        )
        .route(
            "/api/harness/storage/changes",
            get(routes::harness::list_storage_changes),
        )
        .route(
            "/api/harness/subprocess/policy",
            get(routes::harness::get_subprocess_policy),
        )
        .route(
            "/api/harness/auth/sources",
            get(routes::harness::list_auth_sources),
        )
        .route(
            "/api/harness/sessions/{session_id}/approval",
            get(routes::harness::get_approval_state).post(routes::harness::mutate_approval),
        )
        .route(
            "/api/harness/sessions/{session_id}/tokens",
            get(routes::harness::get_token_meter),
        )
        .route(
            "/api/harness/mcp/servers",
            get(routes::harness::list_mcp_servers),
        )
        .route(
            "/api/harness/prompt/assembly",
            get(routes::harness::get_prompt_assembly),
        )
        .route("/api/harness/tools", get(routes::harness::list_tools))
        .route(
            "/api/harness/sandbox/policy",
            get(routes::harness::get_sandbox_policy),
        )
        .route(
            "/api/harness/sessions/{session_id}/permissions",
            get(routes::harness::get_permission_presets)
                .post(routes::harness::set_permission_preset),
        )
        .route(
            "/api/harness/sessions/{session_id}/title",
            get(routes::harness::get_session_title)
                .post(routes::harness::rename_session_title),
        )
        .route(
            "/api/harness/sessions/{session_id}/worktree",
            get(routes::harness::get_session_worktree),
        )
        .route(
            "/api/harness/sessions/{session_id}/cwd",
            get(routes::harness::get_session_cwd).post(routes::harness::set_session_cwd),
        )
        .route(
            "/api/harness/sessions/{session_id}/references",
            get(routes::harness::list_session_references),
        )
        .route(
            "/api/harness/webhooks/validate",
            post(routes::harness::validate_webhook),
        )
        .route(
            "/api/harness/sessions/{session_id}/todos",
            get(routes::harness::get_session_todos).post(routes::harness::replace_session_todos),
        )
        .route(
            "/api/harness/exec-hosts",
            get(routes::harness::list_exec_hosts),
        )
        .route(
            "/api/harness/sessions/{session_id}/questions",
            get(routes::harness::get_session_questions),
        )
        .route(
            "/api/harness/sessions/{session_id}/projections",
            get(routes::harness::get_session_projections),
        )
        .route(
            "/api/harness/sessions/{session_id}/query/events",
            get(routes::harness::query_session_events),
        )
        .route(
            "/api/harness/sessions/{session_id}/telemetry/ledger",
            get(routes::harness::get_session_telemetry_ledger),
        )
        .route(
            "/api/harness/shell/resolve",
            post(routes::harness::resolve_shell_request),
        )
        .route(
            "/api/harness/fs/edit/preview",
            post(routes::harness::preview_fs_edit),
        )
        .route("/api/harness/scopes", get(routes::harness::get_scopes_info))
        .route(
            "/api/harness/sessions/{session_id}/search/fields",
            get(routes::harness::search_session_fields),
        )
        .route(
            "/api/harness/sidebar/tabs",
            get(routes::harness::list_sidebar_tabs),
        )
        .route(
            "/api/harness/stream/assemble",
            post(routes::harness::assemble_stream),
        )
        .route(
            "/api/harness/client/boot-graph",
            get(routes::harness::get_client_boot_graph),
        )
        .route(
            "/api/harness/client/resources",
            get(routes::harness::get_client_resources),
        )
        .route(
            "/api/harness/extensions",
            get(routes::harness::list_extensions),
        )
        // Wave 20: boot, account, typert, otel, lsp, ssh, ptc_runtime
        .route("/api/harness/boot/status", get(routes::harness::get_boot_status))
        .route("/api/harness/account/status", get(routes::harness::get_account_status))
        .route("/api/harness/typert/status", get(routes::harness::get_typert_status))
        .route("/api/harness/otel/status", get(routes::harness::get_otel_status))
        .route("/api/harness/lsp/providers", get(routes::harness::list_lsp_providers))
        .route("/api/harness/ssh/validate", post(routes::harness::validate_ssh))
        .route("/api/harness/ptc/resolve", post(routes::harness::resolve_ptc))
        // Wave 21: forge, im, liveshare, terminal, web, web_client, web_server, claude_code_mods
        .route("/api/harness/forge/providers", get(routes::harness::list_forge_providers))
        .route("/api/harness/im/status", get(routes::harness::get_im_status))
        .route("/api/harness/liveshare/policy", get(routes::harness::get_liveshare_policy))
        .route("/api/harness/terminal/sessions", get(routes::harness::list_harness_terminal_sessions))
        .route("/api/harness/web/providers", get(routes::harness::list_web_providers))
        .route("/api/harness/web-client/read-state", get(routes::harness::get_web_client_read_state))
        .route("/api/harness/web-server/validate-host", post(routes::harness::validate_web_server_host))
        .route("/api/harness/claude-code-mods", get(routes::harness::get_claude_code_mods))
        // Wave 22: browser_use, computer_use, office_kit, read_aloud, shared_texture, translation, voice_input
        .route("/api/harness/browser-use/status", get(routes::harness::get_browser_use_status))
        .route("/api/harness/computer-use/status", get(routes::harness::get_computer_use_status))
        .route("/api/harness/office-kit/status", get(routes::harness::get_office_kit_status))
        .route("/api/harness/read-aloud/plan", post(routes::harness::plan_read_aloud))
        .route("/api/harness/shared-texture/status", get(routes::harness::get_shared_texture_status))
        .route("/api/harness/translation/resolve", post(routes::harness::resolve_translation_request))
        .route("/api/harness/voice-input/providers", get(routes::harness::list_voice_input_providers))
        // Live external I/O adapters (SSH, LSP stdio, OTel HTTP, TTS/STT, SSRF-hardened web fetch)
        .route("/api/harness/adapters/ssh/probe", post(routes::harness::adapter_ssh_probe))
        .route("/api/harness/adapters/lsp/probe", post(routes::harness::adapter_lsp_probe))
        .route("/api/harness/adapters/otel/export", post(routes::harness::adapter_otel_export))
        .route("/api/harness/adapters/speech/status", get(routes::harness::adapter_speech_status))
        .route("/api/harness/adapters/speech/tts", post(routes::harness::adapter_speech_tts))
        .route("/api/harness/adapters/web/fetch", post(routes::harness::adapter_web_fetch))
        .route("/api/harness/events", get(routes::harness::events))
        // The batch form of /v1/records: one result per item, its own
        // (smaller) body cap and per-tenant limiter.
        .route(
            "/v1/records/batch",
            post(routes::records::post_batch)
                .layer(DefaultBodyLimit::max(routes::records::BATCH_MAX_BODY_BYTES)),
        )
        // Evidence Plane (EU AI Act Art. 6(3), 12, 14, 18, Annex IV 2(f)/2(g)).
        .route(
            "/v1/evidence/systems",
            get(routes::evidence::list_systems).post(routes::evidence::upsert_system),
        )
        .route(
            "/v1/evidence/systems/{id}",
            get(routes::evidence::get_system),
        )
        .route(
            "/v1/evidence/systems/{id}/assessment",
            post(routes::evidence::post_assessment),
        )
        .route("/v1/evidence/events", post(routes::evidence::post_event))
        .route(
            "/v1/evidence/events/batch",
            post(routes::evidence::post_events_batch),
        )
        .route(
            "/v1/evidence/correlations/{correlation_id}",
            get(routes::evidence::get_correlation),
        )
        .route(
            "/v1/evidence/oversight/interrupts",
            post(routes::evidence::create_interrupt),
        )
        .route(
            "/v1/evidence/oversight/queue",
            get(routes::evidence::list_oversight_queue),
        )
        .route(
            "/v1/evidence/oversight/{id}/ack",
            post(routes::evidence::ack_oversight),
        )
        .route(
            "/v1/evidence/oversight/{id}/decide",
            post(routes::evidence::decide_oversight),
        )
        .route(
            "/v1/evidence/oversight/resume/{thread_id}",
            post(routes::evidence::resume_thread),
        )
        .route(
            "/v1/evidence/changes",
            get(routes::evidence::list_change_envelopes)
                .post(routes::evidence::post_change_envelope),
        )
        .route(
            "/v1/evidence/tests",
            get(routes::evidence::list_test_reports).post(routes::evidence::post_test_report),
        )
        .route(
            "/v1/evidence/retention",
            get(routes::evidence::get_retention).put(routes::evidence::put_retention),
        )
        .route(
            "/v1/evidence/export/{system_id}",
            post(routes::evidence::export_evidence_pack),
        )
        .route(
            "/v1/evidence/metrics",
            get(routes::evidence::get_evidence_metrics),
        )
        .route(resilience::MODEL_ROUTE, post(routes::chat::handler))
        .route("/v1/mcp", post(routes::mcp::handler))
        .layer(middleware::from_fn(policy::guard))
        .layer(middleware::from_fn_with_state(state.clone(), session_auth))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            middleware_auth::auth_middleware,
        ));

    #[cfg(feature = "a2a")]
    let a2a_router = {
        let base_url = format!(
            "http://{}:{}",
            state.config.gateway.host, state.config.gateway.port
        );
        nexus_a2a::agent_card_router_for(&base_url, env!("CARGO_PKG_VERSION"))
    };

    #[cfg(feature = "a2a")]
    let a2a_protected = {
        let registry = routes::a2a::registry_for(state.clone());
        Router::new()
            .route("/a2a/jsonrpc", post(routes::a2a::jsonrpc_handler))
            .route(
                "/a2a/rest/{*path}",
                axum::routing::any(routes::a2a::rest_handler),
            )
            .with_state(registry)
            .layer(middleware::from_fn(policy::guard))
            .layer(middleware::from_fn_with_state(state.clone(), session_auth))
            .layer(middleware::from_fn_with_state(
                state.clone(),
                middleware_auth::auth_middleware,
            ))
    };

    let router = Router::new()
        // Public plane: no credential.
        .route("/", get(routes::ui::root_redirect))
        .route("/ui", get(routes::ui::index_handler))
        .route("/ui/", get(routes::ui::index_handler))
        .route("/ui/{*path}", get(routes::ui::asset_handler))
        .route("/fonts/{*path}", get(routes::ui::font_handler))
        .route("/brand/{*path}", get(routes::ui::brand_handler))
        .route("/assets/{*path}", get(routes::ui::assets_handler))
        .route("/health", get(routes::health::handler))
        .route("/readyz", get(routes::ready::readyz))
        .route("/v1/auth/register", post(routes::authn::register))
        .route("/v1/auth/login", post(routes::authn::login))
        // The public verifier: no account, no tenant state, its own body cap.
        .route(
            "/v1/verify",
            post(routes::verify::post_verify)
                .layer(DefaultBodyLimit::max(routes::verify::VERIFY_MAX_BODY_BYTES)),
        )
        .merge(protected)
        .layer(cors)
        .layer(
            TraceLayer::new_for_http().make_span_with(|req: &axum::http::Request<_>| {
                let request_id = req
                    .headers()
                    .get("x-request-id")
                    .and_then(|v| v.to_str().ok())
                    .filter(|v| !v.is_empty() && v.len() <= 128 && v.is_ascii())
                    .map(str::to_owned)
                    .unwrap_or_else(|| {
                        let mut bytes = [0u8; 16];
                        let _ = getrandom::fill(&mut bytes);
                        nexus_acp::encode_hex(&bytes)
                    });
                tracing::info_span!(
                    "http.request",
                    method = %req.method(),
                    path = %req.uri().path(),
                    request_id = %request_id,
                    tenant_id = tracing::field::Empty,
                    receipt_id = tracing::field::Empty,
                    tree_size = tracing::field::Empty,
                    origin = tracing::field::Empty,
                )
            }),
        )
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(state.config.gateway.request_timeout_secs),
        ))
        .layer(RequestBodyLimitLayer::new(MAX_REQUEST_BODY_BYTES))
        .with_state(state);

    #[cfg(feature = "a2a")]
    let router = router.merge(a2a_router).merge(a2a_protected);

    router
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
