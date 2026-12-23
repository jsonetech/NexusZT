//! Integration tests for `POST /v1/records/batch`: one result per item, items
//! sealed independently and atomically, per-item idempotency, and the batch
//! limits (size, body, per-tenant rate, role).
//!
//! The receipt state directory is one process-wide temporary directory
//! (`NEXUS_ACP_STATE_DIR`) shared by the tests of this binary; every test uses
//! its own tenant ids and its own authentication database.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use axum::{
    body::{to_bytes, Body},
    http::{
        header::{AUTHORIZATION, CONTENT_TYPE, RETRY_AFTER},
        Request, StatusCode,
    },
    response::Response,
    Router,
};
use nexus_core::config::{AuthnConfig, Config};
use nexus_gateway::{
    authn::{sessions, store::AuthStore},
    build_router,
    rate_limit::VerifyRateLimiter,
    tenant_scope::TenantScope,
    AppState,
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
        AuthStore::open(&self.path).expect("reopen the test store")
    }

    fn state(&self) -> AppState {
        let mut config = Config::default();
        config.gateway.token = "gateway-secret".to_owned();
        config.authn = Some(AuthnConfig {
            database: Some(self.path.clone()),
        });
        AppState::new(config)
    }

    fn router(&self) -> Router {
        build_router(self.state())
    }
}

fn test_app() -> TestApp {
    let _ = state_dir();
    let dir = tempfile::tempdir().expect("temp dir");
    TestApp {
        path: dir.path().join("tenants.sqlite3"),
        _dir: dir,
    }
}

fn seed_user(store: &AuthStore, tenant: &str, user: &str, email: &str, role: &str) {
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
}

fn seed_session(store: &AuthStore, tenant: &str, user: &str, email: &str, role: &str) -> String {
    seed_user(store, tenant, user, email, role);
    let token = sessions::generate_token();
    store
        .create_session(user, &sessions::hash_token(&token), CREATED, FAR_FUTURE)
        .expect("create session");
    token
}

fn activate(store: &AuthStore, tenant: &str, profile: &str) {
    store
        .set_profile(tenant, Some(profile))
        .expect("set the profile");
}

fn request(method: &str, uri: &str, body: Option<&str>, token: &str) -> Request<Body> {
    let builder = Request::builder()
        .method(method)
        .uri(uri)
        .header(AUTHORIZATION, format!("Bearer {token}"));
    match body {
        Some(body) => builder
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_owned()))
            .expect("test request should build"),
        None => builder
            .body(Body::empty())
            .expect("test request should build"),
    }
}

async fn send(router: &Router, request: Request<Body>) -> Response {
    router
        .clone()
        .oneshot(request)
        .await
        .expect("route should respond")
}

async fn json_body(response: Response) -> Value {
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body should be readable");
    serde_json::from_slice(&bytes).unwrap_or(Value::Null)
}

/// POSTs a batch body and returns `(status, json)`.
async fn post_batch(router: &Router, body: &Value, token: &str) -> (StatusCode, Value) {
    let response = send(
        router,
        request("POST", "/v1/records/batch", Some(&body.to_string()), token),
    )
    .await;
    let status = response.status();
    (status, json_body(response).await)
}

/// The receipt lines of `tenant`'s log, oldest first.
fn receipt_lines(tenant: &str) -> Vec<String> {
    let path = TenantScope::for_tenant(state_dir(), tenant)
        .expect("scope")
        .log_path()
        .to_path_buf();
    std::fs::read_to_string(path)
        .map(|text| {
            text.lines()
                .filter(|line| !line.trim().is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn temperature() -> Value {
    json!({ "milli_celsius": 3500, "sensor_id": "probe-1", "stage": "storage" })
}

#[tokio::test]
async fn a_mixed_batch_reports_one_result_per_item() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t-batch-mixed", "u-own", "o@example.com", "owner");
    activate(&store, "t-batch-mixed", "haccp");
    let router = app.router();

    let (status, answer) = post_batch(
        &router,
        &json!({ "records": [
            { "schemaId": "haccp.temperature.v1", "fields": temperature() },
            { "schemaId": "haccp.temperature.v1", "fields": { "milli_celsius": 35.5, "sensor_id": "p", "stage": "storage" } },
            { "schemaId": "haccp.missing.v1", "fields": temperature() },
            { "schemaId": "haccp.cleaning.v1", "fields": { "area": "kitchen", "agent": "chlorine", "done": true } },
        ] }),
        &owner,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(answer["ok"], 2, "{answer}");
    assert_eq!(answer["failed"], 2, "{answer}");
    let results = answer["results"].as_array().expect("results");
    assert_eq!(results.len(), 4);
    for (index, result) in results.iter().enumerate() {
        assert_eq!(result["index"], index);
    }

    assert_eq!(results[0]["status"], "ok");
    assert_eq!(results[0]["receipt"]["treeSize"], 1);
    assert_eq!(results[0]["receipt"]["schemaId"], "haccp.temperature.v1");

    assert_eq!(results[1]["status"], "error");
    assert_eq!(results[1]["httpStatus"], 400);
    assert_eq!(results[1]["error"], "record_invalid");
    assert_eq!(results[1]["fields"][0]["field"], "milli_celsius");
    assert_eq!(results[1]["fields"][0]["code"], "float_forbidden");

    assert_eq!(results[2]["status"], "error");
    assert_eq!(results[2]["error"], "unknown_schema");

    assert_eq!(results[3]["status"], "ok");
    assert_eq!(results[3]["receipt"]["treeSize"], 2);
    assert_eq!(
        results[3]["receipt"]["prevHash"],
        results[0]["receipt"]["receiptId"]
    );

    // One receipt per successful item, never one for a failed one.
    assert_eq!(receipt_lines("t-batch-mixed").len(), 2);
}

#[tokio::test]
async fn idempotency_is_per_item() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t-batch-idem", "u-own", "o@example.com", "owner");
    activate(&store, "t-batch-idem", "haccp");
    let router = app.router();

    let record = json!({
        "schemaId": "haccp.temperature.v1",
        "fields": temperature(),
        "idempotencyKey": "capture-1",
    });
    // Twice inside one batch: the second item replays the first seal.
    let (status, answer) =
        post_batch(&router, &json!({ "records": [record, record] }), &owner).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(answer["ok"], 2);
    let results = answer["results"].as_array().expect("results");
    assert_eq!(results[0]["receipt"], results[1]["receipt"]);
    assert_eq!(receipt_lines("t-batch-idem").len(), 1);

    // And across batches: the retry returns the first answer.
    let (_, retry) = post_batch(&router, &json!({ "records": [record] }), &owner).await;
    assert_eq!(retry["results"][0]["receipt"], results[0]["receipt"]);
    assert_eq!(receipt_lines("t-batch-idem").len(), 1);

    // The same key with a different record is one item's conflict, not a second seal.
    let changed = json!({
        "schemaId": "haccp.temperature.v1",
        "fields": { "milli_celsius": 3400, "sensor_id": "probe-1", "stage": "storage" },
        "idempotencyKey": "capture-1",
    });
    let (status, answer) = post_batch(
        &router,
        &json!({ "records": [changed, { "schemaId": "haccp.temperature.v1", "fields": temperature() }] }),
        &owner,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(answer["failed"], 1);
    assert_eq!(answer["results"][0]["error"], "idempotency_conflict");
    assert_eq!(answer["results"][0]["httpStatus"], 409);
    assert_eq!(answer["results"][1]["status"], "ok");
    assert_eq!(receipt_lines("t-batch-idem").len(), 2);
}

#[tokio::test]
async fn an_empty_or_oversized_batch_is_refused_before_sealing() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t-batch-limits", "u-own", "o@example.com", "owner");
    activate(&store, "t-batch-limits", "haccp");
    let router = app.router();

    let (status, answer) = post_batch(&router, &json!({ "records": [] }), &owner).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{answer}");
    assert_eq!(answer["error"], "invalid_request");

    let record = json!({ "schemaId": "haccp.temperature.v1", "fields": temperature() });
    let too_many = json!({ "records": vec![record; 101] });
    let (status, answer) = post_batch(&router, &too_many, &owner).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE, "{answer}");
    assert_eq!(answer["error"], "batch_too_large");
    assert!(receipt_lines("t-batch-limits").is_empty());
}

#[tokio::test]
async fn an_oversized_body_is_refused() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t-batch-body", "u-own", "o@example.com", "owner");
    activate(&store, "t-batch-body", "haccp");
    let router = app.router();

    // Over the route's own 1 MiB cap (the gateway-wide cap is larger).
    let huge = "x".repeat(1024 * 1024);
    let body = json!({ "records": [{ "schemaId": "haccp.temperature.v1", "fields": { "sensor_id": huge } }] });
    let response = send(
        &router,
        request("POST", "/v1/records/batch", Some(&body.to_string()), &owner),
    )
    .await;
    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    assert!(receipt_lines("t-batch-body").is_empty());
}

#[tokio::test]
async fn the_batch_route_is_rate_limited_per_tenant() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t-batch-rate", "u-own", "o@example.com", "owner");
    let other = seed_session(&store, "t-batch-rate-b", "u-b", "b@example.com", "owner");
    activate(&store, "t-batch-rate", "haccp");
    activate(&store, "t-batch-rate-b", "haccp");
    let router = build_router(
        app.state()
            .with_batch_limiter(Arc::new(VerifyRateLimiter::new(2, 60))),
    );
    let body =
        json!({ "records": [{ "schemaId": "haccp.temperature.v1", "fields": temperature() }] });

    for _ in 0..2 {
        let (status, answer) = post_batch(&router, &body, &owner).await;
        assert_eq!(status, StatusCode::OK, "{answer}");
    }
    let response = send(
        &router,
        request("POST", "/v1/records/batch", Some(&body.to_string()), &owner),
    )
    .await;
    assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
    assert!(
        response.headers().get(RETRY_AFTER).is_some(),
        "a 429 names when to retry"
    );
    // The window is the tenant's, not the installation's.
    let (status, answer) = post_batch(&router, &body, &other).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
}

#[tokio::test]
async fn a_read_only_role_cannot_seal_a_batch() {
    let app = test_app();
    let store = app.store();
    let verifier = seed_session(&store, "t-batch-role", "u-ver", "v@example.com", "verifier");
    activate(&store, "t-batch-role", "haccp");
    let router = app.router();

    let body =
        json!({ "records": [{ "schemaId": "haccp.temperature.v1", "fields": temperature() }] });
    let (status, answer) = post_batch(&router, &body, &verifier).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{answer}");
    assert!(receipt_lines("t-batch-role").is_empty());
}
