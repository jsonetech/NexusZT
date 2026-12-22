//! Integration tests for the layout engine routes (`/v1/ui/layout` and its
//! `/reset`, `/export` and `/import` siblings): resolution precedence
//! (user > role > profile), locks and required entries, the validator codes,
//! cross-tenant isolation and the oversized layout.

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
    serde_json::from_slice(&bytes).expect("body should be JSON")
}

/// A user of `tenant` with a live session.
struct Caller {
    token: String,
    user_id: String,
}

/// Inserts a tenant (once) and one user with `role`, plus a live session.
fn seed_caller(store: &AuthStore, tenant: &str, user: &str, email: &str, role: &str) -> Caller {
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
    Caller {
        token,
        user_id: user.to_owned(),
    }
}

/// Activates `profile_id` for `tenant`.
fn set_profile(store: &AuthStore, tenant: &str, profile_id: &str) {
    store
        .set_profile(tenant, Some(profile_id))
        .expect("set profile");
}

/// One desktop widget entry.
fn widget(id: &str, x: u32, y: u32, w: u32, h: u32) -> Value {
    json!({ "widgetId": id, "x": x, "y": y, "w": w, "h": h })
}

/// A layout document of `breakpoint` with `widgets`.
fn document(breakpoint: &str, widgets: Vec<Value>) -> Value {
    json!({ "layoutVersion": 1, "breakpoint": breakpoint, "widgets": widgets })
}

/// Seeds the tenant's role layout from a document.
fn seed_role_layout(store: &AuthStore, tenant: &str, role: &str, layout: &Value) {
    store
        .put_role_layout(tenant, role, &layout.to_string())
        .expect("put role layout");
}

/// Seeds one user layout directly (bypassing the validator), as an older
/// client or a profile downgrade would have left it.
fn seed_user_layout(store: &AuthStore, user: &str, profile: &str, layout: &Value) {
    store
        .put_user_layout(
            user,
            profile,
            layout["breakpoint"].as_str().expect("breakpoint"),
            &layout.to_string(),
            CREATED,
        )
        .expect("put user layout");
}

/// The widget ids of a resolved answer.
fn ids(body: &Value) -> Vec<&str> {
    body["layout"]["widgets"]
        .as_array()
        .expect("widgets")
        .iter()
        .map(|widget| widget["widgetId"].as_str().expect("widgetId"))
        .collect()
}

/// Asserts the exact error body of a rejected save.
fn assert_error(body: &Value, error: &str, field: &str) {
    assert_eq!(body["error"], error, "{body}");
    assert_eq!(body["field"], field, "{body}");
}

#[tokio::test]
async fn without_a_session_every_layout_route_is_unauthorized() {
    let app = test_app();
    let router = app.router("gateway-secret");
    let layout = document("desktop", vec![]);
    for (method, uri, body) in [
        ("GET", "/v1/ui/layout", None),
        ("PUT", "/v1/ui/layout", Some(&layout)),
        ("POST", "/v1/ui/layout/reset", None),
        ("GET", "/v1/ui/layout/export", None),
        ("PUT", "/v1/ui/layout/import", Some(&layout)),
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
async fn a_tenant_without_a_profile_keeps_the_legacy_shape() {
    let app = test_app();
    let store = app.store();
    let owner = seed_caller(&store, "t1", "u-own", "owner@example.com", "owner");
    let router = app.router(&owner.token);
    let layout = document("desktop", vec![widget("history.table", 0, 0, 8, 6)]);

    let response = send(&router, request("GET", "/v1/ui/layout", None, &owner.token)).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        json_body(response).await,
        json!({
            "profileId": null,
            "legacy": true,
            "breakpoint": "desktop",
            "source": null,
            "layout": null,
            "hidden": [],
        })
    );

    // Nothing to validate a write against, so the writing routes refuse.
    for (method, uri, body) in [
        ("PUT", "/v1/ui/layout", Some(&layout)),
        (
            "PUT",
            "/v1/ui/layout/import",
            Some(&json!({ "layoutVersion": 1, "breakpoint": "desktop", "widgets": [] })),
        ),
        ("POST", "/v1/ui/layout/reset", None),
        ("GET", "/v1/ui/layout/export", None),
    ] {
        let response = send(&router, request(method, uri, body, &owner.token)).await;
        assert_eq!(response.status(), StatusCode::CONFLICT, "{method} {uri}");
        assert_eq!(
            json_body(response).await,
            json!({ "error": "profile_required" })
        );
    }
}

#[tokio::test]
async fn the_profile_default_composes_the_home() {
    let app = test_app();
    let store = app.store();
    let owner = seed_caller(&store, "t1", "u-own", "owner@example.com", "owner");
    set_profile(&store, "t1", "haccp");
    let router = app.router(&owner.token);

    let response = send(&router, request("GET", "/v1/ui/layout", None, &owner.token)).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert_eq!(body["profileId"], "haccp");
    assert_eq!(body["legacy"], false);
    assert_eq!(body["breakpoint"], "desktop");
    assert_eq!(body["source"], "profile");
    assert_eq!(body["layout"]["layoutVersion"], 1);
    assert_eq!(body["hidden"], json!([]));
    assert_eq!(
        ids(&body),
        [
            "capture.quick",
            "seal.form",
            "history.table",
            "verify.upload"
        ],
        "the HACCP home order"
    );
    let first = &body["layout"]["widgets"][0];
    assert_eq!(
        (first["x"].as_u64(), first["y"].as_u64()),
        (Some(0), Some(0))
    );
    assert_eq!(
        first["config"],
        json!({ "schemaId": "haccp.temperature.v1" }),
        "a configured home entry binds its schema"
    );

    // tablet keeps only the order: no grid fields.
    let response = send(
        &router,
        request("GET", "/v1/ui/layout?breakpoint=tablet", None, &owner.token),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert_eq!(body["breakpoint"], "tablet");
    for widget in body["layout"]["widgets"].as_array().expect("widgets") {
        assert!(widget.get("x").is_none(), "{widget}");
    }
}

#[tokio::test]
async fn an_explicit_profile_composes_that_profile() {
    let app = test_app();
    let store = app.store();
    let owner = seed_caller(&store, "t1", "u-own", "owner@example.com", "owner");
    set_profile(&store, "t1", "haccp");
    let router = app.router(&owner.token);

    let response = send(
        &router,
        request("GET", "/v1/ui/layout?profile_id=ai-act", None, &owner.token),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert_eq!(body["profileId"], "ai-act");
    assert_eq!(ids(&body)[0], "seal.form", "the ai-act home");

    let response = send(
        &router,
        request(
            "GET",
            "/v1/ui/layout?profile_id=iso-9001",
            None,
            &owner.token,
        ),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(json_body(response).await["error"], "invalid_request");
}

#[tokio::test]
async fn an_unknown_breakpoint_is_a_bad_request() {
    let app = test_app();
    let store = app.store();
    let owner = seed_caller(&store, "t1", "u-own", "owner@example.com", "owner");
    let router = app.router(&owner.token);
    let response = send(
        &router,
        request("GET", "/v1/ui/layout?breakpoint=watch", None, &owner.token),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(json_body(response).await["error"], "invalid_request");
}

#[tokio::test]
async fn the_user_layout_wins_over_the_role_and_the_profile() {
    let app = test_app();
    let store = app.store();
    let operator = seed_caller(&store, "t1", "u-op", "operator@example.com", "operator");
    set_profile(&store, "t1", "haccp");
    seed_role_layout(
        &store,
        "t1",
        "operator",
        &document("desktop", vec![widget("seal.form", 0, 0, 8, 8)]),
    );
    let router = app.router(&operator.token);

    // No user layout yet: the role layout applies.
    let response = send(
        &router,
        request("GET", "/v1/ui/layout", None, &operator.token),
    )
    .await;
    let body = json_body(response).await;
    assert_eq!(body["source"], "role");
    assert_eq!(ids(&body), ["seal.form"]);

    // Save a user layout: it wins.
    let user = document("desktop", vec![widget("history.table", 0, 0, 8, 6)]);
    let response = send(
        &router,
        request("PUT", "/v1/ui/layout", Some(&user), &operator.token),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(json_body(response).await["source"], "user");

    let response = send(
        &router,
        request("GET", "/v1/ui/layout", None, &operator.token),
    )
    .await;
    let body = json_body(response).await;
    assert_eq!(body["source"], "user");
    assert_eq!(ids(&body), ["history.table"]);
}

#[tokio::test]
async fn a_role_lock_overrides_the_user_position() {
    let app = test_app();
    let store = app.store();
    let operator = seed_caller(&store, "t1", "u-op", "operator@example.com", "operator");
    set_profile(&store, "t1", "haccp");

    let mut locked = widget("seal.form", 0, 0, 8, 8);
    locked["locked"] = json!(true);
    seed_role_layout(&store, "t1", "operator", &document("desktop", vec![locked]));
    let router = app.router(&operator.token);

    let user = document("desktop", vec![widget("seal.form", 4, 0, 8, 8)]);
    let response = send(
        &router,
        request("PUT", "/v1/ui/layout", Some(&user), &operator.token),
    )
    .await;
    assert_eq!(
        response.status(),
        StatusCode::BAD_REQUEST,
        "moving a locked widget is refused at save time"
    );
    let body = json_body(response).await;
    assert_error(&body, "LAYOUT_INVALID", "widgets[0]");
    assert_eq!(body["code"], "locked");

    // A layout saved before the lock existed is corrected on read.
    seed_user_layout(
        &store,
        &operator.user_id,
        "haccp",
        &document("desktop", vec![widget("seal.form", 4, 0, 8, 8)]),
    );
    let response = send(
        &router,
        request("GET", "/v1/ui/layout", None, &operator.token),
    )
    .await;
    let body = json_body(response).await;
    assert_eq!(body["layout"]["widgets"][0]["x"], 0, "the lock wins");
    assert_eq!(body["layout"]["widgets"][0]["locked"], true);
}

#[tokio::test]
async fn a_required_role_widget_is_merged_and_cannot_be_removed() {
    let app = test_app();
    let store = app.store();
    let auditor = seed_caller(&store, "t1", "u-aud", "auditor@example.com", "auditor");
    set_profile(&store, "t1", "haccp");

    let mut required = widget("verify.upload", 0, 8, 6, 5);
    required["required"] = json!(true);
    seed_role_layout(
        &store,
        "t1",
        "auditor",
        &document("desktop", vec![required]),
    );
    let router = app.router(&auditor.token);

    // Removing it is refused...
    let without = document("desktop", vec![widget("history.table", 0, 0, 8, 6)]);
    let response = send(
        &router,
        request("PUT", "/v1/ui/layout", Some(&without), &auditor.token),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = json_body(response).await;
    assert_error(&body, "LAYOUT_INVALID", "widgets");
    assert_eq!(body["code"], "required");

    // ...and a layout that predates the rule gets it merged in.
    seed_user_layout(
        &store,
        &auditor.user_id,
        "haccp",
        &document("desktop", vec![widget("history.table", 0, 0, 8, 6)]),
    );
    let response = send(
        &router,
        request("GET", "/v1/ui/layout", None, &auditor.token),
    )
    .await;
    let body = json_body(response).await;
    assert_eq!(ids(&body), ["history.table", "verify.upload"]);
    assert_eq!(body["layout"]["widgets"][1]["required"], true);
}

#[tokio::test]
async fn unavailable_widgets_are_hidden_with_a_reason() {
    let app = test_app();
    let store = app.store();
    let operator = seed_caller(&store, "t1", "u-op", "operator@example.com", "operator");
    set_profile(&store, "t1", "haccp");

    // audit.export needs a capability HACCP does not enable; seeded directly
    // as an older client or a profile downgrade would leave it.
    seed_user_layout(
        &store,
        &operator.user_id,
        "haccp",
        &document(
            "desktop",
            vec![
                widget("history.table", 0, 0, 8, 6),
                widget("audit.export", 8, 0, 4, 5),
            ],
        ),
    );
    let router = app.router(&operator.token);

    let response = send(
        &router,
        request("GET", "/v1/ui/layout", None, &operator.token),
    )
    .await;
    let body = json_body(response).await;
    assert_eq!(ids(&body), ["history.table"]);
    assert_eq!(
        body["hidden"],
        json!([{ "widgetId": "audit.export", "reason": "capability_not_enabled" }])
    );

    // The profile default hides what the role cannot render: verify.upload
    // is in the HACCP home but not for an Operator.
    let response = send(
        &router,
        request("POST", "/v1/ui/layout/reset", None, &operator.token),
    )
    .await;
    let body = json_body(response).await;
    assert_eq!(body["source"], "profile");
    assert!(body["hidden"]
        .as_array()
        .expect("hidden")
        .iter()
        .any(|hidden| hidden["widgetId"] == "verify.upload"
            && hidden["reason"] == "role_not_admitted"));
}

#[tokio::test]
async fn a_saved_layout_round_trips_and_reset_returns_to_the_role() {
    let app = test_app();
    let store = app.store();
    let operator = seed_caller(&store, "t1", "u-op", "operator@example.com", "operator");
    set_profile(&store, "t1", "haccp");
    seed_role_layout(
        &store,
        "t1",
        "operator",
        &document("desktop", vec![widget("seal.form", 0, 0, 8, 8)]),
    );
    let router = app.router(&operator.token);

    let user = document("desktop", vec![widget("history.table", 0, 0, 8, 6)]);
    let response = send(
        &router,
        request("PUT", "/v1/ui/layout", Some(&user), &operator.token),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let saved = store
        .get_user_layout(&operator.user_id, "haccp", "desktop")
        .expect("get")
        .expect("stored");
    assert!(!saved.updated_at.is_empty(), "the write timestamps the row");

    let response = send(
        &router,
        request("POST", "/v1/ui/layout/reset", None, &operator.token),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert_eq!(body["source"], "role");
    assert_eq!(ids(&body), ["seal.form"]);
    assert_eq!(
        store
            .get_user_layout(&operator.user_id, "haccp", "desktop")
            .expect("get"),
        None,
        "reset deletes the row"
    );
}

#[tokio::test]
async fn export_import_clones_a_layout_between_users() {
    let app = test_app();
    let store = app.store();
    let first = seed_caller(&store, "t1", "u1", "first@example.com", "owner");
    let second = seed_caller(&store, "t1", "u2", "second@example.com", "owner");
    set_profile(&store, "t1", "haccp");
    let router = app.router(&first.token);

    let layout = document("desktop", vec![widget("history.table", 0, 0, 8, 6)]);
    let response = send(
        &router,
        request("PUT", "/v1/ui/layout", Some(&layout), &first.token),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);

    let response = send(
        &router,
        request("GET", "/v1/ui/layout/export", None, &first.token),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let exported = json_body(response).await;
    assert_eq!(exported["layoutVersion"], 1);
    assert_eq!(exported["breakpoint"], "desktop");

    let response = send(
        &router,
        request(
            "PUT",
            "/v1/ui/layout/import",
            Some(&exported),
            &second.token,
        ),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(json_body(response).await["source"], "user");

    let response = send(
        &router,
        request("GET", "/v1/ui/layout", None, &second.token),
    )
    .await;
    let body = json_body(response).await;
    assert_eq!(body["source"], "user");
    assert_eq!(ids(&body), ["history.table"]);
}

#[tokio::test]
async fn layouts_are_isolated_between_tenants() {
    let app = test_app();
    let store = app.store();
    let insider = seed_caller(&store, "t1", "u1", "insider@example.com", "owner");
    let outsider = seed_caller(&store, "t2", "u2", "outsider@example.com", "owner");
    set_profile(&store, "t1", "haccp");
    set_profile(&store, "t2", "haccp");
    seed_role_layout(
        &store,
        "t1",
        "owner",
        &document("desktop", vec![widget("seal.form", 0, 0, 8, 8)]),
    );
    let router = app.router(&insider.token);

    let layout = document("desktop", vec![widget("history.table", 0, 0, 8, 6)]);
    send(
        &router,
        request("PUT", "/v1/ui/layout", Some(&layout), &insider.token),
    )
    .await;

    // Another tenant sees neither the user layout nor the role layout.
    let response = send(
        &router,
        request("GET", "/v1/ui/layout", None, &outsider.token),
    )
    .await;
    let body = json_body(response).await;
    assert_eq!(body["source"], "profile");
    assert_eq!(ids(&body)[0], "capture.quick");
}

#[tokio::test]
async fn a_save_is_validated_against_the_registry() {
    let app = test_app();
    let store = app.store();
    let owner = seed_caller(&store, "t1", "u1", "owner@example.com", "owner");
    set_profile(&store, "t1", "haccp");
    let router = app.router(&owner.token);

    let cases = [
        (
            document("desktop", vec![widget("haccp.temperature", 0, 0, 4, 4)]),
            "LAYOUT_INVALID",
            "widgets[0].widgetId",
            "unknown_widget",
        ),
        (
            document(
                "desktop",
                vec![
                    widget("history.table", 0, 0, 8, 6),
                    widget("history.table", 8, 0, 4, 3),
                ],
            ),
            "LAYOUT_INVALID",
            "widgets[1].widgetId",
            "duplicate",
        ),
        (
            json!({ "layoutVersion": 2, "breakpoint": "desktop", "widgets": [] }),
            "LAYOUT_INVALID",
            "layoutVersion",
            "version",
        ),
        (
            json!({ "layoutVersion": 1, "breakpoint": "desktop", "widgets": [], "allowedWidgets": [] }),
            "LAYOUT_INVALID",
            "allowedWidgets",
            "forbidden",
        ),
    ];
    for (body, error, field, code) in cases {
        let response = send(
            &router,
            request("PUT", "/v1/ui/layout", Some(&body), &owner.token),
        )
        .await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{body}");
        let answer = json_body(response).await;
        assert_error(&answer, error, field);
        assert_eq!(answer["code"], code, "{answer}");
    }
    assert_eq!(
        store
            .get_user_layout(&owner.user_id, "haccp", "desktop")
            .expect("get"),
        None,
        "a rejected layout is never persisted"
    );
}

#[tokio::test]
async fn a_save_is_gated_by_capability_role_and_allowed_widgets() {
    let app = test_app();
    let store = app.store();
    let owner = seed_caller(&store, "t1", "u1", "owner@example.com", "owner");
    let verifier = seed_caller(&store, "t1", "u2", "verifier@example.com", "verifier");
    set_profile(&store, "t1", "haccp");
    seed_role_layout(
        &store,
        "t1",
        "owner",
        &json!({
            "layoutVersion": 1,
            "breakpoint": "desktop",
            "widgets": [],
            "allowedWidgets": ["history.table"],
        }),
    );
    let router = app.router(&owner.token);

    let cases = [
        (
            &owner.token,
            document("desktop", vec![widget("audit.export", 0, 0, 6, 5)]),
            "capability_not_enabled",
            "audit.export",
        ),
        (
            &verifier.token,
            document("desktop", vec![widget("seal.form", 0, 0, 8, 8)]),
            "role_not_admitted",
            "seal.form",
        ),
        (
            &owner.token,
            document("desktop", vec![widget("export.button", 0, 0, 3, 2)]),
            "not_in_allowed_widgets",
            "export.button",
        ),
    ];
    for (token, body, reason, widget_id) in cases {
        let response = send(&router, request("PUT", "/v1/ui/layout", Some(&body), token)).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN, "{reason}");
        let answer = json_body(response).await;
        assert_eq!(answer["error"], "WIDGET_NOT_ALLOWED");
        assert_eq!(answer["reason"], reason);
        assert_eq!(answer["widgetId"], widget_id);
        assert_eq!(answer["field"], "widgets[0].widgetId");
    }
}

#[tokio::test]
async fn a_save_validates_the_widget_config_against_its_schema() {
    let app = test_app();
    let store = app.store();
    let owner = seed_caller(&store, "t1", "u1", "owner@example.com", "owner");
    set_profile(&store, "t1", "haccp");
    let router = app.router(&owner.token);

    let cases = [
        (
            json!({ "widgetId": "history.table", "x": 0, "y": 0, "w": 8, "h": 6, "config": { "pageSize": 500 } }),
            "widgets[0].config.pageSize",
            "maximum",
        ),
        (
            json!({ "widgetId": "history.table", "x": 0, "y": 0, "w": 8, "h": 6, "config": { "pageSize": 5 } }),
            "widgets[0].config.pageSize",
            "minimum",
        ),
        (
            json!({ "widgetId": "history.table", "x": 0, "y": 0, "w": 8, "h": 6, "config": { "pageSize": "many" } }),
            "widgets[0].config.pageSize",
            "type",
        ),
        (
            json!({ "widgetId": "history.table", "x": 0, "y": 0, "w": 8, "h": 6, "config": { "bogus": true } }),
            "widgets[0].config.bogus",
            "additional_property",
        ),
        (
            json!({ "widgetId": "export.button", "x": 0, "y": 0, "w": 3, "h": 2, "config": { "scope": "everything" } }),
            "widgets[0].config.scope",
            "enum",
        ),
        (
            json!({ "widgetId": "history.table", "x": 0, "y": 0, "w": 8, "h": 6, "config": { "columns": ["id", 7] } }),
            "widgets[0].config.columns[1]",
            "type",
        ),
    ];
    for (widget, field, code) in cases {
        let body = document("desktop", vec![widget]);
        let response = send(
            &router,
            request("PUT", "/v1/ui/layout", Some(&body), &owner.token),
        )
        .await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{body}");
        let answer = json_body(response).await;
        assert_error(&answer, "LAYOUT_INVALID", field);
        assert_eq!(answer["code"], code, "{answer}");
    }
}

#[tokio::test]
async fn a_save_enforces_the_grid() {
    let app = test_app();
    let store = app.store();
    let owner = seed_caller(&store, "t1", "u1", "owner@example.com", "owner");
    set_profile(&store, "t1", "haccp");
    let router = app.router(&owner.token);

    let cases = [
        (
            document("desktop", vec![widget("history.table", 10, 0, 4, 6)]),
            "widgets[0].w",
            "columns",
        ),
        (
            document("desktop", vec![widget("history.table", 0, 0, 2, 6)]),
            "widgets[0].w",
            "min_size",
        ),
        (
            json!({ "layoutVersion": 1, "breakpoint": "desktop", "widgets": [{ "widgetId": "history.table", "x": 0, "y": 0, "h": 6 }] }),
            "widgets[0].w",
            "required",
        ),
        (
            document("tablet", vec![widget("history.table", 0, 0, 8, 6)]),
            "widgets[0].x",
            "breakpoint",
        ),
    ];
    for (body, field, code) in cases {
        let response = send(
            &router,
            request("PUT", "/v1/ui/layout", Some(&body), &owner.token),
        )
        .await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{body}");
        let answer = json_body(response).await;
        assert_error(&answer, "LAYOUT_INVALID", field);
        assert_eq!(answer["code"], code, "{answer}");
    }

    // An order-only tablet document is accepted and stored per breakpoint.
    let tablet = json!({
        "layoutVersion": 1,
        "breakpoint": "tablet",
        "widgets": [{ "widgetId": "history.table" }],
    });
    let response = send(
        &router,
        request("PUT", "/v1/ui/layout", Some(&tablet), &owner.token),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert!(store
        .get_user_layout(&owner.user_id, "haccp", "tablet")
        .expect("get")
        .is_some());
}

#[tokio::test]
async fn an_oversized_layout_is_rejected() {
    let app = test_app();
    let store = app.store();
    let owner = seed_caller(&store, "t1", "u1", "owner@example.com", "owner");
    set_profile(&store, "t1", "haccp");
    let router = app.router(&owner.token);

    let huge = "x".repeat(70 * 1024);
    let body = document(
        "desktop",
        vec![json!({
            "widgetId": "history.table",
            "x": 0, "y": 0, "w": 8, "h": 6,
            "config": { "schemaFilter": huge },
        })],
    );
    let response = send(
        &router,
        request("PUT", "/v1/ui/layout", Some(&body), &owner.token),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let answer = json_body(response).await;
    assert_error(&answer, "LAYOUT_INVALID", "layout");
    assert_eq!(answer["code"], "too_large");
    assert_eq!(
        store
            .get_user_layout(&owner.user_id, "haccp", "desktop")
            .expect("get"),
        None
    );
}
