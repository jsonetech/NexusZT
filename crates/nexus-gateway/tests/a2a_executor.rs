//! End-to-end HTTP integration tests for the feature-gated A2A v1 adapter (`--features a2a`).
#![cfg(feature = "a2a")]

use std::path::PathBuf;
use std::sync::OnceLock;

use axum::{
    body::{to_bytes, Body},
    http::{
        header::{AUTHORIZATION, CONTENT_TYPE},
        Request, StatusCode,
    },
    response::Response,
    Router,
};
use nexus_core::config::{AuthnConfig, Config};
use nexus_gateway::{
    authn::{sessions, store::AuthStore},
    build_router, AppState,
};
use rusqlite::params;
use serde_json::{json, Value};
use tower::ServiceExt;

const FAR_FUTURE: &str = "2999-01-01T00:00:00Z";
const CREATED: &str = "2026-01-01T00:00:00Z";

fn state_dir() -> &'static std::path::Path {
    static DIR: OnceLock<tempfile::TempDir> = OnceLock::new();
    DIR.get_or_init(|| {
        let dir = tempfile::tempdir().expect("state dir");
        std::env::set_var("NEXUS_ACP_STATE_DIR", dir.path());
        std::env::remove_var("NEXUS_ACP_RECEIPT_LOG");
        dir
    })
    .path()
}

struct TestApp {
    path: PathBuf,
    _dir: tempfile::TempDir,
}

impl TestApp {
    fn store(&self) -> AuthStore {
        AuthStore::open(&self.path).expect("open auth store")
    }

    fn router(&self) -> Router {
        let mut config = Config::default();
        config.gateway.token = "static-operator-token-for-a2a-test".to_owned();
        config.authn = Some(AuthnConfig {
            database: Some(self.path.clone()),
        });
        build_router(AppState::new(config))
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

async fn send(router: &Router, req: Request<Body>) -> (StatusCode, Value) {
    let resp: Response = router.clone().oneshot(req).await.expect("response");
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), usize::MAX).await.expect("body");
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, json)
}

#[tokio::test]
async fn a2a_jsonrpc_seals_events_opens_oversight_and_blocks_cross_tenant_spoofing() {
    let _ = state_dir();
    let dir = tempfile::tempdir().expect("temp dir");
    let app = TestApp {
        path: dir.path().join("tenants.sqlite3"),
        _dir: dir,
    };
    let store = app.store();
    let owner_a = seed_session(&store, "tenant-a", "ua-1", "a1@example.com", "owner");
    let owner_b = seed_session(&store, "tenant-b", "ub-1", "b1@example.com", "owner");
    let router = app.router();

    // 1. Public discovery AgentCard
    let (status, card) = send(
        &router,
        Request::builder()
            .uri("/.well-known/agent-card.json")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(card["skills"].as_array().unwrap().len(), 3);

    // 2. Unauthenticated JSON-RPC rejected
    let rpc_body = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "SendMessage",
        "params": {
            "message": {
                "messageId": "m-a2a-1",
                "contextId": "corr-a2a-e2e",
                "role": "ROLE_USER",
                "parts": [{
                    "data": {
                        "skill": "submit_evidence_event",
                        "requiresReview": true,
                        "reason": "manual approval required"
                    }
                }]
            }
        }
    });
    let (status, _) = send(
        &router,
        Request::builder()
            .method("POST")
            .uri("/a2a/jsonrpc")
            .header(CONTENT_TYPE, "application/json")
            .header("A2A-Version", "1.0")
            .body(Body::from(rpc_body.to_string()))
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // 3. Tenant A executes skill -> InputRequired + sealed events + oversight row
    let (status, rpc_out) = send(
        &router,
        Request::builder()
            .method("POST")
            .uri("/a2a/jsonrpc")
            .header(AUTHORIZATION, format!("Bearer {owner_a}"))
            .header(CONTENT_TYPE, "application/json")
            .header("A2A-Version", "1.0")
            .body(Body::from(rpc_body.to_string()))
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{rpc_out}");
    assert_eq!(
        rpc_out["result"]["task"]["status"]["state"], "TASK_STATE_INPUT_REQUIRED",
        "{rpc_out}"
    );
    let task_id = rpc_out["result"]["task"]["id"].as_str().unwrap().to_owned();

    // Oversight queue in tenant A contains the interrupt (with recommendation hidden!)
    let (status, q) = send(
        &router,
        Request::builder()
            .uri("/v1/evidence/oversight/queue")
            .header(AUTHORIZATION, format!("Bearer {owner_a}"))
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let items = q["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["interruptId"], format!("a2a-{task_id}"));
    assert!(items[0].get("policyVerdict").is_none());

    // Correlation timeline in tenant A has sealed A2A events
    let (status, tl) = send(
        &router,
        Request::builder()
            .uri("/v1/evidence/correlations/corr-a2a-e2e")
            .header(AUTHORIZATION, format!("Bearer {owner_a}"))
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(!tl["events"].as_array().unwrap().is_empty());

    // 4. Tenant B REST get task -> 404 (isolated store)
    let (status, _) = send(
        &router,
        Request::builder()
            .uri(format!("/a2a/rest/tasks/{task_id}"))
            .header(AUTHORIZATION, format!("Bearer {owner_b}"))
            .header("A2A-Version", "1.0")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // 5. Tenant B spoofing /a2a/rest/tenant-a/tasks/{id} -> 403 tenant_mismatch
    let (status, err) = send(
        &router,
        Request::builder()
            .uri(format!("/a2a/rest/tenant-a/tasks/{task_id}"))
            .header(AUTHORIZATION, format!("Bearer {owner_b}"))
            .header("A2A-Version", "1.0")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(err["error"], "tenant_mismatch");
}

#[tokio::test]
async fn a2a_jsonrpc_rejects_non_json_body() {
    let _ = state_dir();
    let dir = tempfile::tempdir().expect("temp dir");
    let app = TestApp {
        path: dir.path().join("tenants.sqlite3"),
        _dir: dir,
    };
    let owner_a = seed_session(&app.store(), "tenant-a", "ua-1", "a1@example.com", "owner");
    let router = app.router();

    let (status, _) = send(
        &router,
        Request::builder()
            .method("POST")
            .uri("/a2a/jsonrpc")
            .header(AUTHORIZATION, format!("Bearer {owner_a}"))
            .header(CONTENT_TYPE, "application/json")
            .header("A2A-Version", "1.0")
            .body(Body::from("this is not json{{{"))
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn a2a_jsonrpc_rejects_unknown_method() {
    let _ = state_dir();
    let dir = tempfile::tempdir().expect("temp dir");
    let app = TestApp {
        path: dir.path().join("tenants.sqlite3"),
        _dir: dir,
    };
    let owner_a = seed_session(&app.store(), "tenant-a", "ua-1", "a1@example.com", "owner");
    let router = app.router();

    let rpc_body = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "NonExistentMethod",
        "params": {}
    });
    let (status, rpc_out) = send(
        &router,
        Request::builder()
            .method("POST")
            .uri("/a2a/jsonrpc")
            .header(AUTHORIZATION, format!("Bearer {owner_a}"))
            .header(CONTENT_TYPE, "application/json")
            .header("A2A-Version", "1.0")
            .body(Body::from(rpc_body.to_string()))
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(rpc_out["error"]["code"], -32601);
    assert_eq!(rpc_out["error"]["message"], "Method not found");
}
