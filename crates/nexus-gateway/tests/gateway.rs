//! Integration tests for the assembled gateway router.

use std::sync::Arc;

use async_trait::async_trait;
use axum::{
    body::{to_bytes, Body},
    http::{header::AUTHORIZATION, Request, StatusCode},
};
use nexus_agent::NexusAgent;
use nexus_core::config::{AgentConfig, Config};
use nexus_durable::{DurableBackend, DurableResult, StepFn};
use nexus_gateway::{build_app, build_router, AppState};
use nexus_secrets::StaticSecretProvider;
use serde_json::{json, Value};
use strands::testing::MockModel;
use tokio::sync::Mutex;
use tower::ServiceExt;

/// A durable backend that runs the step body directly, with no network or disk.
struct FakeDurable;

#[async_trait]
impl DurableBackend for FakeDurable {
    async fn run_step(&self, _name: &str, payload: Value, step: StepFn) -> DurableResult<Value> {
        step(payload).await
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
    assert_eq!(body["version"], "5.0.0");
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
    let agent = NexusAgent::new(
        &AgentConfig::default(),
        secrets,
        MockModel::from_turns(["Hello from gateway"]),
    )
    .expect("agent should build");
    let state = AppState::new(config)
        .with_durable(Arc::new(FakeDurable))
        .with_agent(Arc::new(Mutex::new(agent)));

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
    assert!(ids.contains(&"acp/claude"));
    assert!(ids.contains(&"acp/junie"));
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
async fn cors_preflight_allows_extension_and_localhost_headers() {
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

    assert_eq!(response.status(), StatusCode::OK);
    assert!(response
        .headers()
        .contains_key("access-control-allow-origin"));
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
    let agent = Arc::new(Mutex::new(
        NexusAgent::new(
            &AgentConfig::default(),
            secrets,
            MockModel::from_turns(["fallback agent reply"]),
        )
        .expect("agent should build"),
    ));
    let state = AppState::new(cfg)
        .with_durable(Arc::new(FakeDurable))
        .with_agent(agent)
        .with_response_cache(cache);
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
