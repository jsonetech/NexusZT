//! Integration tests for the assembled gateway router.

use std::sync::Arc;

use async_trait::async_trait;
use axum::{
    body::{to_bytes, Body},
    http::{header::AUTHORIZATION, Request, StatusCode},
};
use nexus_agent::NexusAgent;
use nexus_core::config::{AgentConfig, Config};
use nexus_durable::{AgentscopeDurableBackend, DurableBackend, DurableResult, StepFn};
use nexus_gateway::{build_app, build_router, AppState};
use nexus_secrets::StaticSecretProvider;
use serde_json::{json, Value};
use strands::testing::MockModel;
use tower::ServiceExt;

/// A durable backend that runs the step body directly, with no network or disk.
struct FakeDurable;

#[async_trait]
impl DurableBackend for FakeDurable {
    async fn run_step(&self, _name: &str, payload: Value, step: StepFn) -> DurableResult<Value> {
        step(payload).await
    }
}

/// A durable backend that replays one fixed, stale record for every step, like
/// a ledger whose identity ignores the payload.
struct StaleDurable;

#[async_trait]
impl DurableBackend for StaleDurable {
    async fn run_step(&self, _name: &str, _payload: Value, _step: StepFn) -> DurableResult<Value> {
        Ok(json!({ "id": "chatcmpl-stale", "reply": "stale reply" }))
    }
}

fn test_state(token: &str) -> AppState {
    let mut config = Config::default();
    config.gateway.token = token.to_owned();
    AppState::new(config)
}

fn request(method: &str, uri: &str, token: Option<&str>) -> Request<Body> {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        builder = builder.header(AUTHORIZATION, format!("Bearer {token}"));
    }
    builder
        .body(Body::empty())
        .expect("test request should build")
}

fn json_request(method: &str, uri: &str, token: &str, body: Value) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header(AUTHORIZATION, format!("Bearer {token}"))
        .header(axum::http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .expect("test request should build")
}

async fn json_body(response: axum::response::Response) -> Value {
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body should be readable");
    serde_json::from_slice(&bytes).expect("body should be JSON")
}

#[tokio::test]
async fn protected_routes_require_authentication() {
    let response = build_router(test_state("secret"))
        .oneshot(request("GET", "/ready", None))
        .await
        .expect("router should respond");

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn protected_routes_reject_wrong_token() {
    let response = build_router(test_state("secret"))
        .oneshot(request("GET", "/admin/arbiter", Some("wrong")))
        .await
        .expect("router should respond");

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn health_is_public_liveness_probe() {
    let response = build_router(test_state("secret"))
        .oneshot(request("GET", "/health", None))
        .await
        .expect("router should respond");

    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert_eq!(body["status"], "ok");
    // The version of the build (`[workspace.package] version`), not a number typed into the handler.
    assert_eq!(body["version"], env!("CARGO_PKG_VERSION"));
}

#[tokio::test]
async fn ready_is_unavailable_without_required_subsystems() {
    // No durable backend is wired, so the gateway must report not-ready with 503.
    let response = build_router(test_state("secret"))
        .oneshot(request("GET", "/ready", Some("secret")))
        .await
        .expect("router should respond");

    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    let body = json_body(response).await;
    assert_eq!(body["ready"], false);
    assert_eq!(body["durable"], "absent");
}

#[tokio::test]
async fn ready_is_ok_with_crypto_and_durable() {
    // Install the process-wide crypto provider (idempotent across tests).
    let _ = nexus_crypto::install_crypto_provider(false);

    let mut config = Config::default();
    config.gateway.token = "secret".to_owned();
    let state = AppState::new(config).with_durable(Arc::new(FakeDurable));

    let response = build_router(state)
        .oneshot(request("GET", "/ready", Some("secret")))
        .await
        .expect("router should respond");

    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert_eq!(body["ready"], true);
    assert_eq!(body["crypto"], "ready");
    assert_eq!(body["durable"], "ready");
}

#[tokio::test]
async fn chat_invokes_agent_and_records_durable_step() {
    let mut config = Config::default();
    config.gateway.token = "secret".to_owned();

    let secrets: Arc<dyn nexus_secrets::SecretProvider> = Arc::new(StaticSecretProvider::new(
        b"cookies".to_vec(),
        "token",
        b"audit",
    ));
    let agent = Arc::new(
        NexusAgent::new(
            &AgentConfig::default(),
            Arc::clone(&secrets),
            MockModel::from_turns(["Hello from gateway"]),
        )
        .expect("agent should build"),
    );
    let state = AppState::new(config)
        .with_durable(Arc::new(FakeDurable))
        .with_agent(
            Arc::clone(&agent),
            AgentConfig::default(),
            "mock".to_owned(),
            secrets,
        );
    state
        .session_agents
        .try_lock()
        .expect("fresh state")
        .insert("user-1".to_owned(), agent);

    let response = build_router(state)
        .oneshot(json_request(
            "POST",
            "/v1/chat/completions",
            "secret",
            json!({ "user_id": "user-1", "prompt": "hi" }),
        ))
        .await
        .expect("router should respond");

    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert_eq!(body["reply"], "Hello from gateway");
}

/// Build a state with an in-process agent that answers with `turns` in order.
fn agent_state(turns: [&'static str; 2], durable: Arc<dyn DurableBackend>) -> AppState {
    let mut config = Config::default();
    config.gateway.token = "secret".to_owned();
    agent_state_with(config, turns, durable)
}

/// Like [`agent_state`], for a caller-supplied configuration.
fn agent_state_with(
    config: Config,
    turns: [&'static str; 2],
    durable: Arc<dyn DurableBackend>,
) -> AppState {
    let secrets: Arc<dyn nexus_secrets::SecretProvider> = Arc::new(StaticSecretProvider::new(
        b"cookies".to_vec(),
        "token",
        b"audit",
    ));
    let agent = Arc::new(
        NexusAgent::new(
            &AgentConfig::default(),
            Arc::clone(&secrets),
            MockModel::from_turns(turns),
        )
        .expect("agent should build"),
    );
    let state = AppState::new(config).with_durable(durable).with_agent(
        Arc::clone(&agent),
        AgentConfig::default(),
        "mock".to_owned(),
        secrets,
    );
    {
        let mut sessions = state.session_agents.try_lock().expect("fresh state");
        for user in ["user-1", "default", "alice", "bob", "carol"] {
            sessions.insert(user.to_owned(), Arc::clone(&agent));
        }
    }
    state
}

#[tokio::test]
async fn chat_with_the_real_ledger_returns_each_requests_own_reply() {
    // Regression: the ledger identity used to come from the step name alone, so
    // every chat request after the first was answered with the first reply.
    let ledger = AgentscopeDurableBackend::in_memory().expect("in-memory ledger");
    let router = build_router(agent_state(["reply one", "reply two"], Arc::new(ledger)));
    let ask = || {
        json_request(
            "POST",
            "/v1/chat/completions",
            "secret",
            json!({ "user_id": "user-1", "prompt": "the very same prompt" }),
        )
    };

    let first = router.clone().oneshot(ask()).await.expect("first");
    assert_eq!(first.status(), StatusCode::OK);
    let first = json_body(first).await;
    let second = router.oneshot(ask()).await.expect("second");
    assert_eq!(second.status(), StatusCode::OK);
    let second = json_body(second).await;

    assert_eq!(first["reply"], "reply one");
    assert_eq!(second["reply"], "reply two");
    assert_ne!(first["id"], second["id"], "completion ids are unique");
}

#[tokio::test]
async fn chat_never_returns_a_stale_durable_record() {
    // Even if the ledger replays a record that belongs to another request, the
    // handler serves the reply it just produced.
    let router = build_router(agent_state(
        ["fresh reply", "unused"],
        Arc::new(StaleDurable),
    ));
    let response = router
        .oneshot(json_request(
            "POST",
            "/v1/chat/completions",
            "secret",
            json!({ "user_id": "user-1", "prompt": "hello" }),
        ))
        .await
        .expect("router should respond");

    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert_eq!(body["reply"], "fresh reply");
    assert_ne!(body["id"], "chatcmpl-stale");
}

/// A configuration where every user may use `max_tokens` per hour.
fn budget_config(max_tokens: u64) -> Config {
    let mut config = Config::default();
    config.gateway.token = "secret".to_owned();
    config.budget.max_tokens_per_user = max_tokens;
    config.budget.window_secs = 3600;
    config
}

fn chat_as(user: &str, prompt: &str) -> Request<Body> {
    json_request(
        "POST",
        "/v1/chat/completions",
        "secret",
        json!({ "user_id": user, "prompt": prompt }),
    )
}

#[tokio::test]
async fn an_exhausted_budget_is_a_429_with_retry_after() {
    // 40 characters are 10 estimated prompt tokens; the 2-character reply adds 1.
    let prompt = "x".repeat(40);
    let state = agent_state_with(budget_config(12), ["ok", "unused"], Arc::new(FakeDurable));
    let budget = Arc::clone(&state.budget);
    let router = build_router(state);

    let first = router
        .clone()
        .oneshot(chat_as("alice", &prompt))
        .await
        .expect("first response");
    assert_eq!(first.status(), StatusCode::OK);
    assert_eq!(
        budget.remaining("alice"),
        1,
        "10 prompt + 1 reply tokens charged out of 12"
    );

    let second = router
        .clone()
        .oneshot(chat_as("alice", &prompt))
        .await
        .expect("second response");
    assert_eq!(second.status(), StatusCode::TOO_MANY_REQUESTS);
    let retry_after = second
        .headers()
        .get("retry-after")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u64>().ok())
        .expect("a numeric Retry-After header");
    assert!((1..=3600).contains(&retry_after));
    assert_eq!(json_body(second).await["error"], "budget_exceeded");

    // The refusal charged nothing, and another user has their own allowance.
    assert_eq!(budget.remaining("alice"), 1);
    let bob = router
        .oneshot(chat_as("bob", &prompt))
        .await
        .expect("bob's response");
    assert_eq!(bob.status(), StatusCode::OK);
}

#[tokio::test]
async fn the_ceiling_over_all_users_stops_a_caller_who_keeps_changing_its_name() {
    // Each request is 10 prompt tokens + 1 reply token. Everybody has a large personal
    // allowance, but all users together may use 22 tokens: two requests.
    let prompt = "x".repeat(40);
    let mut config = budget_config(1_000_000);
    config.budget.max_tokens_total = 22;
    let router = build_router(agent_state_with(
        config,
        ["ok", "ok"],
        Arc::new(FakeDurable),
    ));

    for user in ["alice", "bob"] {
        let response = router
            .clone()
            .oneshot(chat_as(user, &prompt))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK, "{user}");
    }

    let refused = router
        .oneshot(chat_as("carol", &prompt))
        .await
        .expect("carol's response");
    assert_eq!(refused.status(), StatusCode::TOO_MANY_REQUESTS);
    let retry_after = refused
        .headers()
        .get("retry-after")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u64>().ok())
        .expect("a numeric Retry-After header");
    assert!((1..=3600).contains(&retry_after));
    let body = json_body(refused).await;
    assert_eq!(body["error"], "budget_exceeded");
    let message = body["message"].as_str().expect("a message");
    assert!(
        !message.chars().any(|c| c.is_ascii_digit()),
        "the body must not tell carol what the others used: {message}"
    );
}

#[tokio::test]
async fn a_user_name_that_could_change_what_an_id_names_is_a_400() {
    let state = agent_state_with(
        budget_config(1_000),
        ["ok", "unused"],
        Arc::new(FakeDurable),
    );
    let budget = Arc::clone(&state.budget);
    let router = build_router(state);

    for user in ["../admin", "a/b", "a\\b", "..", "a\nb"] {
        let response = router
            .clone()
            .oneshot(chat_as(user, "hello"))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{user:?}");
        assert_eq!(json_body(response).await["error"], "invalid_request");
    }
    assert_eq!(budget.remaining("default"), 1_000, "nothing was charged");

    // A blank name is the same as none: the request is served as "default".
    let blank = router
        .oneshot(chat_as("", "hello"))
        .await
        .expect("response");
    assert_eq!(blank.status(), StatusCode::OK);
}

#[tokio::test]
async fn a_failed_request_does_not_consume_budget() {
    // No agent is wired, so the model call fails with a 503.
    let state = AppState::new(budget_config(1_000)).with_durable(Arc::new(FakeDurable));
    let budget = Arc::clone(&state.budget);

    let response = build_router(state)
        .oneshot(chat_as("alice", "a question that cannot be answered"))
        .await
        .expect("router should respond");

    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        budget.remaining("alice"),
        1_000,
        "the reservation was refunded"
    );
}

#[tokio::test]
async fn a_cache_hit_does_not_consume_budget() {
    let config = budget_config(1_000);
    let cache = Arc::new(
        nexus_gateway::response_cache::ResponseCache::open_in_memory(&config.cache)
            .expect("in-memory cache"),
    );
    // An earlier upstream reply: agent replies are now cached per-user (keyed by
    // user_id + requested model + conversation). The entry is put there directly
    // under the same scope the handler will look up: "alice#default".
    cache.insert("alice#default", "a question worth caching", "cached reply");
    let state = agent_state_with(config, ["unused", "unused"], Arc::new(FakeDurable))
        .with_response_cache(cache);
    let budget = Arc::clone(&state.budget);

    let response = build_router(state)
        .oneshot(chat_as("alice", "a question worth caching"))
        .await
        .expect("response");

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get("x-cache")
            .and_then(|value| value.to_str().ok()),
        Some("HIT-EXACT")
    );
    assert_eq!(json_body(response).await["reply"], "cached reply");
    assert_eq!(budget.remaining("alice"), 1_000, "a cache hit is free");
}

#[tokio::test]
async fn an_agent_reply_is_never_handed_to_another_user_through_the_cache() {
    let config = budget_config(1_000);
    let cache = Arc::new(
        nexus_gateway::response_cache::ResponseCache::open_in_memory(&config.cache)
            .expect("in-memory cache"),
    );
    let state = agent_state_with(
        config,
        ["alice's reply", "bob's reply"],
        Arc::new(FakeDurable),
    )
    .with_response_cache(Arc::clone(&cache));
    let router = build_router(state);
    let ask = |user: &'static str| {
        let router = router.clone();
        async move {
            let response = router
                .oneshot(chat_as(user, "what is the state of my session?"))
                .await
                .expect("response");
            assert_eq!(response.status(), StatusCode::OK, "{user}");
            let x_cache = response
                .headers()
                .get("x-cache")
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned);
            (x_cache, json_body(response).await)
        }
    };

    let (alice_cache, alice) = ask("alice").await;
    assert_eq!(alice_cache.as_deref(), Some("MISS"));
    assert_eq!(alice["reply"], "alice's reply");
    assert!(
        !cache.is_empty(),
        "an agent reply IS stored, keyed per-user"
    );

    let (bob_cache, bob) = ask("bob").await;
    assert_eq!(
        bob_cache.as_deref(),
        Some("MISS"),
        "bob is not served from alice's entry"
    );
    assert_eq!(bob["reply"], "bob's reply");
}

#[tokio::test]
async fn chat_without_agent_is_typed_unavailable() {
    // No agent wired: the endpoint must return a typed 503, never panic.
    let state = test_state("secret").with_durable(Arc::new(FakeDurable));
    let response = build_router(state)
        .oneshot(json_request(
            "POST",
            "/v1/chat/completions",
            "secret",
            json!({ "user_id": "user-1", "prompt": "hi" }),
        ))
        .await
        .expect("router should respond");

    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    let body = json_body(response).await;
    assert_eq!(body["error"], "agent_unavailable");
}

#[tokio::test]
async fn acp_hub_lists_agents_and_models_without_capture() {
    let router = build_router(test_state("secret"));

    let hub_res = router
        .clone()
        .oneshot(request("GET", "/admin/acp-hub/agents", Some("secret")))
        .await
        .expect("acp hub responds");
    assert_eq!(hub_res.status(), StatusCode::OK);
    let hub_json = json_body(hub_res).await;
    let agents = hub_json["agents"].as_array().expect("agents array");
    assert!(agents.len() >= 40);
    assert!(agents
        .iter()
        .any(|a| a["id"] == "junie" && a["section"] == "featured"));
    assert!(agents
        .iter()
        .any(|a| a["id"] == "claude" && a["enabled"] == true));

    let models_res = router
        .oneshot(request("GET", "/v1/models", Some("secret")))
        .await
        .expect("models responds");
    assert_eq!(models_res.status(), StatusCode::OK);
    let models_json = json_body(models_res).await;
    let ids: Vec<&str> = models_json["data"]
        .as_array()
        .expect("data array")
        .iter()
        .filter_map(|m| m["id"].as_str())
        .collect();
    // ACP agents run in the editor; a chat request cannot reach them, so they are
    // not offered as models (the Hub lists them above).
    assert!(
        ids.iter().all(|id| !id.starts_with("acp/")),
        "no ACP agent is a chat model: {ids:?}"
    );
}

#[tokio::test]
async fn acp_hub_requires_authentication() {
    let response = build_router(test_state("secret"))
        .oneshot(request("GET", "/admin/acp-hub/agents", None))
        .await
        .expect("router should respond");

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn resilient_app_passes_health_through_the_resilience_stack() {
    // `build_app` wraps the router with the tower-resilience circuit breaker and
    // time limiter. The adapter must preserve normal responses and auth.
    let app = build_app(test_state("secret")).expect("resilient app should build");

    let ok = app
        .clone()
        .oneshot(request("GET", "/health", None))
        .await
        .expect("service should respond");
    assert_eq!(ok.status(), StatusCode::OK);

    let unauthorized = app
        .oneshot(request("GET", "/admin/arbiter", None))
        .await
        .expect("service should respond");
    assert_eq!(unauthorized.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn cors_preflight_of_a_foreign_origin_is_refused_by_default() {
    let req = Request::builder()
        .method("OPTIONS")
        .uri("/admin/arbiter")
        .header("Origin", "chrome-extension://abcdefghijklmnop")
        .header("Access-Control-Request-Method", "GET")
        .header(
            "Access-Control-Request-Headers",
            "authorization,content-type",
        )
        .body(Body::empty())
        .expect("request should build");

    let response = build_router(test_state("secret"))
        .oneshot(req)
        .await
        .expect("router should respond");

    assert!(
        !response
            .headers()
            .contains_key("access-control-allow-origin"),
        "an empty allowlist admits no origin"
    );
}

#[tokio::test]
async fn cors_preflight_allows_a_configured_origin() {
    const ORIGIN: &str = "chrome-extension://abcdefghijklmnop";
    let mut config = Config::default();
    config.gateway.token = "secret".to_owned();
    config.gateway.cors_allowed_origins = vec![ORIGIN.to_owned()];
    let req = Request::builder()
        .method("OPTIONS")
        .uri("/admin/arbiter")
        .header("Origin", ORIGIN)
        .header("Access-Control-Request-Method", "GET")
        .header(
            "Access-Control-Request-Headers",
            "authorization,content-type",
        )
        .body(Body::empty())
        .expect("request should build");

    let response = build_router(AppState::new(config))
        .oneshot(req)
        .await
        .expect("router should respond");

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get("access-control-allow-origin")
            .and_then(|value| value.to_str().ok()),
        Some(ORIGIN)
    );
}

#[tokio::test]
async fn cors_preflight_of_an_unlisted_origin_is_refused_with_an_allowlist() {
    let mut config = Config::default();
    config.gateway.token = "secret".to_owned();
    config.gateway.cors_allowed_origins = vec!["https://console.example".to_owned()];
    let req = Request::builder()
        .method("OPTIONS")
        .uri("/admin/arbiter")
        .header("Origin", "https://evil.example")
        .header("Access-Control-Request-Method", "GET")
        .body(Body::empty())
        .expect("request should build");

    let response = build_router(AppState::new(config))
        .oneshot(req)
        .await
        .expect("router should respond");

    assert!(
        !response
            .headers()
            .contains_key("access-control-allow-origin"),
        "only the listed origin is admitted"
    );
}

#[tokio::test]
async fn arbiter_preview_converts_uniform_json_to_toon() {
    let rows: Vec<Value> = (1..=60)
        .map(|i| serde_json::json!({"id": i, "name": format!("user_{i}"), "role": "engineer", "department": "platform"}))
        .collect();
    let payload = serde_json::json!({
        "input": serde_json::to_string(&rows).expect("rows serialize")
    });
    let req = Request::builder()
        .method("POST")
        .uri("/admin/arbiter/preview")
        .header("Authorization", "Bearer secret")
        .header("Content-Type", "application/json")
        .body(Body::from(payload.to_string()))
        .expect("request should build");

    let response = build_router(test_state("secret"))
        .oneshot(req)
        .await
        .expect("router should respond");

    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert_eq!(body["format"], "json");
    assert_eq!(body["converted"], true);
    assert!(body["tokens_saved"].as_u64().unwrap_or(0) > 0);
}

#[tokio::test]
async fn ui_index_and_assets_are_public() {
    let router = build_router(test_state("secret"));

    let html_res = router
        .clone()
        .oneshot(
            Request::builder()
                .uri("/ui/")
                .body(Body::empty())
                .expect("request should build"),
        )
        .await
        .expect("router should respond");
    assert_eq!(html_res.status(), StatusCode::OK);

    let css_res = router
        .oneshot(
            Request::builder()
                .uri("/ui/styles.css")
                .body(Body::empty())
                .expect("request should build"),
        )
        .await
        .expect("router should respond");
    assert_eq!(css_res.status(), StatusCode::OK);
}

/// Every file embedded in the binary is served as it is on disk, with the content type the browser
/// needs and the headers that keep the dashboard from being framed or sniffed.
#[tokio::test]
async fn ui_files_are_served_unchanged_with_security_headers() {
    let ui_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ui");
    // (request path, file under ui/, content type). One row per route of routes/ui.rs.
    let files = [
        ("/ui/", "index.html", "text/html; charset=utf-8"),
        ("/ui", "index.html", "text/html; charset=utf-8"),
        ("/ui/index.html", "index.html", "text/html; charset=utf-8"),
        ("/ui/styles.css", "styles.css", "text/css; charset=utf-8"),
        (
            "/ui/app.js",
            "app.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/api.js",
            "api.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/wasm_bridge.js",
            "wasm_bridge.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/manifest.webmanifest",
            "manifest.webmanifest",
            "application/manifest+json; charset=utf-8",
        ),
        (
            "/ui/wasm/nexus_context_wasm.wasm",
            "wasm/nexus_context_wasm.wasm",
            "application/wasm",
        ),
        (
            "/ui/wasm/nexus_verify_wasm.wasm",
            "wasm/nexus_verify_wasm.wasm",
            "application/wasm",
        ),
        (
            "/ui/app/core/design-system/tokens/material-tokens.css",
            "app/core/design-system/tokens/material-tokens.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/app/core/design-system/tokens/material-tokens.v5.css",
            "app/core/design-system/tokens/material-tokens.v5.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/app/core/design-system/tokens/material-tokens.v6.css",
            "app/core/design-system/tokens/material-tokens.v6.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/app/core/design-system/tokens/material-tokens.v7.css",
            "app/core/design-system/tokens/material-tokens.v7.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/app/core/design-system/tokens/console-shell.css",
            "app/core/design-system/tokens/console-shell.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/app/core/design-system/styles/hardware-shells.css",
            "app/core/design-system/styles/hardware-shells.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/app/core/design-system/widgets/widget-chrome.css",
            "app/core/design-system/widgets/widget-chrome.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/app/core/design-system/widgets/workbench-layout.css",
            "app/core/design-system/widgets/workbench-layout.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/app/core/design-system/materials/materials-pack.css",
            "app/core/design-system/materials/materials-pack.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/design/layers.css",
            "design/layers.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/design/tokens.ref.css",
            "design/tokens.ref.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/design/tokens.sys.css",
            "design/tokens.sys.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/design/base.css",
            "design/base.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/design/layout.css",
            "design/layout.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/design/components.css",
            "design/components.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/design/seal.css",
            "design/seal.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/design/print.css",
            "design/print.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/design/components/button.css",
            "design/components/button.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/design/components/field.css",
            "design/components/field.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/design/components/segmented.css",
            "design/components/segmented.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/design/components/badge.css",
            "design/components/badge.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/design/components/panel.css",
            "design/components/panel.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/design/components/table.css",
            "design/components/table.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/design/components/nav.css",
            "design/components/nav.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/design/components/palette.css",
            "design/components/palette.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/design/components/dialog.css",
            "design/components/dialog.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/design/components/toast.css",
            "design/components/toast.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/design/components/feedback.css",
            "design/components/feedback.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/design/components/stat.css",
            "design/components/stat.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/design/components/hash.css",
            "design/components/hash.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/design/components/steps.css",
            "design/components/steps.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/design/components/gridcard.css",
            "design/components/gridcard.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/design/components/today.css",
            "design/components/today.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/design/components/registrar.css",
            "design/components/registrar.css",
            "text/css; charset=utf-8",
        ),
        (
            "/ui/design/icons.js",
            "design/icons.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/design/seal.js",
            "design/seal.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/design/chain.js",
            "design/chain.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/design/format.js",
            "design/format.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/grid/breakpoints.js",
            "grid/breakpoints.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/grid/drag-resize.js",
            "grid/drag-resize.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/grid/geometry.js",
            "grid/geometry.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/grid/grid-engine.js",
            "grid/grid-engine.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/layout/home.js",
            "layout/home.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/layout/persistence.js",
            "layout/persistence.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/layout/registry.js",
            "layout/registry.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/layout/resolver.js",
            "layout/resolver.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/layout/today.js",
            "layout/today.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/layout/history.js",
            "layout/history.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/layout/integrations.js",
            "layout/integrations.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/layout/auditor.js",
            "layout/auditor.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/layout/verify.js",
            "layout/verify.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/layout/registrar.js",
            "layout/registrar.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/layout/validator.js",
            "layout/validator.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/shell/app-shell.js",
            "shell/app-shell.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/shell/command-palette.js",
            "shell/command-palette.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/shell/error-boundary.js",
            "shell/error-boundary.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/shell/notifications.js",
            "shell/notifications.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/shell/vocabulary.js",
            "shell/vocabulary.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/admin.users/render.js",
            "widgets/admin.users/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/anchor.status/render.js",
            "widgets/anchor.status/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/artex.assets/render.js",
            "widgets/artex.assets/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/artex.capabilities/render.js",
            "widgets/artex.capabilities/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/artex.findings/render.js",
            "widgets/artex.findings/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/artex.goals/render.js",
            "widgets/artex.goals/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/artex.intercept/render.js",
            "widgets/artex.intercept/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/artex.lessons/render.js",
            "widgets/artex.lessons/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/agent.chat/commands.js",
            "widgets/agent.chat/commands.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/agent.chat/render.js",
            "widgets/agent.chat/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/aiguard.scan/render.js",
            "widgets/aiguard.scan/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/scope.scans/render.js",
            "widgets/scope.scans/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/harness.inspector/render.js",
            "widgets/harness.inspector/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/system.terminal/render.js",
            "widgets/system.terminal/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/artex.tasks/render.js",
            "widgets/artex.tasks/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/artex.traffic/render.js",
            "widgets/artex.traffic/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/audit.export/render.js",
            "widgets/audit.export/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/capture.quick/render.js",
            "widgets/capture.quick/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/evidence.annex4/render.js",
            "widgets/evidence.annex4/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/evidence.inventory/render.js",
            "widgets/evidence.inventory/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/evidence.oversight/render.js",
            "widgets/evidence.oversight/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/evidence.timeline/render.js",
            "widgets/evidence.timeline/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/export.button/render.js",
            "widgets/export.button/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/history.table/render.js",
            "widgets/history.table/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/history.table/view.js",
            "widgets/history.table/view.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/history.timeline/render.js",
            "widgets/history.timeline/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/kpi.counter/render.js",
            "widgets/kpi.counter/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/nav.quick/render.js",
            "widgets/nav.quick/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/offline.queue/render.js",
            "widgets/offline.queue/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/profile.summary/render.js",
            "widgets/profile.summary/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/renderers.js",
            "widgets/renderers.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/seal.form/render.js",
            "widgets/seal.form/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/tenant.keys/render.js",
            "widgets/tenant.keys/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/widgets/verify.upload/render.js",
            "widgets/verify.upload/render.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/harness/conversation.js",
            "harness/conversation.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/harness/dock.js",
            "harness/dock.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/harness/palette.js",
            "harness/palette.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/harness/slots.js",
            "harness/slots.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/wizard/home-preview.js",
            "wizard/home-preview.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/wizard/profile-mapping.js",
            "wizard/profile-mapping.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/ui/wizard/profile-wizard.js",
            "wizard/profile-wizard.js",
            "application/javascript; charset=utf-8",
        ),
        (
            "/fonts/geist-latin.woff2",
            "fonts/geist-latin.woff2",
            "font/woff2",
        ),
        (
            "/fonts/jetbrains-mono-latin.woff2",
            "fonts/jetbrains-mono-latin.woff2",
            "font/woff2",
        ),
        (
            "/fonts/orbitron-latin.woff2",
            "fonts/orbitron-latin.woff2",
            "font/woff2",
        ),
        (
            "/brand/textures/sprite-led-glow.webp",
            "brand/textures/sprite-led-glow.webp",
            "image/webp",
        ),
        (
            "/brand/textures/tex-alutex-135.webp",
            "brand/textures/tex-alutex-135.webp",
            "image/webp",
        ),
        (
            "/brand/textures/tex-carbon-3k.webp",
            "brand/textures/tex-carbon-3k.webp",
            "image/webp",
        ),
        (
            "/brand/textures/tex-platinum-135.webp",
            "brand/textures/tex-platinum-135.webp",
            "image/webp",
        ),
        (
            "/brand/textures/tex-scanlines.webp",
            "brand/textures/tex-scanlines.webp",
            "image/webp",
        ),
        ("/brand/mark.svg", "brand/mark.svg", "image/svg+xml"),
        (
            "/assets/aistudio/edited-photo__63__097f7076.png",
            "assets/aistudio/edited-photo__63__097f7076.png",
            "image/png",
        ),
        (
            "/assets/aistudio/edited-photo__71__66b94315.png",
            "assets/aistudio/edited-photo__71__66b94315.png",
            "image/png",
        ),
        (
            "/assets/aistudio/Pack_de_tornillos_Torx_met_licos_y_placas_de_carbono_e945a4d8.png",
            "assets/aistudio/Pack_de_tornillos_Torx_met_licos_y_placas_de_carbono_e945a4d8.png",
            "image/png",
        ),
        (
            "/assets/aistudio/Tecla_mec_nica_de_fibra_de_carbono_a7a0eea8.png",
            "assets/aistudio/Tecla_mec_nica_de_fibra_de_carbono_a7a0eea8.png",
            "image/png",
        ),
    ];
    let router = build_router(test_state("secret"));

    for (uri, file, content_type) in files {
        let response = router
            .clone()
            .oneshot(
                Request::builder()
                    .uri(uri)
                    .body(Body::empty())
                    .expect("request should build"),
            )
            .await
            .expect("router should respond");
        assert_eq!(response.status(), StatusCode::OK, "{uri}");

        let headers = response.headers();
        assert_eq!(headers["content-type"], content_type, "{uri}");
        assert_eq!(headers["x-content-type-options"], "nosniff", "{uri}");
        assert_eq!(headers["referrer-policy"], "no-referrer", "{uri}");
        let policy = headers["content-security-policy"]
            .to_str()
            .expect("the policy is ASCII");
        assert!(policy.contains("frame-ancestors 'none'"), "{uri}: {policy}");

        let served = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body should be readable");
        let on_disk = std::fs::read(ui_dir.join(file)).expect("the embedded file exists");
        assert_eq!(
            &served[..],
            on_disk.as_slice(),
            "{uri} differs from ui/{file}"
        );
    }
}

/// Relative module specifiers of a JavaScript source: the quoted target of `from`, `import`
/// and `import(...)`, which is every way a browser module graph is linked.
fn js_module_specifiers(source: &str) -> Vec<String> {
    let bytes = source.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let quote = bytes[i];
        if quote == b'"' || quote == b'\'' {
            let start = i + 1;
            let mut end = start;
            while end < bytes.len() && bytes[end] != quote && bytes[end] != b'\n' {
                end += 1;
            }
            if end < bytes.len() && bytes[end] == quote {
                let specifier = &source[start..end];
                let prefix = source[..i].trim_end();
                if specifier.starts_with('.')
                    && (prefix.ends_with("from")
                        || prefix.ends_with("import")
                        || prefix.ends_with("import("))
                {
                    out.push(specifier.to_string());
                }
                i = end + 1;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// `src`/`href` targets of the HTML shell that live under the UI route.
fn html_asset_specifiers(source: &str) -> Vec<String> {
    let mut out = Vec::new();
    for attribute in ["src=", "href="] {
        let mut rest = source;
        while let Some(position) = rest.find(attribute) {
            let after = rest[position + attribute.len()..].trim_start();
            if let Some(quote) = after.chars().next().filter(|c| *c == '"' || *c == '\'') {
                if let Some(end) = after[1..].find(quote) {
                    let target = &after[1..1 + end];
                    if target.starts_with('.') || target.starts_with("/ui/") {
                        out.push(target.to_string());
                    }
                }
            }
            rest = &rest[position + attribute.len()..];
        }
    }
    out
}

fn strip_css_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        match rest[start + 2..].find("*/") {
            Some(end) => rest = &rest[start + 2 + end + 2..],
            None => return out,
        }
    }
    out.push_str(rest);
    out
}

fn css_reference(statement: &str) -> Option<String> {
    if let Some(position) = statement.find("url(") {
        let after = &statement[position + "url(".len()..];
        let end = after.find(')')?;
        return Some(after[..end].trim().trim_matches(['"', '\'']).to_string());
    }
    let start = statement.find(['"', '\''])?;
    let quote = statement[start..].chars().next()?;
    let rest = &statement[start + quote.len_utf8()..];
    let end = rest.find(quote)?;
    Some(rest[..end].to_string())
}

/// `@import` targets of a stylesheet (comments stripped: they may mention an import).
fn css_import_specifiers(source: &str) -> Vec<String> {
    let source = strip_css_comments(source);
    let mut out = Vec::new();
    let mut rest = source.as_str();
    while let Some(position) = rest.find("@import") {
        let statement = &rest[position..];
        match statement.split_once(';') {
            Some((statement, tail)) => {
                if let Some(specifier) = css_reference(statement) {
                    out.push(specifier);
                }
                rest = tail;
            }
            None => {
                if let Some(specifier) = css_reference(statement) {
                    out.push(specifier);
                }
                rest = "";
            }
        }
    }
    out
}

/// Resolve a specifier against the file that references it, as the browser would, and return
/// the path relative to ui/ with forward slashes.
fn resolve_ui_path(from: &str, specifier: &str) -> String {
    if let Some(rooted) = specifier.strip_prefix("/ui/") {
        return rooted.to_string();
    }
    let mut parts: Vec<&str> = from.split('/').collect();
    parts.pop();
    for segment in specifier.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

/// Every file the dashboard loads: ui/index.html and ui/app.js followed through the JS, CSS
/// and HTML references between them.
fn dashboard_asset_graph(ui_dir: &std::path::Path) -> Vec<String> {
    let mut seen = std::collections::BTreeSet::new();
    let mut queue = std::collections::VecDeque::new();
    for root in ["index.html", "app.js"] {
        if seen.insert(root.to_string()) {
            queue.push_back(root.to_string());
        }
    }
    while let Some(rel) = queue.pop_front() {
        let source = std::fs::read_to_string(ui_dir.join(&rel))
            .unwrap_or_else(|error| panic!("ui/{rel} should be readable: {error}"));
        let specifiers = match rel.rsplit('.').next() {
            Some("js") => js_module_specifiers(&source),
            Some("css") => css_import_specifiers(&source),
            Some("html") => html_asset_specifiers(&source),
            _ => Vec::new(),
        };
        for specifier in specifiers {
            let target = resolve_ui_path(&rel, &specifier);
            if seen.insert(target.clone()) {
                queue.push_back(target);
            }
        }
    }
    seen.into_iter().collect()
}

/// The import graph of ui/app.js and ui/index.html is served whole: a module the dashboard
/// imports but the gateway does not serve is a 404 in the browser. The graph is parsed from
/// disk, so a new import fails here until it is embedded in routes/ui.rs.
#[tokio::test]
async fn every_dashboard_module_is_served() {
    let ui_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ui");
    let graph = dashboard_asset_graph(&ui_dir);
    assert!(
        graph.len() > 20,
        "the dashboard graph should be substantial, got {} files",
        graph.len()
    );
    let router = build_router(test_state("secret"));

    for rel in graph {
        let content_type = match rel.rsplit('.').next() {
            Some("js") => "application/javascript; charset=utf-8",
            Some("css") => "text/css; charset=utf-8",
            Some("html") => "text/html; charset=utf-8",
            Some("webmanifest") => "application/manifest+json; charset=utf-8",
            extension => panic!("ui/{rel}: unexpected asset type {extension:?}"),
        };
        let uri = format!("/ui/{rel}");
        let response = router
            .clone()
            .oneshot(
                Request::builder()
                    .uri(&uri)
                    .body(Body::empty())
                    .expect("request should build"),
            )
            .await
            .expect("router should respond");
        assert_eq!(
            response.status(),
            StatusCode::OK,
            "{uri} is loaded by the dashboard but not served"
        );
        assert_eq!(response.headers()["content-type"], content_type, "{uri}");
        let served = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body should be readable");
        let on_disk = std::fs::read(ui_dir.join(&rel)).expect("the graph file exists");
        assert_eq!(
            &served[..],
            on_disk.as_slice(),
            "{uri} differs from ui/{rel}"
        );
    }
}

#[tokio::test]
async fn admin_orchestration_endpoints_return_status() {
    let router = build_router(test_state("secret"));

    for uri in ["/admin/overview", "/admin/network", "/admin/browsers"] {
        let req = Request::builder()
            .uri(uri)
            .header("Authorization", "Bearer secret")
            .body(Body::empty())
            .expect("request should build");
        let res = router.clone().oneshot(req).await.expect("router responds");
        assert_eq!(res.status(), StatusCode::OK, "failed on {uri}");
    }

    let toggle_req = Request::builder()
        .method("POST")
        .uri("/admin/arbiter/toggle")
        .header("Authorization", "Bearer secret")
        .header("Content-Type", "application/json")
        .body(Body::from(r#"{"disabled":true}"#))
        .expect("request should build");
    let toggle_res = router.oneshot(toggle_req).await.expect("router responds");
    assert_eq!(toggle_res.status(), StatusCode::OK);
    let body = json_body(toggle_res).await;
    assert_eq!(body["toon_disabled"], true);
    assert_eq!(body["mode"], "pass_through");
    let policy_hash = body["policyHash"].as_str().expect("policyHash is returned");
    assert_eq!(policy_hash.len(), 64, "policyHash is a SHA-256 hex digest");
    assert!(policy_hash.chars().all(|c| c.is_ascii_hexdigit()));
}

#[tokio::test]
async fn mcp_lists_acp_agents_tool() {
    let router = build_router(test_state("secret"));
    let res = router
        .oneshot(json_request(
            "POST",
            "/v1/mcp",
            "secret",
            json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "tools/call",
                "params": {
                    "name": "nexus_list_acp_agents",
                    "arguments": {}
                }
            }),
        ))
        .await
        .expect("mcp responds");
    assert_eq!(res.status(), StatusCode::OK);
    let body = json_body(res).await;
    assert_eq!(body["result"]["isError"], false);
    let text = body["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("junie"));
    assert!(text.contains("claude"));
}

#[tokio::test]
async fn fallback_chain_rotates_and_response_cache_hits() {
    let mut cfg = Config::default();
    cfg.gateway.token = "secret".to_owned();
    cfg.routing
        .fallback_chains
        .insert("claude-web".to_owned(), vec!["nexus-agent".to_owned()]);

    let cache = Arc::new(
        nexus_gateway::response_cache::ResponseCache::open_in_memory(&cfg.cache)
            .expect("in-memory cache"),
    );
    let secrets: Arc<dyn nexus_secrets::SecretProvider> = Arc::new(StaticSecretProvider::new(
        b"cookies".to_vec(),
        "token",
        b"audit",
    ));
    let agent = Arc::new(
        NexusAgent::new(
            &AgentConfig::default(),
            Arc::clone(&secrets),
            MockModel::from_turns(["fallback agent reply"]),
        )
        .expect("agent should build"),
    );
    let state = AppState::new(cfg)
        .with_durable(Arc::new(FakeDurable))
        .with_agent(
            Arc::clone(&agent),
            AgentConfig::default(),
            "mock".to_owned(),
            secrets,
        )
        .with_response_cache(cache);
    state
        .session_agents
        .try_lock()
        .expect("fresh state")
        .insert("nexus-operator".to_owned(), agent);
    let router = build_router(state);

    // 1. claude-web has no capture -> rotates via fallback_chains["claude-web"] to nexus-agent.
    let req1 = json_request(
        "POST",
        "/v1/chat/completions",
        "secret",
        json!({
            "model": "claude-web",
            "user": "nexus-operator",
            "messages": [{ "role": "user", "content": "Hello fallback!" }]
        }),
    );
    let res1 = router.clone().oneshot(req1).await.expect("res1");
    assert_eq!(res1.status(), StatusCode::OK);
    assert_eq!(
        res1.headers().get("x-cache").and_then(|v| v.to_str().ok()),
        Some("MISS")
    );
    assert_eq!(
        res1.headers()
            .get("x-routed-model")
            .and_then(|v| v.to_str().ok()),
        Some("nexus-agent")
    );
    let body1 = json_body(res1).await;
    assert_eq!(
        body1["choices"][0]["message"]["content"],
        "fallback agent reply"
    );

    // 2. Repeating the same prompt hits ResponseCache (HIT-EXACT).
    let req2 = json_request(
        "POST",
        "/v1/chat/completions",
        "secret",
        json!({
            "model": "claude-web",
            "user": "nexus-operator",
            "messages": [{ "role": "user", "content": "Hello fallback!" }]
        }),
    );
    let res2 = router.oneshot(req2).await.expect("res2");
    assert_eq!(res2.status(), StatusCode::OK);
    assert_eq!(
        res2.headers().get("x-cache").and_then(|v| v.to_str().ok()),
        Some("HIT-EXACT")
    );
}

#[tokio::test]
async fn chat_cache_is_scoped_to_the_whole_conversation() {
    // Two conversations that end with the same user message but differ in the
    // system prompt must not share a cached reply; an identical conversation
    // still hits the cache.
    let mut cfg = Config::default();
    cfg.gateway.token = "secret".to_owned();
    let cache = Arc::new(
        nexus_gateway::response_cache::ResponseCache::open_in_memory(&cfg.cache)
            .expect("in-memory cache"),
    );
    let secrets: Arc<dyn nexus_secrets::SecretProvider> = Arc::new(StaticSecretProvider::new(
        b"cookies".to_vec(),
        "token",
        b"audit",
    ));
    let agent = Arc::new(
        NexusAgent::new(
            &AgentConfig::default(),
            Arc::clone(&secrets),
            MockModel::from_turns(["reply one", "reply two"]),
        )
        .expect("agent should build"),
    );
    let state = AppState::new(cfg)
        .with_durable(Arc::new(FakeDurable))
        .with_agent(
            Arc::clone(&agent),
            AgentConfig::default(),
            "mock".to_owned(),
            secrets,
        )
        .with_response_cache(cache);
    state
        .session_agents
        .try_lock()
        .expect("fresh state")
        .insert("context-user".to_owned(), agent);
    let router = build_router(state);

    let ask = |system: &str| {
        json_request(
            "POST",
            "/v1/chat/completions",
            "secret",
            json!({
                "user": "context-user",
                "messages": [
                    { "role": "system", "content": system },
                    { "role": "user", "content": "continue" }
                ]
            }),
        )
    };
    let cache_header = |res: &axum::response::Response| {
        res.headers()
            .get("x-cache")
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned)
    };

    let first = router
        .clone()
        .oneshot(ask("You are a Rust tutor."))
        .await
        .expect("first response");
    assert_eq!(first.status(), StatusCode::OK);
    assert_eq!(cache_header(&first).as_deref(), Some("MISS"));

    // Same last message, different system prompt: a miss with a fresh reply.
    let second = router
        .clone()
        .oneshot(ask("You are a pirate."))
        .await
        .expect("second response");
    assert_eq!(second.status(), StatusCode::OK);
    assert_eq!(cache_header(&second).as_deref(), Some("MISS"));
    let second_body = json_body(second).await;
    assert_eq!(second_body["reply"], "reply two");

    // Identical conversation: served from the cache.
    let third = router
        .oneshot(ask("You are a pirate."))
        .await
        .expect("third response");
    assert_eq!(third.status(), StatusCode::OK);
    assert_eq!(cache_header(&third).as_deref(), Some("HIT-EXACT"));
}

#[tokio::test]
async fn mcp_endpoint_initialize_list_and_call_tools() {
    let router = build_router(test_state("secret"));

    let init_res = router
        .clone()
        .oneshot(json_request(
            "POST",
            "/v1/mcp",
            "secret",
            json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} }),
        ))
        .await
        .expect("init");
    assert_eq!(init_res.status(), StatusCode::OK);
    let init_json = json_body(init_res).await;
    assert_eq!(
        init_json["result"]["serverInfo"]["name"],
        "nexus-zt-gateway"
    );

    let list_res = router
        .clone()
        .oneshot(json_request(
            "POST",
            "/v1/mcp",
            "secret",
            json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {} }),
        ))
        .await
        .expect("list");
    assert_eq!(list_res.status(), StatusCode::OK);
    let list_json = json_body(list_res).await;
    assert_eq!(
        list_json["result"]["tools"].as_array().map(Vec::len),
        Some(3)
    );

    let call_res = router
        .oneshot(json_request(
            "POST",
            "/v1/mcp",
            "secret",
            json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "tools/call",
                "params": {
                    "name": "nexus_gateway_overview",
                    "arguments": {}
                }
            }),
        ))
        .await
        .expect("call");
    assert_eq!(call_res.status(), StatusCode::OK);
    let call_json = json_body(call_res).await;
    assert_eq!(call_json["result"]["isError"], false);
}

#[tokio::test]
async fn empty_bearer_token_is_rejected() {
    let response = build_router(test_state("secret"))
        .oneshot(request("GET", "/ready", Some("")))
        .await
        .expect("router should respond");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn malformed_authorization_header_is_rejected() {
    let mut builder = Request::builder().method("GET").uri("/ready");
    builder = builder.header(AUTHORIZATION, "NotBearer secret");
    let response = build_router(test_state("secret"))
        .oneshot(builder.body(Body::empty()).expect("request should build"))
        .await
        .expect("router should respond");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn valid_token_on_unknown_route_is_not_found_not_authorized() {
    // `policy::guard` is deny-by-default: an unmatched path has no `MatchedPath`
    // entry, so it fails closed with 403 instead of leaking route existence.
    let response = build_router(test_state("secret"))
        .oneshot(request("GET", "/v1/nonexistent", Some("secret")))
        .await
        .expect("router should respond");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}
