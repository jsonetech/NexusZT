//! Integration tests for the industry profile routes (`/v1/profile`,
//! `/v1/profile/catalog`, `/admin/tenants/{id}/profile`): the legacy shape, the
//! catalog, Owner-only switching and tenant scoping.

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
use tower::ServiceExt;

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

/// Seeds a user and one live session for it, returning the session token.
fn seed_session(store: &AuthStore, tenant: &str, user: &str, email: &str, role: &str) -> String {
    seed_user(store, tenant, user, email, role);
    let token = sessions::generate_token();
    store
        .create_session(user, &sessions::hash_token(&token), CREATED, FAR_FUTURE)
        .expect("create session");
    token
}

#[tokio::test]
async fn profile_routes_without_a_session_are_unauthorized() {
    let app = test_app();
    let router = app.router("gateway-secret");
    for (method, uri, body) in [
        ("GET", "/v1/profile", None),
        ("GET", "/v1/profile/catalog", None),
        (
            "PUT",
            "/admin/tenants/t1/profile",
            Some(json!({ "profile_id": "haccp" })),
        ),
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
async fn a_tenant_without_a_profile_gets_the_legacy_shape() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t1", "u-own", "owner@example.com", "owner");
    let operator = seed_session(&store, "t1", "u-op", "operator@example.com", "operator");

    // Every role may read the active profile.
    for token in [&owner, &operator] {
        let response = send(
            &app.router(token),
            request("GET", "/v1/profile", None, token),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            json_body(response).await,
            json!({ "profileId": null, "legacy": true, "profile": null }),
            "no profile is a normal state, answered explicitly"
        );
    }
}

#[tokio::test]
async fn an_owner_activates_a_profile_and_reads_it_back() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t1", "u-own", "owner@example.com", "owner");
    let router = app.router(&owner);

    let response = send(
        &router,
        request(
            "PUT",
            "/admin/tenants/t1/profile",
            Some(json!({ "profile_id": "haccp" })),
            &owner,
        ),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert_eq!(body["profileId"], "haccp");
    assert_eq!(body["legacy"], false);
    assert_eq!(body["profile"]["id"], "haccp");
    assert_eq!(body["profile"]["name"], "HACCP / professional kitchen");

    // The tenant row holds it...
    assert_eq!(
        store.get_profile("t1").expect("get"),
        Some("haccp".to_owned())
    );
    // ...and the read route composes from it.
    let response = send(&router, request("GET", "/v1/profile", None, &owner)).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert_eq!(body["profileId"], "haccp");
    assert_eq!(body["legacy"], false);
    assert_eq!(body["profile"]["vocabulary"]["receipt"], "Sanitary record");
    assert_eq!(
        body["profile"]["ui"]["home"][0]["widget"], "capture.quick",
        "home entries keep their order and shape"
    );

    // Switching again replaces it.
    let response = send(
        &router,
        request(
            "PUT",
            "/admin/tenants/t1/profile",
            Some(json!({ "profile_id": "ai-act" })),
            &owner,
        ),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        store.get_profile("t1").expect("get"),
        Some("ai-act".to_owned())
    );
}

#[tokio::test]
async fn only_an_owner_can_set_the_profile() {
    let app = test_app();
    let store = app.store();
    let operator = seed_session(&store, "t1", "u-op", "operator@example.com", "operator");
    let router = app.router(&operator);

    let response = send(
        &router,
        request(
            "PUT",
            "/admin/tenants/t1/profile",
            Some(json!({ "profile_id": "haccp" })),
            &operator,
        ),
    )
    .await;
    assert_eq!(
        response.status(),
        StatusCode::FORBIDDEN,
        "the Owner guard runs before the handler"
    );
    assert_eq!(json_body(response).await, json!({ "error": "forbidden" }));
    assert_eq!(store.get_profile("t1").expect("get"), None);
}

#[tokio::test]
async fn setting_another_tenants_profile_is_forbidden() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t1", "u-own", "owner@example.com", "owner");
    seed_user(&store, "t2", "u-out", "outsider@example.com", "owner");
    let router = app.router(&owner);

    let response = send(
        &router,
        request(
            "PUT",
            "/admin/tenants/t2/profile",
            Some(json!({ "profile_id": "haccp" })),
            &owner,
        ),
    )
    .await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(json_body(response).await, json!({ "error": "forbidden" }));
    assert_eq!(
        store.get_profile("t2").expect("get"),
        None,
        "the other tenant is untouched"
    );
}

#[tokio::test]
async fn an_unknown_profile_id_is_a_bad_request() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t1", "u-own", "owner@example.com", "owner");
    let router = app.router(&owner);

    for profile_id in ["iso-9001", "", "HACCP"] {
        let response = send(
            &router,
            request(
                "PUT",
                "/admin/tenants/t1/profile",
                Some(json!({ "profile_id": profile_id })),
                &owner,
            ),
        )
        .await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{profile_id:?}");
        assert_eq!(json_body(response).await["error"], "invalid_request");
    }
    assert_eq!(store.get_profile("t1").expect("get"), None);
}

#[tokio::test]
async fn the_catalog_lists_both_shipped_profiles() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t1", "u-own", "owner@example.com", "owner");
    let router = app.router(&owner);

    let response = send(&router, request("GET", "/v1/profile/catalog", None, &owner)).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    let profiles = body["profiles"].as_array().expect("a JSON array");
    let ids: Vec<&str> = profiles
        .iter()
        .map(|profile| profile["id"].as_str().expect("id"))
        .collect();
    assert_eq!(ids, ["ai-act", "haccp"], "ordered by id");
    for profile in profiles {
        for section in ["questions", "capabilities", "ui", "payload_schemas"] {
            assert!(
                !profile[section].is_null(),
                "{section} of {}",
                profile["id"]
            );
        }
    }
    let by_id: std::collections::BTreeMap<&str, &Value> = profiles
        .iter()
        .map(|profile| (profile["id"].as_str().expect("id"), profile))
        .collect();
    assert_eq!(by_id["haccp"]["vocabulary"]["receipt"], "Sanitary record");
    assert_eq!(by_id["ai-act"]["vocabulary"]["receipt"], "Decision record");
    assert_ne!(
        by_id["haccp"]["ui"]["home"], by_id["ai-act"]["ui"]["home"],
        "each profile composes its own home"
    );
}
