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
async fn capture_without_store_is_typed_unavailable() {
    // No capture store wired: the endpoint must return a typed 503, never panic.
    let response = build_router(test_state("secret"))
        .oneshot(json_request(
            "POST",
            "/admin/capture",
            "secret",
            json!({
                "provider": "deepseek",
                "account_id": "acct-1",
                "user_id": "user-1",
                "cookies": "Y29va2llLWphcg==",
                "user_agent": "UA/1.0"
            }),
        ))
        .await
        .expect("router should respond");

    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    let body = json_body(response).await;
    assert_eq!(body["error"], "capture_unavailable");
}

#[tokio::test]
async fn capture_persists_and_reads_back_with_store() {
    use nexus_core::config::MasterKeySource;

    let dir = tempfile::tempdir().expect("temp dir");
    let store = nexus_secrets::CaptureStore::open(
        dir.path().join("sessions.json"),
        &MasterKeySource::File(dir.path().join("master.key")),
    )
    .expect("capture store should open");

    let mut config = Config::default();
    config.gateway.token = "secret".to_owned();
    let state = AppState::new(config).with_capture(Arc::new(store));

    let response = build_router(state)
        .oneshot(json_request(
            "POST",
            "/admin/capture",
            "secret",
            json!({
                "provider": "deepseek",
                "account_id": "acct-1",
                "user_id": "user-1",
                "cookies": "Y29va2llLWphcg==",
                "user_agent": "UA/1.0"
            }),
        ))
        .await
        .expect("router should respond");

    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert_eq!(body["status"], "captured");
    assert_eq!(body["provider"], "deepseek");
}

#[tokio::test]
async fn capture_requires_authentication() {
    let response = build_router(test_state("secret"))
        .oneshot(request("POST", "/admin/capture", None))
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
}

#[tokio::test]
async fn openai_models_and_captured_web_session_chat_round_trip() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    let dir = tempfile::tempdir().expect("tempdir");
    let store = Arc::new(
        nexus_secrets::CaptureStore::open(
            dir.path().join("captures.json"),
            &nexus_core::config::MasterKeySource::File(dir.path().join("master.key")),
        )
        .expect("capture store opens"),
    );
    let state = test_state("secret")
        .with_durable(Arc::new(FakeDurable))
        .with_capture(store);
    let router = build_router(state);

    // 1. Capture a web session via POST /admin/capture.
    let cap_body = json!({
        "provider": "claude-web",
        "account_id": "work",
        "user_id": "hermes",
        "cookies": base64::Engine::encode(
            &base64::engine::general_purpose::STANDARD,
            br#"[{"name":"sessionKey","value":"sk-ant-web-123"}]"#,
        ),
        "user_agent": "HermesAgent/1.0"
    });
    let cap_res = router
        .clone()
        .oneshot(json_request("POST", "/admin/capture", "secret", cap_body))
        .await
        .expect("capture responds");
    assert_eq!(cap_res.status(), StatusCode::OK);

    // 2. Verify GET /v1/models lists claude-web and claude-web:work.
    let models_res = router
        .clone()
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
    assert!(ids.contains(&"claude-web"));
    assert!(ids.contains(&"claude-web:work"));

    // 3. Verify GET /admin/captures lists metadata without cookies.
    let list_res = router
        .clone()
        .oneshot(request("GET", "/admin/captures", Some("secret")))
        .await
        .expect("captures responds");
    assert_eq!(list_res.status(), StatusCode::OK);
    let list_json = json_body(list_res).await;
    assert_eq!(list_json["captures"][0]["provider"], "claude-web");

    // 4. Spin up a local HTTP mock web-LLM endpoint and invoke /v1/chat/completions
    //    with OpenAI { model, messages } format.
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");
    let mock_server = tokio::spawn(async move {
        let (mut sock, _) = listener.accept().await.expect("accept");
        let mut buf = vec![0u8; 4096];
        let n = sock.read(&mut buf).await.expect("read");
        let req_txt = String::from_utf8_lossy(&buf[..n]).to_string();
        assert!(req_txt
            .to_ascii_lowercase()
            .contains("cookie: sessionkey=sk-ant-web-123"));
        let body = r#"{"choices":[{"message":{"role":"assistant","content":"ok from captured claude-web"}}]}"#;
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        sock.write_all(resp.as_bytes()).await.expect("write");
    });

    let chat_body = json!({
        "model": "claude-web:work",
        "user": "hermes",
        "messages": [
            { "role": "user", "content": "Hello from Hermes Agent!" }
        ],
        "endpoint_override": format!("http://{addr}/chat")
    });
    let chat_res = router
        .oneshot(json_request(
            "POST",
            "/v1/chat/completions",
            "secret",
            chat_body,
        ))
        .await
        .expect("chat responds");
    assert_eq!(chat_res.status(), StatusCode::OK);
    let chat_json = json_body(chat_res).await;
    assert_eq!(chat_json["object"], "chat.completion");
    assert_eq!(chat_json["model"], "claude-web");
    assert_eq!(
        chat_json["choices"][0]["message"]["content"],
        "ok from captured claude-web"
    );
    mock_server.await.expect("mock server");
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
            "user": "hermes",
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
            "user": "hermes",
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
        Some(7)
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
async fn desk_routes_state_intelligence_kill_switch_and_cycle() {
    let router = build_router(test_state("secret"));

    // 1. GET /v1/desk/state
    let state_req = Request::builder()
        .method("GET")
        .uri("/v1/desk/state")
        .header("authorization", "Bearer secret")
        .body(Body::empty())
        .expect("req");
    let state_res = router.clone().oneshot(state_req).await.expect("state");
    assert_eq!(state_res.status(), StatusCode::OK);
    let state_json = json_body(state_res).await;
    assert_eq!(state_json["kill_switch"], false);
    assert_eq!(state_json["autonomy_level"], "L0");

    // 2. POST /v1/desk/intelligence/analyze
    let intel_res = router
        .clone()
        .oneshot(json_request(
            "POST",
            "/v1/desk/intelligence/analyze",
            "secret",
            json!({
                "pair": "EURUSD",
                "currencies": [
                    { "currency": "EUR", "rate_score": 7.5, "growth_score": 6.5, "inflation_score": 6.0, "flow_score": 7.0, "trade_score": 6.0, "positioning_score": 6.5 },
                    { "currency": "USD", "rate_score": 5.0, "growth_score": 5.0, "inflation_score": 5.0, "flow_score": 5.0, "trade_score": 4.5, "positioning_score": 5.0 }
                ],
                "macro_release": { "country": "US", "indicator": "CPI_YoY", "actual": 3.4, "consensus": 3.1, "previous": 3.1, "historical_std": 0.15 }
            }),
        ))
        .await
        .expect("intel");
    assert_eq!(intel_res.status(), StatusCode::OK);
    let intel_json = json_body(intel_res).await;
    assert_eq!(intel_json["pair"], "EURUSD");
    assert_eq!(intel_json["macro_surprise"]["impact_hawkish"], true);
    assert!(intel_json["pair_bias"]["differential"].is_number());

    // 3. POST /v1/desk/cycle in L0 shadow mode
    let cycle_res = router
        .clone()
        .oneshot(json_request(
            "POST",
            "/v1/desk/cycle",
            "secret",
            json!({
                "snapshot": {
                    "snapshot_id": "snap-e2e-1",
                    "data_hash": "deadbeef",
                    "quote_age_s": 1,
                    "spread_mult": 1.0,
                    "symbol": "EURUSD",
                    "bid": 1.0850,
                    "ask": 1.0851
                },
                "account": {
                    "balance": 10000.0,
                    "equity": 10000.0,
                    "margin_level_pct": 500.0,
                    "daily_dd_pct": 0.1,
                    "total_dd_pct": 0.2,
                    "open_heat_pct": 0.0,
                    "open_positions": 0
                },
                "plan": {
                    "client_order_id": "plan-e2e-1",
                    "symbol": "EURUSD",
                    "side": "BUY",
                    "entry_price": 1.0851,
                    "stop_loss": 1.0821,
                    "take_profit": 1.0941,
                    "lots": 0.10,
                    "risk_pct": 0.5,
                    "rr_net": 3.0,
                    "ev_r": 0.45,
                    "ica_score": 0.72,
                    "strategy_id": "london_sweep",
                    "snapshot_id": "snap-e2e-1"
                }
            }),
        ))
        .await
        .expect("cycle");
    assert_eq!(cycle_res.status(), StatusCode::OK);
    let cycle_json = json_body(cycle_res).await;
    assert_eq!(cycle_json["report"]["mode"], "L0");
    assert_eq!(cycle_json["report"]["executed"], false);

    // 4. POST /v1/desk/kill-switch
    let ks_res = router
        .oneshot(json_request(
            "POST",
            "/v1/desk/kill-switch",
            "secret",
            json!({ "active": true }),
        ))
        .await
        .expect("ks");
    assert_eq!(ks_res.status(), StatusCode::OK);
    let ks_json = json_body(ks_res).await;
    assert_eq!(ks_json["kill_switch"], true);
}
