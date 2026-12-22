//! Cross-tenant isolation of the ACP receipt log (BLUEPRINT v3.0 §8, R1).
//!
//! One tenant's log and signing key are its own: sealing as one tenant never
//! continues another's chain, the API read resolves the log from the session
//! tenant and from nothing the request can name, and the two logs are different
//! files on disk. The legacy installation-level log (the static operator
//! token's scope) stays where it was.
//!
//! This file holds one test on purpose: it sets `NEXUS_ACP_STATE_DIR` for the
//! process, which the tests of a binary share.

use axum::{
    body::{to_bytes, Body},
    http::Request,
    Router,
};
use nexus_acp::{hub, GENESIS_PREV_HASH};
use nexus_core::config::{AuthnConfig, Config};
use nexus_gateway::tenant_scope::TenantScope;
use nexus_gateway::{build_router, AppState};
use serde_json::{json, Value};
use tower::ServiceExt;

const PW: &str = "correct horse battery";

fn app(dir: &std::path::Path) -> Router {
    let mut config = Config::default();
    config.gateway.token = "legacy-secret".into();
    // Two tenants are registered in this test, so self-registration must be
    // open (only the first tenant could bootstrap otherwise).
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

async fn seal(r: &Router, token: &str, payload: Value) -> Value {
    let body = json!({"kind_code": 6, "payload": payload}).to_string();
    let (s, v) = call(r, "POST", "/v1/acp/receipt", Some(token), Some(body)).await;
    assert_eq!(s, 200, "seal: {v}");
    v
}

#[tokio::test]
async fn one_tenant_can_never_read_another_tenants_log() {
    let dir = tempfile::tempdir().unwrap();
    // The handlers resolve the state directory from the environment; this
    // test owns the process environment while it runs (one test per binary).
    std::env::set_var("NEXUS_ACP_STATE_DIR", dir.path());
    std::env::remove_var("NEXUS_ACP_RECEIPT_LOG");

    let r = app(dir.path());
    let (owner_a, tenant_a) = owner(&r, "alpha").await;
    let (owner_b, tenant_b) = owner(&r, "bravo").await;
    assert_ne!(tenant_a, tenant_b);

    let alpha_canary = "CANARY-alpha-only-7c1e";
    let bravo_canary = "CANARY-bravo-only-2d9f";
    let alpha_seal = seal(&r, &owner_a, json!({"note": alpha_canary})).await;
    let bravo_seal = seal(&r, &owner_b, json!({"note": bravo_canary})).await;
    let alpha_id = alpha_seal["receiptId"].as_str().expect("alpha id");
    let bravo_id = bravo_seal["receiptId"].as_str().expect("bravo id");
    assert_eq!(
        alpha_seal["prevHash"], GENESIS_PREV_HASH,
        "alpha starts its own chain"
    );
    assert_eq!(
        bravo_seal["prevHash"], GENESIS_PREV_HASH,
        "bravo does not continue alpha's chain"
    );
    assert_ne!(alpha_seal["kid"], bravo_seal["kid"], "one key per tenant");

    // Through the API: bravo's session reads bravo's log only.
    let (s, bravo_view) = call(&r, "GET", "/v1/acp/receipts", Some(&owner_b), None).await;
    assert_eq!(s, 200, "{bravo_view}");
    let text = bravo_view.to_string();
    assert!(text.contains(bravo_id), "bravo cannot see its own receipt");
    assert!(
        !text.contains(alpha_id),
        "bravo's view holds alpha's receipt"
    );
    assert!(!text.contains(alpha_canary));
    assert!(!text.contains(bravo_canary), "payloads never reach the log");

    let (s, alpha_view) = call(&r, "GET", "/v1/acp/receipts", Some(&owner_a), None).await;
    assert_eq!(s, 200);
    let text = alpha_view.to_string();
    assert!(text.contains(alpha_id));
    assert!(!text.contains(bravo_id));

    // Through path resolution: two files, each holding only its tenant.
    let alpha_log = TenantScope::for_tenant(dir.path(), &tenant_a)
        .expect("alpha scope")
        .log_path()
        .to_path_buf();
    let bravo_log = TenantScope::for_tenant(dir.path(), &tenant_b)
        .expect("bravo scope")
        .log_path()
        .to_path_buf();
    assert_ne!(alpha_log, bravo_log);
    let alpha_text = std::fs::read_to_string(&alpha_log).expect("alpha log");
    let bravo_text = std::fs::read_to_string(&bravo_log).expect("bravo log");
    assert!(alpha_text.contains(alpha_id));
    assert!(!alpha_text.contains(bravo_id));
    assert!(bravo_text.contains(bravo_id));
    assert!(!bravo_text.contains(alpha_id));

    // The legacy installation-level log is neither tenant's, and the static
    // operator token still seals there.
    let legacy_log = hub::receipt_log_path(dir.path());
    assert_ne!(alpha_log, legacy_log);
    assert_ne!(bravo_log, legacy_log);
    let legacy_seal = seal(&r, "legacy-secret", json!({"note": "installation"})).await;
    assert_eq!(legacy_seal["prevHash"], GENESIS_PREV_HASH);
    let legacy_text = std::fs::read_to_string(&legacy_log).expect("legacy log");
    assert!(legacy_text.contains(legacy_seal["receiptId"].as_str().unwrap()));
    assert!(!legacy_text.contains(alpha_id));
    assert!(!legacy_text.contains(bravo_id));
}
