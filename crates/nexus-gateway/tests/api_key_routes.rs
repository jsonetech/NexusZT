//! Integration tests for tenant API keys: an Owner mints, lists and revokes
//! them; a key authenticates as a machine identity of its tenant (sealing and
//! reading the tenant's own log) and is refused everywhere a person acts
//! (user, key and layout administration, session routes, the operator plane).
//!
//! Every test uses its own authentication database; the receipt state
//! directory is one process-wide temporary directory shared by this binary,
//! and each test seals under its own tenant id.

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

/// Expiry far beyond the test clock: a session seeded with it is live.
const FAR_FUTURE: &str = "2999-01-01T00:00:00Z";
/// Creation timestamp of seeded rows.
const CREATED: &str = "2026-01-01T00:00:00Z";
/// The static operator token of every router built here (never used as the
/// bearer in these tests: the session or key under test is).
const OPERATOR_TOKEN: &str = "operator-secret";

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

/// A gateway on its own temporary database.
struct TestApp {
    path: PathBuf,
    _dir: tempfile::TempDir,
}

impl TestApp {
    fn store(&self) -> AuthStore {
        AuthStore::open(&self.path).expect("reopen the test store")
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
    let _ = state_dir();
    let dir = tempfile::tempdir().expect("temp dir");
    TestApp {
        path: dir.path().join("tenants.sqlite3"),
        _dir: dir,
    }
}

/// Inserts a tenant (once) and one user with `role`.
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

/// Seeds a user and one live session for it, returning the session token.
fn seed_session(store: &AuthStore, tenant: &str, user: &str, email: &str, role: &str) -> String {
    seed_user(store, tenant, user, email, role);
    let token = sessions::generate_token();
    store
        .create_session(user, &sessions::hash_token(&token), CREATED, FAR_FUTURE)
        .expect("create session");
    token
}

fn request(method: &str, uri: &str, body: Option<&Value>, token: &str) -> Request<Body> {
    let builder = Request::builder()
        .method(method)
        .uri(uri)
        .header(AUTHORIZATION, format!("Bearer {token}"));
    match body {
        Some(body) => builder
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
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

/// Calls `method uri` with `body` and returns `(status, json)`.
async fn call(
    router: &Router,
    method: &str,
    uri: &str,
    body: Option<&Value>,
    token: &str,
) -> (StatusCode, Value) {
    let response = send(router, request(method, uri, body, token)).await;
    let status = response.status();
    (status, json_body(response).await)
}

/// Creates one key over the API and returns `(id, token)`.
async fn create_key(router: &Router, owner: &str, name: &str) -> (String, String) {
    let (status, answer) = call(
        router,
        "POST",
        "/v1/tenant/api-keys",
        Some(&json!({ "name": name })),
        owner,
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{answer}");
    (
        answer["id"].as_str().expect("id").to_owned(),
        answer["token"].as_str().expect("token").to_owned(),
    )
}

#[tokio::test]
async fn an_owner_creates_lists_and_revokes_a_key() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t-key-crud", "u-own", "o@example.com", "owner");
    let router = app.router();

    let (status, created) = call(
        &router,
        "POST",
        "/v1/tenant/api-keys",
        Some(&json!({ "name": "  ingest  " })),
        &owner,
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    let id = created["id"].as_str().expect("id");
    let token = created["token"].as_str().expect("token");
    assert!(token.starts_with("nxa_"), "{token}");
    assert_eq!(token.len(), 4 + 64);
    assert_eq!(created["name"], "ingest");
    assert_eq!(created["tenantId"], "t-key-crud");
    assert!(created["createdAt"].is_string());

    // The list shows the key without its token (or digest).
    let (status, listed) = call(&router, "GET", "/v1/tenant/api-keys", None, &owner).await;
    assert_eq!(status, StatusCode::OK, "{listed}");
    let keys = listed.as_array().expect("an array");
    assert_eq!(keys.len(), 1, "{listed}");
    assert_eq!(keys[0]["id"], id);
    assert_eq!(keys[0]["name"], "ingest");
    assert!(keys[0].get("token").is_none(), "{listed}");
    assert!(keys[0].get("tokenHash").is_none(), "{listed}");
    assert_eq!(keys[0]["revokedAt"], Value::Null);

    // The database holds only the digest.
    let stored: String = store
        .connection()
        .query_row(
            "SELECT token_hash FROM api_keys WHERE id = ?1",
            [id],
            |row| row.get(0),
        )
        .expect("the key row");
    assert_eq!(stored, sessions::hash_token(token));
    assert_ne!(stored, token);
    // Every byte of the database (main file, WAL and shared memory): the
    // digest is there, the token is not.
    let mut persisted = Vec::new();
    for entry in std::fs::read_dir(app._dir.path()).expect("database dir") {
        let path = entry.expect("entry").path();
        if path.is_file() {
            persisted.extend(std::fs::read(&path).expect("database bytes"));
        }
    }
    let contains = |needle: &[u8]| persisted.windows(needle.len()).any(|w| w == needle);
    assert!(contains(stored.as_bytes()), "the scan is not vacuous");
    assert!(
        !contains(token.as_bytes()),
        "the plaintext token reached the database"
    );

    let (status, revoked) = call(
        &router,
        "POST",
        &format!("/v1/tenant/api-keys/{id}/revoke"),
        None,
        &owner,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{revoked}");
    assert_eq!(revoked["id"], id);
    assert!(revoked["revokedAt"].is_string());
    // Revoking again is idempotent.
    let (status, again) = call(
        &router,
        "POST",
        &format!("/v1/tenant/api-keys/{id}/revoke"),
        None,
        &owner,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(again["revokedAt"], revoked["revokedAt"]);
}

#[tokio::test]
async fn a_key_authenticates_as_its_tenant_and_cannot_administer() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t-key-auth", "u-own", "o@example.com", "owner");
    let router = app.router();
    let (_, key) = create_key(&router, &owner, "ingest").await;

    // A machine key reaches the record plane: sealing a free-form attestation
    // and reading the tenant's own receipt log.
    let (status, sealed) = call(
        &router,
        "POST",
        "/v1/acp/receipt",
        Some(&json!({ "kind_code": 6, "payload": { "n": 1 } })),
        &key,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{sealed}");
    assert_eq!(sealed["treeSize"], 1);
    let (status, receipts) = call(&router, "GET", "/v1/acp/receipts", None, &key).await;
    assert_eq!(status, StatusCode::OK, "{receipts}");
    assert_eq!(receipts["tenant"], "t-key-auth");
    assert_eq!(receipts["count"], 1);

    // It is a machine identity, not a person: the routes where a person acts
    // are refused whatever its operator role would allow.
    for (method, uri) in [
        ("GET", "/v1/tenant/api-keys"),
        ("POST", "/v1/tenant/api-keys"),
        ("GET", "/v1/auth/me"),
        ("POST", "/v1/auth/logout"),
        ("GET", "/v1/ui/layout"),
        ("GET", "/admin/authn/users"),
        ("GET", "/metrics"),
    ] {
        let body = (method == "POST" && uri == "/v1/tenant/api-keys")
            .then(|| json!({ "name": "another" }));
        let (status, answer) = call(&router, method, uri, body.as_ref(), &key).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{method} {uri}: {answer}");
    }
}

#[tokio::test]
async fn a_key_seals_a_batch() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t-key-batch", "u-own", "o@example.com", "owner");
    store
        .set_profile("t-key-batch", Some("haccp"))
        .expect("set the profile");
    let router = app.router();
    let (_, key) = create_key(&router, &owner, "ingest").await;

    let (status, answer) = call(
        &router,
        "POST",
        "/v1/records/batch",
        Some(&json!({ "records": [
            { "schemaId": "haccp.temperature.v1", "fields": { "milli_celsius": 3500, "sensor_id": "p", "stage": "storage" } },
            { "schemaId": "haccp.temperature.v1", "fields": { "milli_celsius": "warm", "sensor_id": "p", "stage": "storage" } },
        ] })),
        &key,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(answer["ok"], 1, "{answer}");
    assert_eq!(answer["failed"], 1, "{answer}");
}

#[tokio::test]
async fn a_revoked_key_is_unauthorized() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t-key-revoke", "u-own", "o@example.com", "owner");
    let router = app.router();
    let (id, key) = create_key(&router, &owner, "ingest").await;

    let (status, _) = call(&router, "GET", "/v1/acp/receipts", None, &key).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = call(
        &router,
        "POST",
        &format!("/v1/tenant/api-keys/{id}/revoke"),
        None,
        &owner,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // The bearer middleware refuses it: the same generic 401 as an unknown key.
    let (status, answer) = call(&router, "GET", "/v1/acp/receipts", None, &key).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{answer}");
    for bogus in ["nxa_", "nxa_deadbeef", &format!("nxa_{}", "0".repeat(64))] {
        let (status, _) = call(&router, "GET", "/v1/acp/receipts", None, bogus).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{bogus}");
    }
}

#[tokio::test]
async fn a_key_is_scoped_to_its_tenant() {
    let app = test_app();
    let store = app.store();
    let owner_a = seed_session(&store, "t-key-scope-a", "u-a", "a@example.com", "owner");
    let owner_b = seed_session(&store, "t-key-scope-b", "u-b", "b@example.com", "owner");
    let router = app.router();
    let (id_a, key_a) = create_key(&router, &owner_a, "a-ingest").await;
    create_key(&router, &owner_b, "b-ingest").await;

    // Each tenant lists only its own keys.
    let (_, listed_a) = call(&router, "GET", "/v1/tenant/api-keys", None, &owner_a).await;
    let (_, listed_b) = call(&router, "GET", "/v1/tenant/api-keys", None, &owner_b).await;
    assert_eq!(listed_a.as_array().expect("array")[0]["name"], "a-ingest");
    assert_eq!(listed_b.as_array().expect("array")[0]["name"], "b-ingest");

    // B revoking A's key id: the same 404 as an unknown id, and A's key works.
    let (status, answer) = call(
        &router,
        "POST",
        &format!("/v1/tenant/api-keys/{id_a}/revoke"),
        None,
        &owner_b,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{answer}");
    let (status, _) = call(&router, "GET", "/v1/acp/receipts", None, &key_a).await;
    assert_eq!(status, StatusCode::OK);

    // The key reads its tenant's receipts only.
    let (_, receipts_a) = call(&router, "GET", "/v1/acp/receipts", None, &key_a).await;
    assert_eq!(receipts_a["tenant"], "t-key-scope-a");
}

#[tokio::test]
async fn only_an_owner_administers_keys() {
    let app = test_app();
    let store = app.store();
    let operator = seed_session(&store, "t-key-role", "u-op", "p@example.com", "operator");
    let verifier = seed_session(&store, "t-key-role", "u-ver", "v@example.com", "verifier");
    let router = app.router();

    for token in [&operator, &verifier] {
        let (status, answer) = call(
            &router,
            "POST",
            "/v1/tenant/api-keys",
            Some(&json!({ "name": "nope" })),
            token,
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{answer}");
        let (status, _) = call(&router, "GET", "/v1/tenant/api-keys", None, token).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
    }

    // The static operator token has no tenant identity: these routes need a session.
    let (status, _) = call(&router, "GET", "/v1/tenant/api-keys", None, OPERATOR_TOKEN).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_key_name_is_validated() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t-key-name", "u-own", "o@example.com", "owner");
    let router = app.router();

    for name in ["", "   ", &"x".repeat(65)] {
        let (status, answer) = call(
            &router,
            "POST",
            "/v1/tenant/api-keys",
            Some(&json!({ "name": name })),
            &owner,
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{name:?}: {answer}");
        assert_eq!(answer["error"], "invalid_request");
    }
    // An unknown body field is refused by the closed envelope.
    let (status, _) = call(
        &router,
        "POST",
        "/v1/tenant/api-keys",
        Some(&json!({ "name": "ok", "role": "owner" })),
        &owner,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}
