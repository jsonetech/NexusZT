//! A1 regression: installation-level tenant provisioning must not be reachable
//! from a tenant session (or the static operator token).
//!
//! The `/v1/tenants*` handlers used `hub::try_default_state_dir()` and an
//! arbitrary `tenant_id`, so any registered Owner could create, list, inspect
//! and rotate data keys of other tenants. Those routes are removed: the
//! deny-by-default `policy::guard` answers 403 for any unclassified path.
//!
//! This file owns one test on purpose: it sets `NEXUS_ACP_STATE_DIR` for the
//! process, which the tests of a binary share.

use axum::{
    body::{to_bytes, Body},
    http::Request,
    Router,
};
use nexus_core::config::{AuthnConfig, Config};
use nexus_gateway::{build_router, AppState};
use serde_json::{json, Value};
use tower::ServiceExt;

const PW: &str = "correct horse battery";

fn app(dir: &std::path::Path) -> Router {
    let mut config = Config::default();
    config.gateway.token = "legacy-secret".into();
    config.gateway.allow_registration = true;
    config.authn = Some(AuthnConfig {
        database: Some(dir.join("tenants.sqlite3")),
    });
    build_router(AppState::new(config))
}

async fn call(
    r: &Router,
    method: &str,
    uri: &str,
    token: Option<&str>,
    body: Option<String>,
) -> (u16, Value) {
    let mut q = Request::builder().method(method).uri(uri);
    if let Some(t) = token {
        q = q.header("authorization", format!("Bearer {t}"));
    }
    if body.is_some() {
        q = q.header("content-type", "application/json");
    }
    let res = r
        .clone()
        .oneshot(q.body(body.map_or_else(Body::empty, Body::from)).unwrap())
        .await
        .unwrap();
    let status = res.status().as_u16();
    let bytes = to_bytes(res.into_body(), usize::MAX).await.unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// Registers the owner of `tenant_name` and returns `(session token, tenant id)`.
async fn owner(r: &Router, tenant_name: &str) -> (String, String) {
    let email = format!("o@{tenant_name}.test");
    let body = json!({
        "tenant_name": tenant_name,
        "tenantName": tenant_name,
        "email": email,
        "password": PW,
    })
    .to_string();
    let (s, v) = call(r, "POST", "/v1/auth/register", None, Some(body)).await;
    assert_eq!(s, 201, "register {tenant_name}: {v}");
    let tenant_id = v["tenantId"].as_str().expect("tenant id").to_owned();
    let body = json!({"tenant": tenant_name, "email": email, "password": PW}).to_string();
    let (s, v) = call(r, "POST", "/v1/auth/login", None, Some(body)).await;
    assert_eq!(s, 200, "login {tenant_name}: {v}");
    (v["token"].as_str().expect("token").to_owned(), tenant_id)
}

async fn assert_provisioning_denied(r: &Router, token: &str, tenant_a: &str, tenant_b: &str) {
    let probes = [
        (
            "POST",
            "/v1/tenants",
            Some(json!({"tenant_id": "victim-corp"}).to_string()),
        ),
        ("GET", "/v1/tenants", None),
        ("GET", &format!("/v1/tenants/{tenant_a}"), None),
        ("GET", &format!("/v1/tenants/{tenant_b}"), None),
        (
            "POST",
            &format!("/v1/tenants/{tenant_a}/rotate-data-key"),
            Some(json!({"confirm": true}).to_string()),
        ),
        (
            "POST",
            &format!("/v1/tenants/{tenant_b}/rotate-data-key"),
            Some(json!({"confirm": true}).to_string()),
        ),
    ];
    for (method, uri, body) in probes {
        let (s, v) = call(r, method, uri, Some(token), body).await;
        assert_eq!(
            s, 403,
            "removed provisioning route {method} {uri} must be denied: {v}"
        );
    }
}

#[tokio::test]
async fn tenant_sessions_and_operator_token_cannot_use_removed_provisioning_routes() {
    let dir = tempfile::tempdir().unwrap();
    std::env::set_var("NEXUS_ACP_STATE_DIR", dir.path());
    std::env::remove_var("NEXUS_ACP_RECEIPT_LOG");

    let r = app(dir.path());
    let (owner_a, tenant_a) = owner(&r, "alpha").await;
    let (owner_b, tenant_b) = owner(&r, "bravo").await;
    assert_ne!(
        tenant_a, tenant_b,
        "two distinct tenants must be registered"
    );

    // Positive control: both sessions still reach an ordinary tenant-scoped
    // endpoint and resolve their own tenant identity.
    for (token, tenant_id) in [(&owner_a, &tenant_a), (&owner_b, &tenant_b)] {
        let (s, v) = call(&r, "GET", "/v1/auth/me", Some(token), None).await;
        assert_eq!(s, 200, "auth/me: {v}");
        assert_eq!(v["tenantId"].as_str(), Some(tenant_id.as_str()));
        let (s, v) = call(&r, "GET", "/v1/acp/receipts", Some(token), None).await;
        assert_eq!(s, 200, "tenant receipt log: {v}");
    }

    // Negative: neither Owner can provision, list, inspect or rotate any
    // tenant through the removed HTTP surface.
    assert_provisioning_denied(&r, &owner_a, &tenant_a, &tenant_b).await;
    assert_provisioning_denied(&r, &owner_b, &tenant_a, &tenant_b).await;
    // Static operator token has no tenant identity and gets the same denial.
    assert_provisioning_denied(&r, "legacy-secret", &tenant_a, &tenant_b).await;

    assert!(
        !dir.path().join("tenants/victim-corp").exists(),
        "no tenant directory may be created by the removed route"
    );
}
