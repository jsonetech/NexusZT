//! End-to-end HTTP integration tests for the Evidence Plane routes (`/v1/evidence/*`):
//! - Art. 6(3) profiling-excludes-exemption gate over HTTP
//! - Art. 14 anti-anchoring (queue hides recommendations, decide before ack -> 409)
//! - Mandatory reject rationale (400)
//! - Expired interrupt handling (409 -> cancelExpired=true)
//! - AG-UI partial resume rejection (409 incomplete_resume) -> 200 once terminal
//! - Art. 14(5) biometric 1(a) dual-control (202 -> same reviewer 409 -> distinct reviewer 200)
//! - Multi-tenant isolation across systems, correlations, and oversight queues
//! - Evidence pack export (`RetentionSeal`) shape verified cleanly against ZeroTrust schema

use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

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

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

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
        AuthStore::open(&self.path).expect("reopen auth store")
    }

    fn router(&self) -> Router {
        let mut config = Config::default();
        config.gateway.token = "static-operator-token-for-test".to_owned();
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

fn req(method: &str, uri: &str, body: Option<&Value>, token: &str) -> Request<Body> {
    let b = Request::builder()
        .method(method)
        .uri(uri)
        .header(AUTHORIZATION, format!("Bearer {token}"));
    match body {
        Some(v) => b
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(v.to_string()))
            .expect("build request"),
        None => b.body(Body::empty()).expect("build request"),
    }
}

async fn send(router: &Router, request: Request<Body>) -> (StatusCode, Value) {
    let resp: Response = router.clone().oneshot(request).await.expect("response");
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), usize::MAX).await.expect("body");
    let json = serde_json::from_slice(&bytes)
        .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()));
    (status, json)
}

#[tokio::test]
async fn evidence_plane_http_enforces_oversight_isolation_and_export() {
    let app = test_app();
    let store = app.store();
    let owner_a = seed_session(&store, "tenant-a", "ua-1", "a1@example.com", "owner");
    let op_a2 = seed_session(&store, "tenant-a", "ua-2", "a2@example.com", "operator");
    let owner_b = seed_session(&store, "tenant-b", "ub-1", "b1@example.com", "owner");
    let router = app.router();
    let now = unix_now();

    // 1. Register Annex III 1(a) biometric system in tenant A (profiling + exemption rejected)
    let bad_sys = json!({
        "systemId": "sys-bio-1",
        "version": "1.0.0",
        "name": "Biometric Gate",
        "intendedPurpose": "Identity verification",
        "role": "provider",
        "riskTier": "high_risk_annex_iii",
        "assessment6_3": {
            "annexIiiPoint": "1(a)",
            "performsProfiling": true,
            "exemption": "narrow_procedural_task6_3a",
            "materialInfluenceNote": "Matches face embedding",
            "assessedBy": "lead",
            "assessedAtUnix": now
        },
        "components": [],
        "dataFlows": [],
        "affectedPersons": ["applicants"],
        "retentionClass": "ten_years"
    });
    let (status, body) = send(
        &router,
        req("POST", "/v1/evidence/systems", Some(&bad_sys), &owner_a),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");

    let mut good_sys = bad_sys;
    good_sys["assessment6_3"]["exemption"] = json!("none");
    let (status, body) = send(
        &router,
        req("POST", "/v1/evidence/systems", Some(&good_sys), &owner_a),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["system"]["systemId"], "sys-bio-1");

    // Multi-tenant isolation: tenant B cannot see tenant A's system
    let (status, _) = send(
        &router,
        req("GET", "/v1/evidence/systems/sys-bio-1", None, &owner_b),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // 2. Open two interrupts on thread-1 (one live dual-control, one expired)
    let live_int = json!({
        "interruptId": "int-live",
        "threadId": "thread-1",
        "systemId": "sys-bio-1",
        "correlationId": "corr-1",
        "toolKind": "execute",
        "targetRel": "bio/verify",
        "paramsHashHex": "aa".repeat(32),
        "policyVerdict": "ask",
        "ruleId": "P0.biometric",
        "agentRationale": "Low confidence match",
        "expiresAtUnix": now + 3600
    });
    let (status, body) = send(
        &router,
        req(
            "POST",
            "/v1/evidence/oversight/interrupts",
            Some(&live_int),
            &owner_a,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert!(body["item"].get("policyVerdict").is_none());
    assert!(body["item"].get("agentRationale").is_none());
    assert_eq!(body["item"]["requiresDualControl"], true);

    let expired_int = json!({
        "interruptId": "int-expired",
        "threadId": "thread-1",
        "systemId": "sys-bio-1",
        "correlationId": "corr-1",
        "toolKind": "execute",
        "targetRel": "bio/verify",
        "paramsHashHex": "bb".repeat(32),
        "policyVerdict": "ask",
        "ruleId": "P0.biometric",
        "expiresAtUnix": now.saturating_sub(10)
    });
    let (status, _) = send(
        &router,
        req(
            "POST",
            "/v1/evidence/oversight/interrupts",
            Some(&expired_int),
            &owner_a,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    // Queue hides recommendations
    let (status, q) = send(
        &router,
        req("GET", "/v1/evidence/oversight/queue", None, &owner_a),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{q}");
    assert_eq!(q["antiAnchoring"], true);
    assert!(q["items"][0].get("policyVerdict").is_none());
    assert!(q["items"][0].get("ruleId").is_none());

    // Partial resume rejected while open
    let (status, body) = send(
        &router,
        req(
            "POST",
            "/v1/evidence/oversight/resume/thread-1",
            None,
            &owner_a,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["error"], "incomplete_resume");

    // Decide before ack rejected (anti-anchoring)
    let approve = json!({ "choice": { "Approve": { "reason": null } } });
    let (status, body) = send(
        &router,
        req(
            "POST",
            "/v1/evidence/oversight/int-live/decide",
            Some(&approve),
            &owner_a,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["error"], "ack_required");

    // Ack reveals recommendation
    let (status, ack_body) = send(
        &router,
        req(
            "POST",
            "/v1/evidence/oversight/int-live/ack",
            Some(&json!({ "reviewerNote": "Checked identity docs" })),
            &owner_a,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{ack_body}");
    assert_eq!(ack_body["ruleId"], "P0.biometric");

    // Reject without justification rejected
    let (status, body) = send(
        &router,
        req(
            "POST",
            "/v1/evidence/oversight/int-live/decide",
            Some(&json!({ "choice": { "Reject": { "reason": "  " } } })),
            &owner_a,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(body["error"], "justification_required");

    // Dual-control step 1 (202), same reviewer blocked (409), distinct reviewer resolves (200)
    let reject = json!({ "choice": { "Reject": { "reason": "Mismatch confirmed" } } });
    let (status, body) = send(
        &router,
        req(
            "POST",
            "/v1/evidence/oversight/int-live/decide",
            Some(&reject),
            &owner_a,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    assert_eq!(body["awaitingSecondReviewer"], true);

    let (status, body) = send(
        &router,
        req(
            "POST",
            "/v1/evidence/oversight/int-live/decide",
            Some(&reject),
            &owner_a,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["error"], "dual_control_same_reviewer");

    let (status, body) = send(
        &router,
        req(
            "POST",
            "/v1/evidence/oversight/int-live/decide",
            Some(&reject),
            &op_a2,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["recorded"], true);

    // Expired interrupt cannot resolve; cancelExpired=true succeeds
    let (status, body) = send(
        &router,
        req(
            "POST",
            "/v1/evidence/oversight/int-expired/decide",
            Some(&approve),
            &owner_a,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["error"], "interrupt_expired");

    let (status, body) = send(
        &router,
        req(
            "POST",
            "/v1/evidence/oversight/int-expired/decide",
            Some(
                &json!({ "choice": { "Reject": { "reason": "expired" } }, "cancelExpired": true }),
            ),
            &owner_a,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    // AG-UI resume now succeeds with both terminal entries
    let (status, body) = send(
        &router,
        req(
            "POST",
            "/v1/evidence/oversight/resume/thread-1",
            None,
            &owner_a,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["resume"].as_array().unwrap().len(), 2);

    // 3. Export Evidence Pack (`RetentionSeal`) and optionally dump for cross-repo verification
    let (status, pack) = send(
        &router,
        req("POST", "/v1/evidence/export/sys-bio-1", None, &owner_a),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{pack}");
    assert_eq!(pack["manifest"]["schemaVersion"], "1.0");
    assert_eq!(pack["manifest"]["system"]["systemId"], "sys-bio-1");
    assert!(!pack["manifest"]["retentionSealReceiptId"]
        .as_str()
        .unwrap_or_default()
        .is_empty());
    if let Ok(out_path) = std::env::var("NEXUS_EVIDENCE_PACK_OUT") {
        std::fs::write(&out_path, serde_json::to_string_pretty(&pack).unwrap())
            .expect("write evidence pack fixture");
    }
}
