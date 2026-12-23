//! Regression tests for the findings of the 2026-12-22 audit (BLUEPRINT v3.0 §1).
//! They are expected to FAIL on commit 6aad99d and to pass once phase R0/R1 closes.
//! Copy to crates/nexus-gateway/tests/ and run:
//!   cargo test -p nexus-gateway --test audit_regression --locked
//! Run with a throwaway HOME: the gateway writes receipts to the default state dir.
use axum::{
    body::{to_bytes, Body},
    http::Request,
    Router,
};
use nexus_core::config::{AuthnConfig, Config};
use nexus_gateway::{build_router, routes::receipts::append_attestation, AppState};
use serde_json::{json, Value};
use tower::ServiceExt;

const PW: &str = "correct horse battery";

fn app(dir: &std::path::Path) -> Router {
    let mut config = Config::default();
    config.gateway.token = "legacy-secret".into();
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
    xff: Option<&str>,
) -> (u16, Value) {
    let mut q = Request::builder().method(method).uri(uri);
    if let Some(t) = token {
        q = q.header("authorization", format!("Bearer {t}"));
    }
    if let Some(ip) = xff {
        q = q.header("x-forwarded-for", ip);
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

async fn login(r: &Router, tenant: &str, email: &str) -> String {
    let body = json!({"tenant": tenant, "email": email, "password": PW}).to_string();
    let (s, v) = call(r, "POST", "/v1/auth/login", None, Some(body), None).await;
    assert_eq!(s, 200, "login");
    v["token"].as_str().unwrap().to_owned()
}

async fn owner(r: &Router, tenant: &str) -> String {
    let email = format!("o@{tenant}.test");
    let body = json!({"tenant_name": tenant, "tenantName": tenant, "email": email, "password": PW})
        .to_string();
    let (s, _) = call(r, "POST", "/v1/auth/register", None, Some(body), None).await;
    assert_eq!(s, 201, "register");
    login(r, tenant, &email).await
}

#[tokio::test]
async fn a_new_tenant_cannot_reach_operator_routes() {
    let dir = tempfile::tempdir().unwrap();
    let r = app(dir.path());
    let stranger = owner(&r, "stranger").await;
    let mut open = Vec::new();
    for uri in [
        "/admin/acp/receipts",
        "/admin/overview",
        "/admin/acp/review/queue",
        "/admin/acp-hub/config",
        "/admin/errors",
        "/metrics",
    ] {
        let (s, _) = call(&r, "GET", uri, Some(&stranger), None, None).await;
        if s < 400 {
            open.push(uri);
        }
    }
    let (s, _) = call(
        &r,
        "POST",
        "/admin/arbiter/toggle",
        Some(&stranger),
        Some(json!({"enabled": false}).to_string()),
        None,
    )
    .await;
    if s < 400 {
        open.push("POST /admin/arbiter/toggle");
    }
    assert!(
        open.is_empty(),
        "reachable by a self-registered tenant: {open:?}"
    );
}

#[tokio::test]
async fn a_verifier_cannot_seal() {
    let dir = tempfile::tempdir().unwrap();
    let r = app(dir.path());
    let boss = owner(&r, "acme").await;
    let body = json!({"email": "v@acme.test", "password": PW, "role": "verifier"}).to_string();
    let (s, _) = call(
        &r,
        "POST",
        "/admin/authn/users",
        Some(&boss),
        Some(body),
        None,
    )
    .await;
    assert_eq!(s, 201);
    let verifier = login(&r, "acme", "v@acme.test").await;
    let body = json!({"kind_code": 6, "payload": {"by": "verifier"}}).to_string();
    let (s, _) = call(
        &r,
        "POST",
        "/v1/acp/receipt",
        Some(&verifier),
        Some(body),
        None,
    )
    .await;
    assert_eq!(s, 403, "a read-only role sealed a receipt");
}

#[tokio::test]
async fn an_auditor_is_read_only() {
    let dir = tempfile::tempdir().unwrap();
    let r = app(dir.path());
    let boss = owner(&r, "acme").await;

    let body = json!({"email": "a@acme.test", "password": PW, "role": "auditor"}).to_string();
    let (s, _) = call(
        &r,
        "POST",
        "/admin/authn/users",
        Some(&boss),
        Some(body),
        None,
    )
    .await;
    assert_eq!(s, 201, "the Owner creates the auditor");
    let auditor = login(&r, "acme", "a@acme.test").await;

    // What an Auditor is for: reading the tenant's log.
    let (s, v) = call(&r, "GET", "/v1/acp/receipts", Some(&auditor), None, None).await;
    assert_eq!(s, 200, "an auditor reads the receipts: {v}");

    // Every write of the tenant plane answers 403, and the Owner-only reads
    // too: the policy decides before the handler, so no body is parsed.
    //
    // The personal layout routes (`PUT /v1/ui/layout` and its reset/import)
    // stay open to every role on purpose: they change how this person sees the
    // dashboard, never a record or a tenant setting, and the Auditor has as
    // much right to arrange their own screen as anyone.
    for (method, uri, body) in [
        (
            "POST",
            "/v1/acp/receipt",
            Some(json!({"kind_code": 6, "payload": {"by": "auditor"}}).to_string()),
        ),
        (
            "POST",
            "/v1/invitations",
            Some(json!({"email": "x@acme.test", "role": "auditor"}).to_string()),
        ),
        (
            "POST",
            "/admin/authn/users",
            Some(json!({"email": "n@acme.test", "password": PW, "role": "operator"}).to_string()),
        ),
        (
            "PATCH",
            "/admin/authn/users/u-any",
            Some(json!({"disabled": true}).to_string()),
        ),
        ("POST", "/admin/authn/users/u-any/revoke-sessions", None),
        (
            "PUT",
            "/admin/tenants/acme/profile",
            Some(json!({"profile_id": "haccp"}).to_string()),
        ),
        ("GET", "/v1/tenant/keys", None),
        ("GET", "/admin/authn/users", None),
    ] {
        let (s, v) = call(&r, method, uri, Some(&auditor), body, None).await;
        assert_eq!(s, 403, "{method} {uri} as auditor: {v}");
        assert_eq!(v["error"], "forbidden", "{method} {uri}");
    }
}

#[tokio::test]
async fn duplicate_keys_are_rejected_over_http() {
    let dir = tempfile::tempdir().unwrap();
    let r = app(dir.path());
    let body = r#"{"kind_code":6,"payload":{"a":1,"a":2}}"#.to_owned();
    let (s, _) = call(
        &r,
        "POST",
        "/v1/acp/receipt",
        Some("legacy-secret"),
        Some(body),
        None,
    )
    .await;
    assert!(s >= 400, "duplicate keys were signed (status {s})");
}

#[tokio::test]
async fn rotating_forwarded_for_does_not_bypass_the_rate_limit() {
    let dir = tempfile::tempdir().unwrap();
    let r = app(dir.path());
    let mut limited = false;
    for i in 0..30 {
        let body =
            json!({"tenant": "x", "email": "a@x.test", "password": "wrong-password"}).to_string();
        let (s, _) = call(
            &r,
            "POST",
            "/v1/auth/login",
            None,
            Some(body),
            Some(&format!("10.0.0.{i}")),
        )
        .await;
        limited |= s == 429;
    }
    assert!(limited, "30 failed logins and never a 429");
}

#[test]
fn concurrent_seals_keep_the_chain_intact() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path();
    append_attestation(state, 6, &json!({"n": "seed"})).unwrap();
    let failed: usize = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..16)
            .map(|t| {
                scope.spawn(move || {
                    (0..10)
                        .filter(|i| append_attestation(state, 6, &json!({"t": t, "i": i})).is_err())
                        .count()
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    });
    let log = nexus_acp::hub::receipt_log_path(state);
    let chain = nexus_acp::ReceiptStore::new(&log)
        .recover_chains()
        .map(|_| ());
    assert!(
        chain.is_ok(),
        "chain corrupted: {chain:?}; {failed} of 160 seals failed"
    );
    assert_eq!(failed, 0);
}
