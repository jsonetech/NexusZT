// SPDX-License-Identifier: Apache-2.0
//! End-to-end integration tests for `/api/harness/*` routes.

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

const OPERATOR_TOKEN: &str = "harness-routes-operator-token";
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

fn seed_owner(store: &AuthStore) -> String {
    let conn = store.connection();
    conn.execute(
        "INSERT INTO tenants (id, name, created_at) VALUES ('acme', 'acme', ?1) \
         ON CONFLICT(id) DO NOTHING",
        params![CREATED],
    )
    .expect("tenant");
    conn.execute(
        "INSERT INTO users (id, tenant_id, email, password_hash, role, created_at) \
         VALUES ('u1', 'acme', 'u1@acme.test', 'hash', 'owner', ?1)",
        params![CREATED],
    )
    .expect("user");
    let token = sessions::generate_token();
    store
        .create_session("u1", &sessions::hash_token(&token), CREATED, FAR_FUTURE)
        .expect("session");
    token
}

async fn send(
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
            .expect("req"),
        None => builder.body(Body::empty()).expect("req"),
    };
    let resp = router.oneshot(req).await.expect("resp");
    let status = resp.status();
    let bytes = axum::body::to_bytes(resp.into_body(), 1024 * 1024)
        .await
        .expect("bytes");
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

#[tokio::test]
async fn harness_manifest_layout_undo_redo_and_conversation_work() {
    let dir = tempfile::tempdir().expect("dir");
    let app = TestApp {
        path: dir.path().join("tenants.sqlite3"),
        _dir: dir,
    };
    let token = seed_owner(&app.open());
    let router = app.router();

    let (st, m) = send(router.clone(), "GET", "/api/harness/manifest", None, &token).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(m["engine"], "nexus-harness-core");
    assert!(m["plugins"].as_array().is_some_and(|a| a.len() >= 5));

    let (st_l, layout) = send(router.clone(), "GET", "/api/harness/layout", None, &token).await;
    assert_eq!(st_l, StatusCode::OK);
    assert_eq!(layout["undoDepth"], 5);

    let (st_u, undone) = send(
        router.clone(),
        "POST",
        "/api/harness/layout/op",
        Some(json!({ "action": "undo" })),
        &token,
    )
    .await;
    assert_eq!(st_u, StatusCode::OK);
    assert_eq!(undone["redoDepth"], 1);

    let (st_s, sessions) = send(router.clone(), "GET", "/api/harness/sessions", None, &token).await;
    assert_eq!(st_s, StatusCode::OK);
    let sid = sessions["sessions"][0]["id"].as_str().unwrap();

    for path in [
        format!("/api/harness/sessions/{sid}/search?q=Harness"),
        format!("/api/harness/sessions/{sid}/plan"),
        format!("/api/harness/sessions/{sid}/events?limit=10"),
        format!("/api/harness/sessions/{sid}/goal"),
        format!("/api/harness/sessions/{sid}/deliverables"),
        "/api/harness/presets".to_owned(),
        "/api/harness/guards".to_owned(),
        "/api/harness/schedules".to_owned(),
        "/api/harness/subagents".to_owned(),
        "/api/harness/interactions".to_owned(),
        "/api/harness/feedback".to_owned(),
        "/api/harness/attachments".to_owned(),
        "/api/harness/identity".to_owned(),
        "/api/harness/settings".to_owned(),
        format!("/api/harness/sessions/{sid}/jobs"),
        "/api/harness/storage/changes".to_owned(),
        "/api/harness/subprocess/policy".to_owned(),
        "/api/harness/auth/sources".to_owned(),
        format!("/api/harness/sessions/{sid}/approval"),
        format!("/api/harness/sessions/{sid}/tokens"),
        "/api/harness/mcp/servers".to_owned(),
    ] {
        let (st_ep, _body) = send(router.clone(), "GET", &path, None, &token).await;
        assert_eq!(st_ep, StatusCode::OK, "GET {path} must return 200");
    }

    let (st_c, conv) = send(
        router,
        "GET",
        &format!("/api/harness/sessions/{sid}/conversation"),
        None,
        &token,
    )
    .await;
    assert_eq!(st_c, StatusCode::OK);
    assert_eq!(conv["snapshot"]["trajectory"].as_array().map(Vec::len), Some(3));
    assert_eq!(conv["snapshot"]["chat_nodes"].as_array().map(Vec::len), Some(1));
}
