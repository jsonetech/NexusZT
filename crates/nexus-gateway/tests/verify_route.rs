//! Integration tests for the public verifier (`POST /v1/verify`): the route is
//! public, it decides a real bundle from its contents alone, and it bounds
//! what an anonymous caller can send.
//!
//! Every bundle is built here from real signed receipts: the receipt chain is
//! signed by one installation key, the Merkle leaves are the log's
//! (`leaf_hash` of the signed record) and the proof is RFC 9162's. The route
//! never reads a tenant log, so the only state a test needs is the signing key
//! directory and a throwaway auth database.

use std::path::Path;

use axum::{
    body::{to_bytes, Body},
    http::{header::CONTENT_TYPE, Request, StatusCode},
    Router,
};
use nexus_acp::merkle::{inclusion_proof, leaf_hash, merkle_root};
use nexus_acp::policy::Decision;
use nexus_acp::spi::ReceiptSigner as _;
use nexus_acp::{
    build_v1_2, encode_hex, sign_with_spi, DecidedBy, ReceiptBuildInput, ReceiptKind,
    ReceiptV12BuildInput, SignedReceipt, TurnCounters, Verdict, GENESIS_PREV_HASH,
};
use nexus_acp_nexus::{signing_key, CryptoReceiptSigner};
use nexus_core::config::{AuthnConfig, Config};
use nexus_gateway::{build_router, AppState};
use serde_json::{json, Value};
use tower::ServiceExt;

/// The `count` receipts of one chain, oldest first, signed by one key.
fn signed_chain(dir: &Path, count: usize) -> Vec<SignedReceipt> {
    let signer = CryptoReceiptSigner::new(
        signing_key::load_or_create_signer(dir).expect("the test signing key"),
    );
    let kid = signer.kid();
    let mut receipts = Vec::with_capacity(count);
    let mut previous = GENESIS_PREV_HASH.to_owned();
    for sequence in 0..count as u64 {
        let params = json!({
            "sessionId": "bundle",
            "toolCall": { "toolCallId": format!("call-{sequence}"), "kind": "test" },
        });
        let verdict = Verdict {
            decision: Decision::Allow,
            option_id: None,
            rule_id: "K1.allow",
        };
        let receipt = build_v1_2(&ReceiptV12BuildInput {
            base: ReceiptBuildInput {
                params: &params,
                verdict: &verdict,
                policy_hash: "policy",
                counters: &TurnCounters::default(),
                ts: "2026-12-22T00:00:00Z",
                kid: &kid,
                seq: sequence,
                prev_hash: &previous,
                decided_by: DecidedBy::Protocol,
                final_outcome: json!({ "kindCode": ReceiptKind::Decision.code() }),
                breaker_open: false,
                redaction: "hash-only",
            },
            kind: ReceiptKind::Decision,
            decision_ref: None,
            posture_ref: None,
            gap: None,
        });
        let signed = sign_with_spi(&signer, receipt).expect("sign");
        previous = signed.payload_sha256.clone();
        receipts.push(signed);
    }
    receipts
}

/// A complete bundle proving the `index`-th of `count` receipts.
fn bundle(dir: &Path, count: usize, index: usize) -> Value {
    let receipts = signed_chain(dir, count);
    let leaves: Vec<[u8; 32]> = receipts
        .iter()
        .map(|signed| leaf_hash(&serde_json::to_value(signed).expect("serialize")).expect("leaf"))
        .collect();
    let proof = inclusion_proof(&leaves, index as u64).expect("proof");
    json!({
        "receipt": receipts[index],
        "leafIndex": index,
        "treeSize": count,
        "root": encode_hex(&merkle_root(&leaves)),
        "inclusionProof": proof.iter().map(|hash| encode_hex(hash)).collect::<Vec<_>>(),
        "expectedPrevHash": if index == 0 { GENESIS_PREV_HASH.to_owned() } else { receipts[index - 1].payload_sha256.clone() },
    })
}

fn router(dir: &Path) -> Router {
    let mut config = Config::default();
    config.gateway.token = "operator-secret".to_owned();
    config.authn = Some(AuthnConfig {
        database: Some(dir.join("tenants.sqlite3")),
    });
    build_router(AppState::new(config))
}

/// Posts `body` (serialized) to the verifier, with no credential at all.
async fn post(router: &Router, body: &Value) -> (StatusCode, Value) {
    let response = router
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/verify")
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string()))
                .expect("request"),
        )
        .await
        .expect("response");
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

fn check<'a>(verdict: &'a Value, id: &str) -> &'a Value {
    verdict["checks"]
        .as_array()
        .expect("checks")
        .iter()
        .find(|check| check["id"] == id)
        .unwrap_or_else(|| panic!("{id} is in the verdict: {verdict}"))
}

#[tokio::test]
async fn a_valid_bundle_verifies_without_any_account() {
    let dir = tempfile::tempdir().expect("temp dir");
    let bundle = bundle(dir.path(), 8, 4);
    let (status, verdict) = post(&router(dir.path()), &bundle).await;
    assert_eq!(status, StatusCode::OK, "{verdict}");
    assert_eq!(verdict["valid"], true, "{verdict}");
    assert_eq!(check(&verdict, "receipt_signature")["status"], "ok");
    assert_eq!(check(&verdict, "merkle_inclusion")["status"], "ok");
    assert_eq!(check(&verdict, "checkpoint_root")["status"], "ok");
    assert_eq!(check(&verdict, "tsa_token")["status"], "not_present");
    let proves = verdict["proves"].as_array().expect("proves");
    assert!(proves
        .iter()
        .any(|claim| claim.as_str().unwrap_or("").contains("signed by the key")));
    let does_not_prove = verdict["doesNotProve"].as_array().expect("doesNotProve");
    assert!(does_not_prove
        .iter()
        .any(|claim| claim.as_str().unwrap_or("").contains("true")));
}

#[tokio::test]
async fn a_tampered_receipt_is_refused() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut bundle = bundle(dir.path(), 8, 4);
    bundle["receipt"]["receipt"]["ruleId"] = json!("K2.deny");
    let (status, verdict) = post(&router(dir.path()), &bundle).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(verdict["valid"], false);
    assert_eq!(check(&verdict, "receipt_signature")["status"], "failed");
}

#[tokio::test]
async fn a_tampered_proof_is_refused() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut bundle = bundle(dir.path(), 8, 4);
    let first = bundle["inclusionProof"][0]
        .as_str()
        .expect("hex")
        .to_owned();
    let (head, tail) = first.split_at(1);
    bundle["inclusionProof"][0] = json!(format!("{}{tail}", if head == "0" { "1" } else { "0" }));
    let (status, verdict) = post(&router(dir.path()), &bundle).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(verdict["valid"], false);
    assert_eq!(check(&verdict, "merkle_inclusion")["status"], "failed");
    assert_eq!(check(&verdict, "checkpoint_root")["status"], "failed");
}

#[tokio::test]
async fn a_wrong_root_is_refused() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut bundle = bundle(dir.path(), 8, 4);
    bundle["root"] = json!("11".repeat(32));
    let (status, verdict) = post(&router(dir.path()), &bundle).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(verdict["valid"], false);
    assert_eq!(check(&verdict, "merkle_inclusion")["status"], "failed");
    assert_eq!(check(&verdict, "checkpoint_root")["status"], "failed");
}

#[tokio::test]
async fn a_body_that_is_not_a_bundle_is_a_400() {
    let dir = tempfile::tempdir().expect("temp dir");
    let (status, answer) = post(&router(dir.path()), &json!({"receipt": "nope"})).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(answer["error"], "invalid_request");
}

#[tokio::test]
async fn an_oversized_body_is_refused_with_413() {
    let dir = tempfile::tempdir().expect("temp dir");
    let body = format!(
        r#"{{"receipt":"{}"}}"#,
        "x".repeat(nexus_gateway::routes::verify::VERIFY_MAX_BODY_BYTES)
    );
    let response = router(dir.path())
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/verify")
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(body))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
}

#[tokio::test]
async fn an_attached_timestamp_must_cover_the_checkpoint_root() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut bundle = bundle(dir.path(), 4, 1);
    // The fixture TSA token covers tests/fixtures/tsa/data.txt, never this root.
    let fixture = |name: &str| {
        std::fs::read(format!(
            "{}/tests/fixtures/tsa/{name}",
            env!("CARGO_MANIFEST_DIR")
        ))
        .expect("fixture")
    };
    bundle["tsaToken"] = json!(encode_hex(&fixture("resp.tsr")));
    bundle["tsaRoots"] = json!([encode_hex(&fixture("ca.der"))]);
    let (status, verdict) = post(&router(dir.path()), &bundle).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(verdict["valid"], false);
    let tsa = check(&verdict, "tsa_token");
    assert_eq!(tsa["status"], "failed");
    assert!(
        tsa["detail"]
            .as_str()
            .unwrap_or("")
            .contains("does not cover the checkpoint root"),
        "{tsa}"
    );

    // A token with no trusted roots is refused, not silently unchecked.
    bundle["tsaRoots"] = json!([]);
    let (_, verdict) = post(&router(dir.path()), &bundle).await;
    let tsa = check(&verdict, "tsa_token");
    assert_eq!(tsa["status"], "failed");
    assert!(tsa["detail"]
        .as_str()
        .unwrap_or("")
        .contains("no trusted roots"));
}

#[tokio::test]
async fn the_verifier_is_rate_limited_like_login() {
    let dir = tempfile::tempdir().expect("temp dir");
    let router = router(dir.path());
    let bundle = bundle(dir.path(), 4, 1);
    let mut limited = None;
    for attempt in 0..6 {
        let (status, answer) = post(&router, &bundle).await;
        if status == StatusCode::TOO_MANY_REQUESTS {
            limited = Some((attempt, answer));
            break;
        }
        assert_eq!(status, StatusCode::OK, "attempt {attempt}: {answer}");
    }
    let (attempt, answer) = limited.expect("the sixth request is limited");
    assert_eq!(attempt, 5);
    assert_eq!(answer["error"], "too many attempts");
}
