//! Integration tests for the typed record routes (`POST /v1/records` and
//! `POST /v1/records/corrections`): validation against the active profile's
//! payload schema (every field type and every rejection class), sealing into
//! the tenant's own log, corrections that cite without rewriting, idempotency,
//! tenant isolation and the role policy.
//!
//! The receipt state directory is one process-wide temporary directory
//! (`NEXUS_ACP_STATE_DIR`), shared by the tests of this binary; every test uses
//! its own tenant ids and its own authentication database, so the per-tenant
//! logs never mix.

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
use nexus_acp::GENESIS_PREV_HASH;
use nexus_core::config::{AuthnConfig, Config};
use nexus_gateway::{
    authn::{sessions, store::AuthStore},
    build_router,
    tenant_scope::TenantScope,
    AppState,
};
use rusqlite::params;
use serde_json::{json, Value};
use tower::ServiceExt;

/// Expiry far beyond the test clock: a session seeded with it is live.
const FAR_FUTURE: &str = "2999-01-01T00:00:00Z";
/// Creation timestamp of seeded rows.
const CREATED: &str = "2026-01-01T00:00:00Z";

/// The shared receipt state directory of this test binary.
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
    // The handlers resolve the receipt state directory from the environment
    // at request time: pin it before the first request of this binary.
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

/// Activates `profile` for `tenant`.
fn activate(store: &AuthStore, tenant: &str, profile: &str) {
    store
        .set_profile(tenant, Some(profile))
        .expect("set the profile");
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
    serde_json::from_slice(&bytes).unwrap_or(Value::Null)
}

/// POSTs `body` to `uri` and returns `(status, json)`.
async fn post(router: &Router, uri: &str, body: &Value, token: &str) -> (StatusCode, Value) {
    let response = send(router, request("POST", uri, Some(body), token)).await;
    let status = response.status();
    (status, json_body(response).await)
}

/// A valid field object for `haccp.temperature.v1`.
fn temperature_fields() -> Value {
    json!({ "milli_celsius": 3500, "sensor_id": "probe-1", "stage": "storage" })
}

/// The receipt lines of `tenant`'s log, oldest first (empty when none).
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

#[tokio::test]
async fn a_record_of_every_field_type_is_sealed_and_chained() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t-rec-types", "u-own", "o@example.com", "owner");
    activate(&store, "t-rec-types", "haccp");
    let router = app.router(&owner);

    // int + string + enum.
    let (status, first) = post(
        &router,
        "/v1/records",
        &json!({ "schemaId": "haccp.temperature.v1", "fields": temperature_fields() }),
        &owner,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{first}");
    let first_id = first["receiptId"].as_str().expect("receiptId");
    assert_eq!(first_id.len(), 64, "{first}");
    assert_eq!(first["kind"], 7, "DomainAttestation");
    assert_eq!(first["schemaId"], "haccp.temperature.v1");
    assert_eq!(first["treeSize"], 1);
    assert_eq!(first["leafIndex"], 0);
    assert_eq!(first["prevHash"], GENESIS_PREV_HASH);
    assert_eq!(first["payload"]["schemaId"], "haccp.temperature.v1");
    assert_eq!(first["payload"]["fields"], temperature_fields());
    assert!(first["commitment"].is_string(), "{first}");
    assert!(first["proves"]
        .as_str()
        .unwrap_or("")
        .contains("not the truth"));

    // bool.
    let (status, second) = post(
        &router,
        "/v1/records",
        &json!({
            "schemaId": "haccp.cleaning.v1",
            "fields": { "area": "kitchen", "agent": "chlorine", "done": true },
        }),
        &owner,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{second}");
    assert_eq!(second["treeSize"], 2);
    assert_eq!(second["prevHash"], first_id, "the same chain continues");
    assert_eq!(second["payload"]["fields"]["done"], true);

    // The log holds domain attestations, in order, and no clear payload.
    let lines = receipt_lines("t-rec-types");
    assert_eq!(lines.len(), 2);
    for line in &lines {
        assert!(line.contains("\"domain_attestation\""), "{line}");
        assert!(
            !line.contains("probe-1"),
            "the payload reached the log: {line}"
        );
        assert!(!line.contains("chlorine"), "{line}");
    }
}

#[tokio::test]
async fn each_rejection_class_is_a_field_level_error() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t-rec-reject", "u-own", "o@example.com", "owner");
    activate(&store, "t-rec-reject", "haccp");
    let router = app.router(&owner);

    let mut missing = temperature_fields();
    missing.as_object_mut().expect("object").remove("stage");
    let cases = [
        (
            json!({ "milli_celsius": "3500", "sensor_id": "p", "stage": "storage" }),
            "milli_celsius",
            "wrong_type",
        ),
        (
            json!({ "milli_celsius": 35.5, "sensor_id": "p", "stage": "storage" }),
            "milli_celsius",
            "float_forbidden",
        ),
        (
            json!({ "milli_celsius": 35.0, "sensor_id": "p", "stage": "storage" }),
            "milli_celsius",
            "float_forbidden",
        ),
        (missing, "stage", "missing_required"),
        (
            json!({ "milli_celsius": 1, "sensor_id": "p", "stage": "freezing" }),
            "stage",
            "not_in_enum",
        ),
        (
            json!({ "milli_celsius": 1, "sensor_id": "x".repeat(65), "stage": "storage" }),
            "sensor_id",
            "too_long",
        ),
        (
            json!({ "milli_celsius": 1, "sensor_id": "p", "stage": "storage", "extra": 1 }),
            "extra",
            "unknown_field",
        ),
        (
            json!({ "milli_celsius": 1, "sensor_id": 7, "stage": "storage" }),
            "sensor_id",
            "wrong_type",
        ),
        (
            json!({ "milli_celsius": 1, "sensor_id": "p", "stage": 3 }),
            "stage",
            "wrong_type",
        ),
    ];
    for (fields, field, code) in cases {
        let (status, answer) = post(
            &router,
            "/v1/records",
            &json!({ "schemaId": "haccp.temperature.v1", "fields": fields }),
            &owner,
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{field}: {answer}");
        assert_eq!(answer["error"], "record_invalid", "{field}: {answer}");
        let first = &answer["fields"][0];
        assert_eq!(first["field"], field, "{answer}");
        assert_eq!(first["code"], code, "{answer}");
        assert!(first["detail"].is_string(), "{answer}");
    }

    // Nothing above was sealed: the first real record starts the chain.
    let (status, sealed) = post(
        &router,
        "/v1/records",
        &json!({ "schemaId": "haccp.temperature.v1", "fields": temperature_fields() }),
        &owner,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{sealed}");
    assert_eq!(sealed["treeSize"], 1);
}

#[tokio::test]
async fn an_unknown_schema_is_a_typed_error() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t-rec-schema", "u-own", "o@example.com", "owner");
    activate(&store, "t-rec-schema", "haccp");
    let router = app.router(&owner);

    let (status, answer) = post(
        &router,
        "/v1/records",
        &json!({ "schemaId": "haccp.missing.v1", "fields": temperature_fields() }),
        &owner,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(answer["error"], "unknown_schema");
    assert_eq!(answer["schemaId"], "haccp.missing.v1");
    let available = answer["available"].as_array().expect("available");
    assert!(
        available.iter().any(|id| id == "haccp.temperature.v1"),
        "{answer}"
    );

    // The schema set is the ACTIVE profile's: the same id is unknown to a
    // tenant whose active profile is another one.
    let other = seed_session(
        &store,
        "t-rec-schema-b",
        "u-own-b",
        "b@example.com",
        "owner",
    );
    activate(&store, "t-rec-schema-b", "ai-act");
    let (status, answer) = post(
        &app.router(&other),
        "/v1/records",
        &json!({ "schemaId": "haccp.temperature.v1", "fields": temperature_fields() }),
        &other,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(answer["error"], "unknown_schema");
}

#[tokio::test]
async fn a_tenant_without_a_profile_cannot_seal_records() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t-rec-noprofile", "u-own", "o@example.com", "owner");
    let router = app.router(&owner);

    let (status, answer) = post(
        &router,
        "/v1/records",
        &json!({ "schemaId": "haccp.temperature.v1", "fields": temperature_fields() }),
        &owner,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(answer["error"], "no_active_profile");
    assert!(receipt_lines("t-rec-noprofile").is_empty());
}

#[tokio::test]
async fn a_correction_cites_the_original_and_leaves_it_intact() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t-rec-correct", "u-own", "o@example.com", "owner");
    activate(&store, "t-rec-correct", "haccp");
    let router = app.router(&owner);

    let (status, original) = post(
        &router,
        "/v1/records",
        &json!({ "schemaId": "haccp.temperature.v1", "fields": temperature_fields() }),
        &owner,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{original}");
    let original_id = original["receiptId"]
        .as_str()
        .expect("receiptId")
        .to_owned();
    let original_line = receipt_lines("t-rec-correct")[0].clone();
    let original_receipt: Value = serde_json::from_str(&original_line).expect("receipt");
    let original_request_hash = original_receipt["receipt"]["requestHash"]
        .as_str()
        .expect("requestHash")
        .to_owned();

    let (status, correction) = post(
        &router,
        "/v1/records/corrections",
        &json!({
            "schemaId": "haccp.temperature.v1",
            "fields": { "milli_celsius": 3200, "sensor_id": "probe-1", "stage": "storage" },
            "correctsReceiptId": original_id,
            "reason": "the probe was recalibrated",
        }),
        &owner,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{correction}");
    assert_eq!(correction["treeSize"], 2);
    assert_eq!(correction["prevHash"], original_id.as_str());
    assert_eq!(
        correction["payload"]["correction"]["correctsReceiptId"],
        original_id.as_str()
    );
    assert_eq!(correction["payload"]["correction"]["correctsSeq"], 0);
    assert_eq!(
        correction["payload"]["correction"]["reason"],
        "the probe was recalibrated"
    );

    // The original line is byte-identical: a correction only appends.
    let lines = receipt_lines("t-rec-correct");
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0], original_line, "the original was rewritten");

    // The correction's receipt cites the corrected one in its decisionRef:
    // same chain position and request hash as the original.
    let correction_receipt: Value = serde_json::from_str(&lines[1]).expect("receipt");
    assert_eq!(correction_receipt["receipt"]["kind"], "domain_attestation");
    assert_eq!(correction_receipt["receipt"]["decisionRef"]["seq"], 0);
    assert_eq!(
        correction_receipt["receipt"]["decisionRef"]["requestHash"],
        original_request_hash.as_str()
    );

    // The whole chain still recovers: the citation does not fork it.
    let recovery = nexus_acp::ReceiptStore::new(
        TenantScope::for_tenant(state_dir(), "t-rec-correct")
            .expect("scope")
            .log_path(),
    )
    .recover_chains()
    .expect("the chain recovers");
    let (next, terminal) = recovery.chains.get("attestations").expect("chain");
    assert_eq!(*next, 2);
    assert_eq!(Some(terminal.as_str()), correction["receiptId"].as_str());
}

#[tokio::test]
async fn a_correction_of_an_unknown_receipt_is_refused() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t-rec-unknown", "u-own", "o@example.com", "owner");
    activate(&store, "t-rec-unknown", "haccp");
    let router = app.router(&owner);

    for corrects in ["a1".repeat(32), "not-a-receipt-id".to_owned()] {
        let (status, answer) = post(
            &router,
            "/v1/records/corrections",
            &json!({
                "schemaId": "haccp.temperature.v1",
                "fields": temperature_fields(),
                "correctsReceiptId": corrects,
                "reason": "typo",
            }),
            &owner,
        )
        .await;
        if corrects.len() == 64 {
            assert_eq!(status, StatusCode::NOT_FOUND, "{answer}");
            assert_eq!(answer["error"], "unknown_receipt");
        } else {
            assert_eq!(status, StatusCode::BAD_REQUEST, "{answer}");
            assert_eq!(answer["fields"][0]["code"], "invalid_receipt_id");
        }
    }
    assert!(receipt_lines("t-rec-unknown").is_empty());

    // A missing reason is refused too.
    let (status, answer) = post(
        &router,
        "/v1/records/corrections",
        &json!({
            "schemaId": "haccp.temperature.v1",
            "fields": temperature_fields(),
            "correctsReceiptId": "a1".repeat(32),
            "reason": "   ",
        }),
        &owner,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(answer["fields"][0]["field"], "reason");
}

#[tokio::test]
async fn a_correction_cannot_reach_another_tenants_receipt() {
    let app = test_app();
    let store = app.store();
    let owner_a = seed_session(&store, "t-rec-iso-a", "u-a", "a@example.com", "owner");
    let owner_b = seed_session(&store, "t-rec-iso-b", "u-b", "b@example.com", "owner");
    activate(&store, "t-rec-iso-a", "haccp");
    activate(&store, "t-rec-iso-b", "haccp");

    let (status, sealed) = post(
        &app.router(&owner_a),
        "/v1/records",
        &json!({ "schemaId": "haccp.temperature.v1", "fields": temperature_fields() }),
        &owner_a,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{sealed}");
    let id_a = sealed["receiptId"].as_str().expect("id");

    // B citing A's receipt is the same 404 as a receipt that does not exist:
    // the answer never confirms another tenant holds it.
    let (status, answer) = post(
        &app.router(&owner_b),
        "/v1/records/corrections",
        &json!({
            "schemaId": "haccp.temperature.v1",
            "fields": temperature_fields(),
            "correctsReceiptId": id_a,
            "reason": "cross-tenant attempt",
        }),
        &owner_b,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{answer}");
    assert_eq!(answer["error"], "unknown_receipt");
    assert!(receipt_lines("t-rec-iso-b").is_empty());

    // B seals into its own log: its own chain, from the genesis.
    let (status, own) = post(
        &app.router(&owner_b),
        "/v1/records",
        &json!({ "schemaId": "haccp.temperature.v1", "fields": temperature_fields() }),
        &owner_b,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{own}");
    assert_eq!(own["treeSize"], 1);
    assert_eq!(own["prevHash"], GENESIS_PREV_HASH);
    assert_ne!(own["receiptId"], id_a);
    let log_a = receipt_lines("t-rec-iso-a").join("\n");
    let log_b = receipt_lines("t-rec-iso-b").join("\n");
    assert!(log_a.contains(id_a));
    assert!(!log_a.contains(own["receiptId"].as_str().expect("id")));
    assert!(!log_b.contains(id_a));
}

#[tokio::test]
async fn the_same_idempotency_key_seals_one_record() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t-rec-idem", "u-own", "o@example.com", "owner");
    activate(&store, "t-rec-idem", "haccp");
    let router = app.router(&owner);

    let body = json!({
        "schemaId": "haccp.temperature.v1",
        "fields": temperature_fields(),
        "idempotencyKey": "capture-1",
    });
    let (status, first) = post(&router, "/v1/records", &body, &owner).await;
    assert_eq!(status, StatusCode::OK, "{first}");
    let (status, second) = post(&router, "/v1/records", &body, &owner).await;
    assert_eq!(status, StatusCode::OK, "{second}");
    assert_eq!(first, second, "a retry returns the first answer");
    assert_eq!(receipt_lines("t-rec-idem").len(), 1, "one receipt only");

    // The same key with a different record is a conflict, not a second seal.
    let mut changed = body.clone();
    changed["fields"]["milli_celsius"] = json!(3400);
    let (status, answer) = post(&router, "/v1/records", &changed, &owner).await;
    assert_eq!(status, StatusCode::CONFLICT, "{answer}");
    assert_eq!(answer["error"], "idempotency_conflict");
    assert_eq!(receipt_lines("t-rec-idem").len(), 1);
}

/// POSTs a raw body string to `uri` and returns `(status, json)`.
async fn post_raw(router: &Router, uri: &str, body: &str, token: &str) -> (StatusCode, Value) {
    let response = send(
        router,
        Request::builder()
            .method("POST")
            .uri(uri)
            .header(AUTHORIZATION, format!("Bearer {token}"))
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_owned()))
            .expect("request"),
    )
    .await;
    let status = response.status();
    (status, json_body(response).await)
}

#[tokio::test]
async fn a_duplicate_key_or_an_unknown_envelope_field_is_a_bad_request() {
    let app = test_app();
    let store = app.store();
    let owner = seed_session(&store, "t-rec-parse", "u-own", "o@example.com", "owner");
    activate(&store, "t-rec-parse", "haccp");
    let router = app.router(&owner);

    // R0.6: duplicate keys are refused over the raw body, before signing.
    let (status, answer) = post_raw(
        &router,
        "/v1/records",
        r#"{"schemaId":"haccp.temperature.v1","fields":{"milli_celsius":1,"milli_celsius":2,"sensor_id":"p","stage":"storage"}}"#,
        &owner,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(answer["error"], "invalid_request");
    assert!(
        answer["detail"]
            .as_str()
            .unwrap_or("")
            .contains("duplicate key"),
        "{answer}"
    );

    // The envelope is closed: a key it does not declare is an error, never ignored.
    let (status, answer) = post_raw(
        &router,
        "/v1/records",
        r#"{"schemaId":"haccp.temperature.v1","fields":{},"kind_code":7}"#,
        &owner,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(answer["error"], "invalid_request");
    assert!(receipt_lines("t-rec-parse").is_empty());
}

#[tokio::test]
async fn a_read_only_role_cannot_seal_records() {
    let app = test_app();
    let store = app.store();
    let verifier = seed_session(&store, "t-rec-role", "u-ver", "v@example.com", "verifier");
    activate(&store, "t-rec-role", "haccp");

    let body = json!({ "schemaId": "haccp.temperature.v1", "fields": temperature_fields() });
    for uri in ["/v1/records", "/v1/records/corrections"] {
        let (status, answer) = post(&app.router(&verifier), uri, &body, &verifier).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{uri}: {answer}");
        assert_eq!(answer["error"], "forbidden");
    }

    // The static operator token names no tenant: the typed routes refuse it.
    let (status, _) = post(
        &app.router("operator-secret"),
        "/v1/records",
        &body,
        "operator-secret",
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(receipt_lines("t-rec-role").is_empty());
}
