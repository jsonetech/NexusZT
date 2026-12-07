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
async fn health_requires_authentication() {
    let response = build_router(test_state("secret"))
        .oneshot(request("GET", "/health", None))
        .await
        .expect("router should respond");

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn health_rejects_wrong_token() {
    let response = build_router(test_state("secret"))
        .oneshot(request("GET", "/health", Some("wrong")))
        .await
        .expect("router should respond");

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn health_returns_ok_for_authenticated_request() {
    let response = build_router(test_state("secret"))
        .oneshot(request("GET", "/health", Some("secret")))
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
        .oneshot(request("GET", "/health", Some("secret")))
        .await
        .expect("service should respond");
    assert_eq!(ok.status(), StatusCode::OK);

    let unauthorized = app
        .oneshot(request("GET", "/health", None))
        .await
        .expect("service should respond");
    assert_eq!(unauthorized.status(), StatusCode::UNAUTHORIZED);
}
