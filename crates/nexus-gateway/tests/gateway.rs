//! Integration tests for the assembled gateway router.

use axum::{
    body::{to_bytes, Body},
    http::{header::AUTHORIZATION, Request, StatusCode},
};
use nexus_core::config::Config;
use nexus_gateway::{build_router, AppState};
use serde_json::{json, Value};
use tower::ServiceExt;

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
async fn health_returns_expected_shape_for_authenticated_request() {
    let response = build_router(test_state("secret"))
        .oneshot(request("GET", "/health", Some("secret")))
        .await
        .expect("router should respond");

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        json_body(response).await,
        json!({
            "status": "ok",
            "version": "1.0.0",
            "chromium": "pending",
            "contexts": 0,
        })
    );
}

#[tokio::test]
async fn stub_routes_report_not_implemented() {
    for (uri, phase) in [("/v1/chat/completions", "P6"), ("/admin/capture", "P5")] {
        let response = build_router(test_state("secret"))
            .oneshot(request("POST", uri, Some("secret")))
            .await
            .expect("router should respond");

        assert_eq!(response.status(), StatusCode::NOT_IMPLEMENTED);
        assert_eq!(
            json_body(response).await,
            json!({ "error": "not_implemented", "phase": phase })
        );
    }
}
