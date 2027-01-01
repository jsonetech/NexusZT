// SPDX-License-Identifier: Apache-2.0
//! End-to-end integration tests for `/api/ai-guard/*`, `/api/scope/*`, and
//! `/api/terminal/*` through the full `build_router` + `policy::guard` stack.

use std::path::PathBuf;

use axum::body::Body;
use axum::http::{header::AUTHORIZATION, header::CONTENT_TYPE, Request, StatusCode};
use axum::Router;
use nexus_core::config::{AuthnConfig, Config};
use nexus_gateway::authn::{sessions, store::AuthStore};
use nexus_gateway::build_router;
use nexus_gateway::state::AppState;
use rusqlite::params;
use serde_json::{json, Value};
use tower::ServiceExt;

const OPERATOR_TOKEN: &str = "platform-routes-operator-token";
const CREATED: &str = "2026-01-01T00:00:00Z";
const FAR_FUTURE: &str = "2999-01-01T00:00:00Z";

struct TestApp {
    _dir: tempfile::TempDir,
    path: PathBuf,
}

impl TestApp {
    fn open(&self) -> AuthStore {
        AuthStore::open(&self.path).expect("open auth store")
    }

    fn router(&self) -> Router {
        let mut config = Config::default();
        config.gateway.token = OPERATOR_TOKEN.to_owned();
        config.authn = Some(AuthnConfig {
            database: Some(self.path.clone()),
        });
        build_router(AppState::new(config))
    }
}

fn test_app() -> TestApp {
    let dir = tempfile::tempdir().expect("temp dir");
    TestApp {
        path: dir.path().join("tenants.sqlite3"),
        _dir: dir,
    }
}

fn seed_session(store: &AuthStore, tenant: &str, user: &str, email: &str, role: &str) -> String {
    let conn = store.connection();
    conn.execute(
        "INSERT INTO tenants (id, name, created_at) VALUES (?1, ?1, ?2) \
         ON CONFLICT(id) DO NOTHING",
        params![tenant, CREATED],
    )
    .expect("insert tenant");
    conn.execute(
        "INSERT INTO users (id, tenant_id, email, password_hash, role, created_at) \
         VALUES (?1, ?2, ?3, 'hash', ?4, ?5)",
        params![user, tenant, email, role, CREATED],
    )
    .expect("insert user");
    let token = sessions::generate_token();
    store
        .create_session(user, &sessions::hash_token(&token), CREATED, FAR_FUTURE)
        .expect("create session");
    token
}

async fn send_json(
    router: Router,
    method: &str,
    uri: &str,
    body: Option<Value>,
    token: &str,
) -> (StatusCode, Value) {
    let builder = Request::builder()
        .method(method)
        .uri(uri)
        .header(AUTHORIZATION, format!("Bearer {token}"));
    let req = match body {
        Some(b) => builder
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(b.to_string()))
            .expect("json req"),
        None => builder.body(Body::empty()).expect("empty req"),
    };
    let resp = router.oneshot(req).await.expect("router response");
    let status = resp.status();
    let bytes = axum::body::to_bytes(resp.into_body(), 2 * 1024 * 1024)
        .await
        .expect("body bytes");
    let json: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, json)
}

#[tokio::test]
async fn ai_guard_rules_and_scan_end_to_end() {
    let app = test_app();
    let store = app.open();
    let owner = seed_session(&store, "acme", "u-owner", "owner@acme.test", "owner");
    let router = app.router();

    let (status, rules) = send_json(router.clone(), "GET", "/api/ai-guard/rules", None, &owner).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(rules["fingerprintCount"], 29);
    assert_eq!(rules["vulnCount"], 242);

    let (empty_status, _) = send_json(
        router.clone(),
        "POST",
        "/api/ai-guard/scan",
        Some(json!({ "snapshots": [] })),
        &owner,
    )
    .await;
    assert_eq!(empty_status, StatusCode::BAD_REQUEST);

    let (scan_status, report) = send_json(
        router,
        "POST",
        "/api/ai-guard/scan",
        Some(json!({
            "snapshots": [
                { "path": "/", "status": 200, "headers": {}, "body": "Ollama is running" },
                { "path": "/api/version", "status": 200, "headers": {}, "body": "{\"version\":\"0.5.7\"}" }
            ]
        })),
        &owner,
    )
    .await;
    assert_eq!(scan_status, StatusCode::OK);
    assert!(report["serviceCount"].as_u64().unwrap_or(0) >= 1);
    let services = report["services"].as_array().expect("services array");
    assert!(services
        .iter()
        .any(|s| s["product_key"] == "ollama" && s["version"] == "0.5.7"));
}

#[tokio::test]
async fn scope_status_validate_and_prepare_end_to_end() {
    let app = test_app();
    let store = app.open();
    let operator = seed_session(&store, "acme", "u-op", "op@acme.test", "operator");
    let router = app.router();

    let (status, info) = send_json(router.clone(), "GET", "/api/scope/status", None, &operator).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(info["shellExecution"], false);
    assert!(info["stages"].as_array().is_some_and(|a| !a.is_empty()));

    let (ok_status, ok_body) = send_json(
        router.clone(),
        "POST",
        "/api/scope/validate",
        Some(json!({
            "allowed_domains": ["example.com"],
            "target": "API.Example.com",
            "port": 443
        })),
        &operator,
    )
    .await;
    assert_eq!(ok_status, StatusCode::OK);
    assert_eq!(ok_body["valid"], true);
    assert_eq!(
        ok_body["asset"]["digest_sha256"].as_str().map(str::len),
        Some(64)
    );

    let (bad_status, _) = send_json(
        router.clone(),
        "POST",
        "/api/scope/validate",
        Some(json!({
            "allowed_domains": ["example.com"],
            "target": "evil.org"
        })),
        &operator,
    )
    .await;
    assert_eq!(bad_status, StatusCode::BAD_REQUEST);

    let (disabled_status, _) = send_json(
        router.clone(),
        "POST",
        "/api/scope/prepare",
        Some(json!({
            "allowed_domains": ["example.com"],
            "enabled_scanners": [],
            "scanner": "nuclei",
            "target": "api.example.com"
        })),
        &operator,
    )
    .await;
    assert_eq!(disabled_status, StatusCode::FORBIDDEN);

    let (prep_status, prep_body) = send_json(
        router,
        "POST",
        "/api/scope/prepare",
        Some(json!({
            "allowed_domains": ["example.com"],
            "enabled_scanners": ["subfinder"],
            "scanner": "subfinder",
            "target": "api.example.com"
        })),
        &operator,
    )
    .await;
    assert_eq!(prep_status, StatusCode::OK);
    assert_eq!(prep_body["prepared"], true);
    assert_eq!(prep_body["executed"], false);
    assert_eq!(prep_body["command"]["program"], "subfinder");
}

#[tokio::test]
async fn terminal_is_fail_closed_and_owner_only() {
    let app = test_app();
    let store = app.open();
    let owner = seed_session(&store, "acme", "u-owner", "owner@acme.test", "owner");
    let operator = seed_session(&store, "acme", "u-op", "op@acme.test", "operator");
    let router = app.router();

    let (status, info) = send_json(router.clone(), "GET", "/api/terminal/status", None, &operator).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(info["enabled"], false);

    // Operator is denied by RBAC (OWNER_ONLY).
    let (op_status, _) = send_json(
        router.clone(),
        "POST",
        "/api/terminal/exec",
        Some(json!({ "command": "echo hi" })),
        &operator,
    )
    .await;
    assert_eq!(op_status, StatusCode::FORBIDDEN);

    // Owner is denied fail-closed because NEXUS_ZT_TERMINAL_ENABLED is unset.
    let (owner_status, owner_body) = send_json(
        router,
        "POST",
        "/api/terminal/exec",
        Some(json!({ "command": "echo hi" })),
        &owner,
    )
    .await;
    assert_eq!(owner_status, StatusCode::FORBIDDEN);
    assert_eq!(owner_body["error"], "terminal_disabled");
}
