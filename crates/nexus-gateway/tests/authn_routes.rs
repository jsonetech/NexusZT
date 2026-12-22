//! Integration tests for the multi-tenant authentication routes
//! (`/v1/auth/register|login|logout|me`), the login rate limit, and the
//! session middleware with its role matrix.

use std::path::PathBuf;

use axum::{
    body::{to_bytes, Body},
    http::{
        header::{AUTHORIZATION, CONTENT_TYPE, RETRY_AFTER},
        Request, StatusCode,
    },
    middleware,
    response::Response,
    routing::get,
    Router,
};
use nexus_core::config::{AuthnConfig, Config};
use nexus_gateway::{
    authn::{
        context::{require_role, session_auth},
        roles::Role,
        sessions,
        store::AuthStore,
    },
    build_router, AppState,
};
use rusqlite::params;
use serde_json::{json, Value};
use tower::ServiceExt;

/// The password every registered user in these tests uses.
const PASSWORD: &str = "correct horse battery staple";

/// A gateway on its own temporary database.
///
/// `router` is declared before `_dir` on purpose: struct fields drop in
/// declaration order, so the SQLite connection is closed before the
/// directory is removed (Windows cannot delete an open database file).
struct TestApp {
    router: Router,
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
    /// `logout` and `me` sit behind the shared bearer middleware *and* read
    /// the session token from the same header, so the tests serve a router
    /// that accepts the session token as the shared one too (the legacy
    /// middleware is unchanged by design).
    fn router_with_gateway_token(&self, token: &str) -> Router {
        let mut config = Config::default();
        config.gateway.token = token.to_owned();
        config.authn = Some(AuthnConfig {
            database: Some(self.path.clone()),
        });
        build_router(AppState::new(config))
    }

    /// Application state over the same database, for routers built around
    /// individual middleware.
    fn state(&self) -> AppState {
        let mut config = Config::default();
        config.gateway.token = "gateway-secret".to_owned();
        config.authn = Some(AuthnConfig {
            database: Some(self.path.clone()),
        });
        AppState::new(config)
    }
}

fn test_app() -> TestApp {
    test_app_with(|_| {})
}

/// A gateway on its own temporary database, after `configure` adjusted the
/// default configuration (for example to open registration).
fn test_app_with(configure: impl FnOnce(&mut Config)) -> TestApp {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("tenants.sqlite3");
    let mut config = Config::default();
    config.gateway.token = "gateway-secret".to_owned();
    config.authn = Some(AuthnConfig {
        database: Some(path.clone()),
    });
    configure(&mut config);
    TestApp {
        router: build_router(AppState::new(config)),
        path,
        _dir: dir,
    }
}

fn json_request(
    method: &str,
    uri: &str,
    body: Value,
    token: Option<&str>,
    forwarded_for: Option<&str>,
) -> Request<Body> {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header(CONTENT_TYPE, "application/json");
    if let Some(token) = token {
        builder = builder.header(AUTHORIZATION, format!("Bearer {token}"));
    }
    if let Some(ip) = forwarded_for {
        builder = builder.header("x-forwarded-for", ip);
    }
    builder
        .body(Body::from(body.to_string()))
        .expect("test request should build")
}

fn bearer_request(method: &str, uri: &str, token: &str) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header(AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .expect("test request should build")
}

async fn json_body(response: Response) -> Value {
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body should be readable");
    serde_json::from_slice(&bytes).expect("body should be JSON")
}

async fn register(router: &Router, tenant: &str, email: &str, password: &str) -> Response {
    router
        .clone()
        .oneshot(json_request(
            "POST",
            "/v1/auth/register",
            json!({ "tenant_name": tenant, "email": email, "password": password }),
            None,
            None,
        ))
        .await
        .expect("register should respond")
}

async fn login(
    router: &Router,
    tenant: &str,
    email: &str,
    password: &str,
    forwarded_for: Option<&str>,
) -> Response {
    router
        .clone()
        .oneshot(json_request(
            "POST",
            "/v1/auth/login",
            json!({ "tenant": tenant, "email": email, "password": password }),
            None,
            forwarded_for,
        ))
        .await
        .expect("login should respond")
}

/// Registers the owner of `tenant` and returns `(tenant id, user id)`.
async fn register_owner(app: &TestApp, tenant: &str, email: &str) -> (String, String) {
    let response = register(&app.router, tenant, email, PASSWORD).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let body = json_body(response).await;
    (
        body["tenantId"].as_str().expect("tenantId").to_owned(),
        body["userId"].as_str().expect("userId").to_owned(),
    )
}

/// Login latency bench: the p99 must stay below 300 ms.
///
/// Ignored by default: it is a measurement, not a correctness check. Run it in
/// release mode, which is how the gateway is deployed (a debug build pays a
/// ~10x penalty inside Argon2id and is not representative):
/// `cargo test -p nexus-gateway --release --test authn_routes -- --ignored login_p99 --nocapture`.
/// The p99 is the nearest rank (with 100 samples it is the second slowest), so
/// a single scheduling hiccup does not fail the bound.
#[tokio::test]
#[ignore = "measurement: run explicitly with --ignored --release"]
async fn login_p99_stays_below_300_ms() {
    const SAMPLES: usize = 100;
    let app = test_app();
    let _ = register_owner(&app, "bench-tenant", "bench@example.com").await;
    let warmup = login(
        &app.router,
        "bench-tenant",
        "bench@example.com",
        PASSWORD,
        None,
    )
    .await;
    assert_eq!(warmup.status(), StatusCode::OK);
    let mut latencies = Vec::with_capacity(SAMPLES);
    for _ in 0..SAMPLES {
        let started = std::time::Instant::now();
        let response = login(
            &app.router,
            "bench-tenant",
            "bench@example.com",
            PASSWORD,
            None,
        )
        .await;
        latencies.push(started.elapsed());
        assert_eq!(response.status(), StatusCode::OK);
    }
    latencies.sort_unstable();
    let p99_rank = (SAMPLES as f64 * 0.99).ceil() as usize;
    let p99 = latencies[p99_rank - 1];
    let median = latencies[SAMPLES / 2];
    let max = latencies[SAMPLES - 1];
    println!("login p99 {p99:?} (median {median:?}, max {max:?}, {SAMPLES} samples)");
    assert!(
        p99 < std::time::Duration::from_millis(300),
        "login p99 {p99:?} >= 300 ms"
    );
}

#[tokio::test]
async fn register_creates_a_tenant_and_its_owner() {
    let app = test_app();
    let response = register(&app.router, "  Acme  ", "owner@example.com", PASSWORD).await;
    assert_eq!(response.status(), StatusCode::CREATED);

    let body = json_body(response).await;
    assert_eq!(body["role"], "owner");
    assert_eq!(body["email"], "owner@example.com");
    let tenant_id = body["tenantId"].as_str().expect("tenantId");
    let user_id = body["userId"].as_str().expect("userId");

    let store = app.store();
    let (name, tenant_of_user, email, role): (String, String, String, String) = store
        .connection()
        .query_row(
            "SELECT t.name, u.tenant_id, u.email, u.role \
             FROM users u JOIN tenants t ON t.id = u.tenant_id WHERE u.id = ?1",
            [user_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .expect("the owner row exists");
    assert_eq!(name, "Acme", "the tenant name is trimmed");
    assert_eq!(tenant_of_user, tenant_id);
    assert_eq!(email, "owner@example.com");
    assert_eq!(role, "owner");
}

#[tokio::test]
async fn register_rejects_invalid_input() {
    let app = test_app();
    for (tenant, email, password) in [
        ("   ", "owner@example.com", PASSWORD),
        ("Acme", "no-at-sign", PASSWORD),
        ("Acme", "owner@example.com", "too short"),
    ] {
        let response = register(&app.router, tenant, email, password).await;
        assert_eq!(
            response.status(),
            StatusCode::BAD_REQUEST,
            "{tenant:?} {email:?} {password:?}"
        );
    }
    // Nothing was written by a rejected registration.
    let tenants: i64 = app
        .store()
        .connection()
        .query_row("SELECT COUNT(*) FROM tenants", [], |row| row.get(0))
        .expect("count");
    assert_eq!(tenants, 0);
}

#[tokio::test]
async fn registration_is_closed_after_the_first_tenant() {
    let app = test_app();
    register_owner(&app, "Acme", "owner@example.com").await;
    let response = register(&app.router, "Other", "other@example.com", PASSWORD).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    let body = json_body(response).await;
    assert_eq!(body["error"], "registration_closed");
    assert!(body["detail"].is_string(), "the refusal explains itself");

    // The operator can open it explicitly.
    let open = test_app_with(|config| config.gateway.allow_registration = true);
    register_owner(&open, "Acme", "owner@example.com").await;
    register_owner(&open, "Other", "other@example.com").await;
}

/// A logged-in session token, asserted to exist.
async fn login_token(app: &TestApp, tenant: &str, email: &str) -> String {
    let response = login(&app.router, tenant, email, PASSWORD, None).await;
    assert_eq!(response.status(), StatusCode::OK);
    json_body(response).await["token"]
        .as_str()
        .expect("token")
        .to_owned()
}

/// `POST /v1/invitations` with `token`.
fn invite_request(token: &str, body: Value) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri("/v1/invitations")
        .header(AUTHORIZATION, format!("Bearer {token}"))
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .expect("request should build")
}

/// Creates an invitation as `owner_token` and returns its JSON.
async fn invite(app: &TestApp, owner_token: &str, email: &str, role: &str) -> Value {
    let response = app
        .router
        .clone()
        .oneshot(invite_request(
            owner_token,
            json!({ "email": email, "role": role }),
        ))
        .await
        .expect("invitations should respond");
    assert_eq!(response.status(), StatusCode::CREATED);
    json_body(response).await
}

#[tokio::test]
async fn an_invitation_admits_a_user_while_registration_is_closed() {
    let app = test_app();
    register_owner(&app, "Acme", "owner@example.com").await;
    let owner_token = login_token(&app, "Acme", "owner@example.com").await;

    let invitation = invite(&app, &owner_token, "invited@example.com", "verifier").await;
    let token = invitation["token"].as_str().expect("token").to_owned();
    assert!(token.starts_with("nxi_"), "{token}");
    let tenant_id = invitation["tenantId"]
        .as_str()
        .expect("tenantId")
        .to_owned();

    // The invited user registers into the existing tenant, with its role and
    // without naming the tenant again.
    let body =
        json!({ "email": "invited@example.com", "password": PASSWORD, "invitation_token": token });
    let response = app
        .router
        .clone()
        .oneshot(json_request("POST", "/v1/auth/register", body, None, None))
        .await
        .expect("register should respond");
    assert_eq!(response.status(), StatusCode::CREATED);
    let created = json_body(response).await;
    assert_eq!(created["tenantId"], tenant_id.as_str());
    assert_eq!(created["role"], "verifier");

    // The token is single use.
    let body =
        json!({ "email": "invited@example.com", "password": PASSWORD, "invitation_token": token });
    let response = app
        .router
        .clone()
        .oneshot(json_request("POST", "/v1/auth/register", body, None, None))
        .await
        .expect("register should respond");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(json_body(response).await["error"], "invalid_invitation");
}

#[tokio::test]
async fn an_invitation_for_another_email_is_refused_and_stays_usable() {
    let app = test_app();
    register_owner(&app, "Acme", "owner@example.com").await;
    let owner_token = login_token(&app, "Acme", "owner@example.com").await;
    let invitation = invite(&app, &owner_token, "invited@example.com", "auditor").await;
    let token = invitation["token"].as_str().expect("token").to_owned();

    let body =
        json!({ "email": "impostor@example.com", "password": PASSWORD, "invitation_token": token });
    let response = app
        .router
        .clone()
        .oneshot(json_request("POST", "/v1/auth/register", body, None, None))
        .await
        .expect("register should respond");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    // The refusal did not consume the invitation.
    let body =
        json!({ "email": "invited@example.com", "password": PASSWORD, "invitation_token": token });
    let response = app
        .router
        .clone()
        .oneshot(json_request("POST", "/v1/auth/register", body, None, None))
        .await
        .expect("register should respond");
    assert_eq!(response.status(), StatusCode::CREATED);
}

#[tokio::test]
async fn only_an_owner_creates_invitations() {
    let app = test_app();
    register_owner(&app, "Acme", "owner@example.com").await;
    let owner_token = login_token(&app, "Acme", "owner@example.com").await;
    invite(&app, &owner_token, "op@example.com", "operator").await;

    // The invited operator registers, then cannot invite.
    let invitation = invite(&app, &owner_token, "op2@example.com", "operator").await;
    let invite_token = invitation["token"].as_str().expect("token").to_owned();
    let body = json!({ "email": "op2@example.com", "password": PASSWORD, "invitation_token": invite_token });
    let response = app
        .router
        .clone()
        .oneshot(json_request("POST", "/v1/auth/register", body, None, None))
        .await
        .expect("register should respond");
    assert_eq!(response.status(), StatusCode::CREATED);

    let operator_token = login_token(&app, "Acme", "op2@example.com").await;
    let response = app
        .router
        .clone()
        .oneshot(invite_request(
            &operator_token,
            json!({ "email": "x@example.com", "role": "auditor" }),
        ))
        .await
        .expect("invitations should respond");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn login_resolves_the_tenant_by_id_slug_or_a_unique_name() {
    let app = test_app_with(|config| config.gateway.allow_registration = true);
    let (tenant_id, _) = register_owner(&app, "Acme", "one@example.com").await;
    register_owner(&app, "Acme", "two@example.com").await;

    let by_id = login(&app.router, &tenant_id, "one@example.com", PASSWORD, None).await;
    assert_eq!(by_id.status(), StatusCode::OK);
    // The first tenant keeps "acme"; the second is "acme-2".
    let by_slug = login(&app.router, "acme-2", "two@example.com", PASSWORD, None).await;
    assert_eq!(by_slug.status(), StatusCode::OK);

    // A shared name resolves to no tenant, never to the oldest one.
    let by_ambiguous_name = login(&app.router, "Acme", "one@example.com", PASSWORD, None).await;
    assert_eq!(by_ambiguous_name.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        json_body(by_ambiguous_name).await,
        json!({ "error": "invalid credentials" })
    );
}

#[tokio::test]
async fn a_wrong_password_is_unauthorized_and_counts_the_attempt() {
    let app = test_app();
    register_owner(&app, "Acme", "owner@example.com").await;

    let response = login(
        &app.router,
        "Acme",
        "owner@example.com",
        "wrong password",
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        json_body(response).await,
        json!({ "error": "invalid credentials" })
    );

    let attempts = |store: &AuthStore| -> i64 {
        store
            .connection()
            .query_row(
                "SELECT count FROM login_attempts WHERE ip = 'unknown' AND email = 'owner@example.com'",
                [],
                |row| row.get(0),
            )
            .expect("attempts row")
    };
    assert_eq!(attempts(&app.store()), 1);

    let response = login(
        &app.router,
        "Acme",
        "owner@example.com",
        "wrong password",
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(attempts(&app.store()), 2, "each failure increments the row");
}

#[tokio::test]
async fn an_unknown_tenant_is_the_same_401_as_a_wrong_password() {
    let app = test_app();
    register_owner(&app, "Acme", "owner@example.com").await;

    let response = login(&app.router, "Nobody", "owner@example.com", PASSWORD, None).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        json_body(response).await,
        json!({ "error": "invalid credentials" }),
        "no user enumeration: the body never says the tenant is unknown"
    );
}

#[tokio::test]
async fn the_sixth_failed_login_is_rate_limited_with_retry_after() {
    let app = test_app();
    register_owner(&app, "Acme", "owner@example.com").await;
    let ip = Some("203.0.113.9");

    for attempt in 1..=5 {
        let response = login(&app.router, "Acme", "owner@example.com", "wrong", ip).await;
        assert_eq!(
            response.status(),
            StatusCode::UNAUTHORIZED,
            "attempt {attempt}"
        );
    }

    let sixth = login(&app.router, "Acme", "owner@example.com", "wrong", ip).await;
    assert_eq!(sixth.status(), StatusCode::TOO_MANY_REQUESTS);
    let retry_after: u64 = sixth
        .headers()
        .get(RETRY_AFTER)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse().ok())
        .expect("a numeric Retry-After header");
    assert!((1..=900).contains(&retry_after), "{retry_after}");

    // The limit is checked before the password: even the right one is refused.
    let correct = login(&app.router, "Acme", "owner@example.com", PASSWORD, ip).await;
    assert_eq!(correct.status(), StatusCode::TOO_MANY_REQUESTS);

    // Another address does not reset the account: the window is also kept per
    // email, so a rotated X-Forwarded-For still meets the 429.
    let other = login(
        &app.router,
        "Acme",
        "owner@example.com",
        "wrong",
        Some("198.51.100.7"),
    )
    .await;
    assert_eq!(other.status(), StatusCode::TOO_MANY_REQUESTS);

    // Another account is a different bucket.
    let other_account = login(
        &app.router,
        "Acme",
        "someone@example.com",
        "wrong",
        Some("198.51.100.7"),
    )
    .await;
    assert_eq!(other_account.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_successful_login_clears_the_attempts_and_returns_a_token() {
    let app = test_app();
    register_owner(&app, "Acme", "owner@example.com").await;

    for _ in 0..2 {
        let response = login(&app.router, "Acme", "owner@example.com", "wrong", None).await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
    let response = login(&app.router, "Acme", "owner@example.com", PASSWORD, None).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    let token = body["token"].as_str().expect("token");
    assert!(token.starts_with(sessions::TOKEN_PREFIX));
    assert_eq!(body["role"], "owner");

    let store = app.store();
    let attempts: i64 = store
        .connection()
        .query_row("SELECT COUNT(*) FROM login_attempts", [], |row| row.get(0))
        .expect("count");
    assert_eq!(attempts, 0, "a success clears the window");
    let stored: i64 = store
        .connection()
        .query_row(
            "SELECT COUNT(*) FROM sessions WHERE token_hash = ?1",
            [sessions::hash_token(token)],
            |row| row.get(0),
        )
        .expect("count");
    assert_eq!(stored, 1, "only the token hash is stored");
}

#[tokio::test]
async fn login_resolves_the_tenant_by_id_or_name() {
    let app = test_app();
    let (tenant_id, _) = register_owner(&app, "Acme", "owner@example.com").await;

    let by_name = login(&app.router, "Acme", "owner@example.com", PASSWORD, None).await;
    assert_eq!(by_name.status(), StatusCode::OK);
    let by_id = login(&app.router, &tenant_id, "owner@example.com", PASSWORD, None).await;
    assert_eq!(by_id.status(), StatusCode::OK);
}

/// Registers and logs in through the public API, returning the session token.
async fn login_owner(app: &TestApp) -> String {
    register_owner(app, "Acme", "owner@example.com").await;
    let response = login(&app.router, "Acme", "owner@example.com", PASSWORD, None).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    body["token"].as_str().expect("token").to_owned()
}

#[tokio::test]
async fn me_returns_the_identity_of_the_session() {
    let app = test_app();
    let (tenant_id, user_id) = register_owner(&app, "Acme", "owner@example.com").await;
    let response = login(&app.router, "Acme", "owner@example.com", PASSWORD, None).await;
    assert_eq!(response.status(), StatusCode::OK);
    let token = json_body(response).await["token"]
        .as_str()
        .expect("token")
        .to_owned();

    let router = app.router_with_gateway_token(&token);
    let response = router
        .oneshot(bearer_request("GET", "/v1/auth/me", &token))
        .await
        .expect("me should respond");
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert_eq!(body["userId"], user_id.as_str());
    assert_eq!(body["tenantId"], tenant_id.as_str());
    assert_eq!(body["tenantName"], "Acme");
    assert_eq!(body["email"], "owner@example.com");
    assert_eq!(body["role"], "owner");
}

#[tokio::test]
async fn logout_revokes_the_session_and_me_then_fails() {
    let app = test_app();
    let token = login_owner(&app).await;
    let router = app.router_with_gateway_token(&token);

    let response = router
        .clone()
        .oneshot(bearer_request("POST", "/v1/auth/logout", &token))
        .await
        .expect("logout should respond");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let response = router
        .oneshot(bearer_request("GET", "/v1/auth/me", &token))
        .await
        .expect("me should respond");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn me_without_a_token_is_unauthorized() {
    let app = test_app();
    let request = Request::builder()
        .uri("/v1/auth/me")
        .header(AUTHORIZATION, "Bearer gateway-secret")
        .body(Body::empty())
        .expect("request should build");
    let response = app
        .router
        .oneshot(request)
        .await
        .expect("me should respond");
    assert_eq!(
        response.status(),
        StatusCode::UNAUTHORIZED,
        "the shared token is not a session token"
    );
    assert_eq!(
        json_body(response).await,
        json!({ "error": "unauthorized" })
    );
}

/// Expiry far beyond the test clock: a session seeded with it is live.
const FAR_FUTURE: &str = "2999-01-01T00:00:00Z";
/// Creation timestamp of seeded rows.
const CREATED: &str = "2026-01-01T00:00:00Z";

/// Seeds one tenant, one user with `role`, and a live session for it,
/// returning the plaintext session token.
fn seed_session(store: &AuthStore, tenant: &str, user: &str, email: &str, role: &str) -> String {
    let conn = store.connection();
    conn.execute(
        "INSERT INTO tenants (id, name, created_at) VALUES (?1, ?1, ?2) \
         ON CONFLICT(id) DO NOTHING",
        [tenant, CREATED],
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

/// The session row id behind `token`.
fn session_id(store: &AuthStore, token: &str) -> String {
    store
        .connection()
        .query_row(
            "SELECT id FROM sessions WHERE token_hash = ?1",
            [sessions::hash_token(token)],
            |row| row.get(0),
        )
        .expect("session row")
}

/// Roles admitted by the test-only guarded route.
const OWNER_ONLY: &[Role] = &[Role::Owner];

/// A minimal router carrying only the session middleware and an
/// Owner-guarded route.
fn owner_only_router(state: AppState) -> Router {
    Router::new()
        .route("/owner-only", get(|| async { StatusCode::OK }))
        .route_layer(middleware::from_fn(require_role(OWNER_ONLY)))
        .layer(middleware::from_fn_with_state(state, session_auth))
}

#[tokio::test]
async fn a_request_without_a_token_is_unauthorized() {
    let app = test_app();
    let request = Request::builder()
        .uri("/v1/auth/me")
        .body(Body::empty())
        .expect("request should build");
    let response = app
        .router
        .oneshot(request)
        .await
        .expect("me should respond");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_token_without_the_session_prefix_is_unauthorized() {
    let app = test_app();
    for token in ["not-a-session-token", "nxs_not-a-real-token"] {
        let router = app.router_with_gateway_token(token);
        let response = router
            .oneshot(bearer_request("GET", "/v1/auth/me", token))
            .await
            .expect("me should respond");
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{token}");
        assert_eq!(
            json_body(response).await,
            json!({ "error": "unauthorized" }),
            "{token}"
        );
    }
}

#[tokio::test]
async fn an_expired_session_is_unauthorized() {
    let app = test_app();
    let store = app.store();
    let token = seed_session(&store, "t1", "u1", "user@example.com", "owner");
    store
        .touch_session(&session_id(&store, &token), CREATED, "2000-01-01T00:00:00Z")
        .expect("expire the session");

    let router = app.router_with_gateway_token(&token);
    let response = router
        .oneshot(bearer_request("GET", "/v1/auth/me", &token))
        .await
        .expect("me should respond");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        json_body(response).await,
        json!({ "error": "unauthorized" })
    );
}

#[tokio::test]
async fn a_revoked_session_is_unauthorized() {
    let app = test_app();
    let store = app.store();
    let token = seed_session(&store, "t1", "u1", "user@example.com", "owner");
    store
        .revoke_session(&session_id(&store, &token), CREATED)
        .expect("revoke");

    let router = app.router_with_gateway_token(&token);
    let response = router
        .oneshot(bearer_request("GET", "/v1/auth/me", &token))
        .await
        .expect("me should respond");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_disabled_user_session_is_unauthorized() {
    let app = test_app();
    let store = app.store();
    let token = seed_session(&store, "t1", "u1", "user@example.com", "owner");
    store
        .connection()
        .execute("UPDATE users SET disabled = 1 WHERE id = 'u1'", [])
        .expect("disable the user");

    let router = app.router_with_gateway_token(&token);
    let response = router
        .oneshot(bearer_request("GET", "/v1/auth/me", &token))
        .await
        .expect("me should respond");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn me_returns_the_identity_the_middleware_resolved() {
    let app = test_app();
    let store = app.store();
    let token = seed_session(&store, "beta", "u-aud", "auditor@example.com", "auditor");

    let router = app.router_with_gateway_token(&token);
    let response = router
        .oneshot(bearer_request("GET", "/v1/auth/me", &token))
        .await
        .expect("me should respond");
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert_eq!(body["userId"], "u-aud");
    assert_eq!(body["tenantId"], "beta");
    assert_eq!(body["tenantName"], "beta");
    assert_eq!(body["email"], "auditor@example.com");
    assert_eq!(body["role"], "auditor");

    // The accepted request touched the session: the seeded far-future expiry
    // moved to one idle TTL from now.
    let expires_at: String = store
        .connection()
        .query_row(
            "SELECT expires_at FROM sessions WHERE token_hash = ?1",
            [sessions::hash_token(&token)],
            |row| row.get(0),
        )
        .expect("session row");
    assert_ne!(expires_at, FAR_FUTURE);
}

#[tokio::test]
async fn an_owner_only_route_forbids_an_auditor_and_admits_an_owner() {
    let app = test_app();
    let store = app.store();
    let auditor = seed_session(&store, "t1", "u-aud", "auditor@example.com", "auditor");
    let owner = seed_session(&store, "t1", "u-own", "owner@example.com", "owner");
    let router = owner_only_router(app.state());

    let response = router
        .clone()
        .oneshot(bearer_request("GET", "/owner-only", &auditor))
        .await
        .expect("owner-only should respond");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(json_body(response).await, json!({ "error": "forbidden" }));

    let response = router
        .oneshot(bearer_request("GET", "/owner-only", &owner))
        .await
        .expect("owner-only should respond");
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn an_unknown_role_in_the_database_is_rejected_not_defaulted() {
    let app = test_app();
    let store = app.store();
    let conn = store.connection();
    // The schema CHECK refuses 'root'; ignore it to simulate a corrupted row.
    conn.execute_batch("PRAGMA ignore_check_constraints = ON;")
        .expect("ignore the CHECK constraint");
    conn.execute(
        "INSERT INTO tenants (id, name, created_at) VALUES ('t1', 't1', ?1)",
        [CREATED],
    )
    .expect("insert tenant");
    conn.execute(
        "INSERT INTO users (id, tenant_id, email, password_hash, role, created_at) \
         VALUES ('u1', 't1', 'user@example.com', 'hash', 'root', ?1)",
        [CREATED],
    )
    .expect("insert a role outside the CHECK list");
    let token = sessions::generate_token();
    store
        .create_session("u1", &sessions::hash_token(&token), CREATED, FAR_FUTURE)
        .expect("create session");

    let router = app.router_with_gateway_token(&token);
    let response = router
        .oneshot(bearer_request("GET", "/v1/auth/me", &token))
        .await
        .expect("me should respond");
    assert_eq!(
        response.status(),
        StatusCode::UNAUTHORIZED,
        "an unknown role is refused, not defaulted to a known one"
    );
    assert_eq!(
        json_body(response).await,
        json!({ "error": "unauthorized" })
    );
}

#[tokio::test]
async fn a_session_token_passes_the_bearer_middleware_with_a_different_gateway_token() {
    let app = test_app();
    let token = login_owner(&app).await;
    // The configured shared token is "gateway-secret": the session is a
    // different credential, accepted by the bearer middleware on its own.
    assert_ne!(token, "gateway-secret");

    // A tenant session reaches a tenant-plane route...
    let response = app
        .router
        .clone()
        .oneshot(bearer_request("GET", "/v1/models", &token))
        .await
        .expect("models should respond");
    assert_eq!(response.status(), StatusCode::OK);

    // ...but never the operator plane, whatever its role (R0.1: this used to
    // read /metrics as 200; a tenant session is now refused there).
    let response = app
        .router
        .clone()
        .oneshot(bearer_request("GET", "/metrics", &token))
        .await
        .expect("metrics should respond");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    // A token with the session prefix that no live session backs is refused.
    let response = app
        .router
        .clone()
        .oneshot(bearer_request("GET", "/metrics", "nxs_not-a-real-token"))
        .await
        .expect("metrics should respond");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

    // The static token keeps working exactly as before.
    let response = app
        .router
        .clone()
        .oneshot(bearer_request("GET", "/metrics", "gateway-secret"))
        .await
        .expect("metrics should respond");
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn without_an_authn_store_the_static_token_works_and_session_tokens_are_rejected() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut config = Config::default();
    config.gateway.token = "gateway-secret".to_owned();
    // A directory can never be opened as the SQLite database, so the store is
    // unavailable exactly like a failed open at startup.
    config.authn = Some(AuthnConfig {
        database: Some(dir.path().to_path_buf()),
    });
    let state = AppState::new(config);
    assert!(state.authn.is_none(), "the store cannot be opened");
    let router = build_router(state);

    let response = router
        .clone()
        .oneshot(bearer_request("GET", "/metrics", "gateway-secret"))
        .await
        .expect("metrics should respond");
    assert_eq!(
        response.status(),
        StatusCode::OK,
        "the legacy token path is unchanged"
    );

    let response = router
        .oneshot(bearer_request("GET", "/metrics", "nxs_0123456789abcdef"))
        .await
        .expect("metrics should respond");
    assert_eq!(
        response.status(),
        StatusCode::UNAUTHORIZED,
        "without a store a session token fails closed"
    );
}
