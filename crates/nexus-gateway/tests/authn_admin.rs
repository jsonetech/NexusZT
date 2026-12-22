//! Integration tests for the tenant administration routes
//! (`/admin/authn/users...`): Owner-only access, tenant scoping, the
//! last-owner rule and session revocation.

use std::path::PathBuf;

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
use sha2::{Digest, Sha256};
use tower::ServiceExt;

/// The password used when creating users through the admin route.
const PASSWORD: &str = "correct horse battery staple";
/// Expiry far beyond the test clock: a session seeded with it is live.
const FAR_FUTURE: &str = "2999-01-01T00:00:00Z";
/// Creation timestamp of seeded rows.
const CREATED: &str = "2026-01-01T00:00:00Z";

/// A gateway on its own temporary database.
struct TestApp {
    path: PathBuf,
    _dir: tempfile::TempDir,
}

impl TestApp {
    /// A second handle to the same database, for seeding and assertions.
    fn store(&self) -> AuthStore {
        AuthStore::open(&self.path).expect("reopen the test store")
    }

    /// A router whose shared bearer token is `token`.
    ///
    /// The session routes read the session token from the same header as the
    /// shared bearer middleware, so the tests pass the caller's session token
    /// as both.
    fn router(&self, token: &str) -> Router {
        let mut config = Config::default();
        config.gateway.token = token.to_owned();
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

/// A request carrying `token` as the bearer value; `body` is sent as JSON.
fn request(method: &str, uri: &str, body: Option<Value>, token: &str) -> Request<Body> {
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
    serde_json::from_slice(&bytes).expect("body should be JSON")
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

/// Creates one live session for `user` and returns its plaintext token.
fn seed_session_for(store: &AuthStore, user: &str) -> String {
    let token = sessions::generate_token();
    store
        .create_session(user, &sessions::hash_token(&token), CREATED, FAR_FUTURE)
        .expect("create session");
    token
}

/// Seeds a user and one session for it, returning the session token.
fn seed_session(store: &AuthStore, tenant: &str, user: &str, email: &str, role: &str) -> String {
    seed_user(store, tenant, user, email, role);
    seed_session_for(store, user)
}

#[tokio::test]
async fn admin_routes_without_a_session_are_unauthorized() {
    let app = test_app();
    let router = app.router("gateway-secret");
    for (method, uri, body) in [
        ("GET", "/admin/authn/users", None),
        (
            "POST",
            "/admin/authn/users",
            Some(json!({ "email": "a@example.com", "password": PASSWORD, "role": "operator" })),
        ),
        (
            "PATCH",
            "/admin/authn/users/u1",
            Some(json!({ "disabled": true })),
        ),
        ("POST", "/admin/authn/users/u1/revoke-sessions", None),
    ] {
        let response = send(&router, request(method, uri, body, "gateway-secret")).await;
        assert_eq!(
            response.status(),
            StatusCode::UNAUTHORIZED,
            "{method} {uri}: the shared token is not a session token"
        );
    }
}

#[tokio::test]
async fn every_admin_route_is_owner_only() {
    let app = test_app();
    let store = app.store();
    let operator = seed_session(&store, "t1", "u-op", "operator@example.com", "operator");
    let verifier = seed_session(&store, "t2", "u-ver", "verifier@example.com", "verifier");
    let auditor = seed_session(&store, "t3", "u-aud", "auditor@example.com", "auditor");

    for token in [&operator, &verifier, &auditor] {
        let router = app.router(token);
        let response = send(&router, request("GET", "/admin/authn/users", None, token)).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
        assert_eq!(json_body(response).await, json!({ "error": "forbidden" }));
    }

    // Every route carries the guard, not just the list.
    let router = app.router(&operator);
    for (method, uri, body) in [
        (
            "POST",
            "/admin/authn/users",
            Some(json!({ "email": "x@example.com", "password": PASSWORD, "role": "operator" })),
        ),
        (
            "PATCH",
            "/admin/authn/users/u-op",
            Some(json!({ "disabled": true })),
        ),
        ("POST", "/admin/authn/users/u-op/revoke-sessions", None),
    ] {
        let response = send(&router, request(method, uri, body, &operator)).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN, "{method} {uri}");
    }
}

#[tokio::test]
async fn an_owner_lists_only_their_tenants_users() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t1", "u-own", "owner@example.com", "owner");
    seed_user(&store, "t1", "u-op", "operator@example.com", "operator");
    seed_user(&store, "t2", "u-out", "outsider@example.com", "owner");

    let router = app.router(&owner);
    let response = send(&router, request("GET", "/admin/authn/users", None, &owner)).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    let users = body.as_array().expect("a JSON array");
    let ids: Vec<&str> = users
        .iter()
        .map(|user| user["id"].as_str().expect("id"))
        .collect();
    assert_eq!(
        ids,
        ["u-op", "u-own"],
        "ordered by email, and never another tenant's user"
    );
    assert!(users.iter().all(|user| user.get("createdAt").is_some()));
    assert!(users.iter().all(|user| user["disabled"] == false));
}

#[tokio::test]
async fn an_owner_creates_a_user_who_can_then_log_in() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t1", "u-own", "owner@example.com", "owner");
    let router = app.router(&owner);

    let response = send(
        &router,
        request(
            "POST",
            "/admin/authn/users",
            Some(json!({ "email": "new@example.com", "password": PASSWORD, "role": "operator" })),
            &owner,
        ),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let body = json_body(response).await;
    assert_eq!(body["email"], "new@example.com");
    assert_eq!(body["role"], "operator");
    assert_eq!(body["disabled"], false);
    let id = body["id"].as_str().expect("id").to_owned();

    // The stored hash is real: the new user can log in with their password.
    let public = app.router("gateway-secret");
    let response = send(
        &public,
        request(
            "POST",
            "/v1/auth/login",
            Some(json!({ "tenant": "t1", "email": "new@example.com", "password": PASSWORD })),
            "gateway-secret",
        ),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let login = json_body(response).await;
    assert_eq!(login["userId"], id);
    assert_eq!(login["role"], "operator");
}

#[tokio::test]
async fn a_duplicate_email_in_the_tenant_is_a_conflict() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t1", "u-own", "owner@example.com", "owner");
    // The same email under another tenant does not block creation.
    seed_user(&store, "t2", "u-other", "new@example.com", "owner");
    let router = app.router(&owner);

    let body = json!({ "email": "new@example.com", "password": PASSWORD, "role": "operator" });
    let first = send(
        &router,
        request("POST", "/admin/authn/users", Some(body.clone()), &owner),
    )
    .await;
    assert_eq!(first.status(), StatusCode::CREATED);

    let second = send(
        &router,
        request("POST", "/admin/authn/users", Some(body), &owner),
    )
    .await;
    assert_eq!(second.status(), StatusCode::CONFLICT);
    assert_eq!(json_body(second).await["error"], "conflict");
}

#[tokio::test]
async fn an_invalid_email_password_or_role_is_rejected() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t1", "u-own", "owner@example.com", "owner");
    let router = app.router(&owner);

    for body in [
        json!({ "email": "", "password": PASSWORD, "role": "operator" }),
        json!({ "email": "a@example.com", "password": "too short", "role": "operator" }),
        json!({ "email": "a@example.com", "password": PASSWORD, "role": "root" }),
        json!({ "email": "a@example.com", "password": PASSWORD, "role": "Owner" }),
    ] {
        let response = send(
            &router,
            request("POST", "/admin/authn/users", Some(body.clone()), &owner),
        )
        .await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{body}");
    }

    // The patch validates the role the same way.
    let response = send(
        &router,
        request(
            "PATCH",
            "/admin/authn/users/u-own",
            Some(json!({ "role": "root" })),
            &owner,
        ),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let users: i64 = store
        .connection()
        .query_row(
            "SELECT COUNT(*) FROM users WHERE tenant_id = 't1'",
            [],
            |row| row.get(0),
        )
        .expect("count");
    assert_eq!(users, 1, "a rejected request writes nothing");
}

#[tokio::test]
async fn a_patch_of_another_tenants_user_is_not_found() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t1", "u-own", "owner@example.com", "owner");
    seed_user(&store, "t2", "u-other", "other@example.com", "operator");
    let router = app.router(&owner);

    let response = send(
        &router,
        request(
            "PATCH",
            "/admin/authn/users/u-other",
            Some(json!({ "role": "auditor" })),
            &owner,
        ),
    )
    .await;
    assert_eq!(
        response.status(),
        StatusCode::NOT_FOUND,
        "another tenant's user is indistinguishable from an unknown one"
    );
    assert_eq!(json_body(response).await, json!({ "error": "not_found" }));

    let role: String = store
        .connection()
        .query_row("SELECT role FROM users WHERE id = 'u-other'", [], |row| {
            row.get(0)
        })
        .expect("row");
    assert_eq!(role, "operator", "the other tenant's user is unchanged");
}

#[tokio::test]
async fn revoking_another_tenants_sessions_is_not_found() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t1", "u-own", "owner@example.com", "owner");
    seed_user(&store, "t2", "u-other", "other@example.com", "operator");
    let other = seed_session_for(&store, "u-other");
    let router = app.router(&owner);

    let response = send(
        &router,
        request(
            "POST",
            "/admin/authn/users/u-other/revoke-sessions",
            None,
            &owner,
        ),
    )
    .await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    // The other tenant's session is still live.
    let response = send(
        &app.router(&other),
        request("GET", "/v1/auth/me", None, &other),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn an_owner_revokes_every_session_of_a_user() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t1", "u-own", "owner@example.com", "owner");
    seed_user(&store, "t1", "u-op", "operator@example.com", "operator");
    let first = seed_session_for(&store, "u-op");
    let second = seed_session_for(&store, "u-op");
    let router = app.router(&owner);

    let response = send(
        &router,
        request(
            "POST",
            "/admin/authn/users/u-op/revoke-sessions",
            None,
            &owner,
        ),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(json_body(response).await, json!({ "revoked": 2 }));

    for token in [&first, &second] {
        let response = send(
            &app.router(token),
            request("GET", "/v1/auth/me", None, token),
        )
        .await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
}

#[tokio::test]
async fn disabling_a_user_revokes_their_sessions_and_their_next_request_is_unauthorized() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t1", "u-own", "owner@example.com", "owner");
    seed_user(&store, "t1", "u-op", "operator@example.com", "operator");
    let first = seed_session_for(&store, "u-op");
    let second = seed_session_for(&store, "u-op");
    let router = app.router(&owner);

    let response = send(
        &router,
        request(
            "PATCH",
            "/admin/authn/users/u-op",
            Some(json!({ "disabled": true })),
            &owner,
        ),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert_eq!(body["disabled"], true);
    assert_eq!(body["role"], "operator");

    for token in [&first, &second] {
        let response = send(
            &app.router(token),
            request("GET", "/v1/auth/me", None, token),
        )
        .await;
        assert_eq!(
            response.status(),
            StatusCode::UNAUTHORIZED,
            "every session of a disabled user is revoked"
        );
    }
    let live: i64 = store
        .connection()
        .query_row(
            "SELECT COUNT(*) FROM sessions WHERE user_id = 'u-op' AND revoked_at IS NULL",
            [],
            |row| row.get(0),
        )
        .expect("count");
    assert_eq!(live, 0);
}

#[tokio::test]
async fn the_last_enabled_owner_cannot_be_demoted_or_disabled() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t1", "u-own", "owner@example.com", "owner");
    seed_user(&store, "t1", "u-own2", "second@example.com", "owner");
    let router = app.router(&owner);

    // With two enabled owners, disabling one is allowed...
    let response = send(
        &router,
        request(
            "PATCH",
            "/admin/authn/users/u-own2",
            Some(json!({ "disabled": true })),
            &owner,
        ),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(json_body(response).await["disabled"], true);

    // ...but the last remaining enabled owner cannot be demoted or disabled.
    for body in [json!({ "role": "operator" }), json!({ "disabled": true })] {
        let response = send(
            &router,
            request(
                "PATCH",
                "/admin/authn/users/u-own",
                Some(body.clone()),
                &owner,
            ),
        )
        .await;
        assert_eq!(response.status(), StatusCode::CONFLICT, "{body}");
        assert_eq!(json_body(response).await["error"], "conflict");
    }
}

/// Points the keys route (which reads `NEXUS_ACP_STATE_DIR`) at a scratch
/// directory, and puts the environment back afterwards.
///
/// One test in this binary owns the variable, so nothing else races it.
struct StateDir(PathBuf);

impl StateDir {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("nexus-gw-tenant-keys-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the scratch directory can be created");
        std::env::set_var("NEXUS_ACP_STATE_DIR", &dir);
        Self(dir)
    }
}

impl Drop for StateDir {
    fn drop(&mut self) {
        std::env::remove_var("NEXUS_ACP_STATE_DIR");
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[tokio::test]
async fn tenant_keys_serves_the_tenants_key_to_owners_only() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t1", "u-own", "owner@example.com", "owner");
    let operator = seed_session(&store, "t1", "u-op", "operator@example.com", "operator");
    let router = app.router(&owner);
    let scratch = StateDir::new();
    let tenant_dir = nexus_gateway::tenant_scope::TenantScope::for_tenant(&scratch.0, "t1")
        .expect("a safe tenant id")
        .directory()
        .to_path_buf();

    // Before any key exists the route says so instead of inventing one.
    let response = send(&router, request("GET", "/v1/tenant/keys", None, &owner)).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    // Another tenant's key is not served: only t1's own key counts.
    let other_dir = nexus_gateway::tenant_scope::TenantScope::for_tenant(&scratch.0, "t2")
        .expect("a safe tenant id")
        .directory()
        .to_path_buf();
    let other = nexus_acp_nexus::signing_key::load_or_create_signer(&other_dir)
        .expect("the other tenant's key can be created");
    assert_ne!(
        other.public_key_bytes(),
        nexus_acp_nexus::signing_key::load_or_create_signer(&tenant_dir)
            .expect("the tenant key can be created")
            .public_key_bytes()
    );

    // The key the tenant's receipts are signed with.
    let signer = nexus_acp_nexus::signing_key::load_or_create_signer(&tenant_dir)
        .expect("the tenant key can be loaded");
    let public_key = signer.public_key_bytes();

    let response = send(&router, request("GET", "/v1/tenant/keys", None, &owner)).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert_eq!(
        body["kid"],
        nexus_acp::compute_kid(&public_key),
        "the signer's kid, not a second format"
    );
    assert_eq!(
        body["fingerprint"],
        nexus_acp::encode_hex(&Sha256::digest(public_key))
    );
    assert_eq!(body["publicKey"], nexus_acp::encode_hex(&public_key));
    assert_eq!(body["scope"], "tenant");

    // Only the Owner: another role is forbidden, the shared token has no session.
    let response = send(
        &app.router(&operator),
        request("GET", "/v1/tenant/keys", None, &operator),
    )
    .await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    let response = send(
        &app.router("gateway-secret"),
        request("GET", "/v1/tenant/keys", None, "gateway-secret"),
    )
    .await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

    // An unreadable key is this side's fault, not a missing key.
    std::fs::write(
        tenant_dir.join(nexus_acp_nexus::signing_key::SIGNING_KEY_FILE),
        "not a key\n",
    )
    .expect("damage the key file");
    let response = send(&router, request("GET", "/v1/tenant/keys", None, &owner)).await;
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
}
