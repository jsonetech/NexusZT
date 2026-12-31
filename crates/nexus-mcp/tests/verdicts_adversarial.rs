// SPDX-License-Identifier: Apache-2.0
//! Adversarial MCP requests: malicious parameters, path traversal, reserved
//! names, and write attempts on read-only tools. Every tool must fail closed
//! with a structured error, never a panic. Adversarial counterpart to
//! `verdicts.rs` (Anexo C, Fase 3).

use nexus_acp::merkle::{
    consistency_proof, inclusion_proof, leaf_hash_bytes, merkle_root, verify_consistency,
    verify_inclusion,
};
use nexus_acp::receipt::{verify_receipt_strict, SignedReceipt};
use nexus_acp::verify_policy::{
    AlgorithmId, CheckpointV2, SignatureSlot, VerifyMode, VerifyPolicy,
};
use nexus_mcp::verify::Decision;
use nexus_mcp::{NexusMcp, VerifyAttestationRequest};
use serde_json::{json, Value};

fn server() -> NexusMcp {
    NexusMcp::new()
}

fn golden_vector() -> Value {
    serde_json::from_value(json!({
        "receipt": {"sessionId": "s", "toolCall": {"toolCallId": "tc-1", "kind": "read"}, "verdict": {"decision": "allow"}, "policyHash": "aa", "counters": {}, "ts": "2026-12-15T00:00:00Z", "kid": "0000000000000000", "seq": 1, "prevHash": "0000000000000000000000000000000000000000000000000000000000000000", "decidedBy": "policy", "finalOutcome": {"outcome": "selected"}, "breakerOpen": false, "redaction": "hash-only"},
        "payloadSha256": "0000000000000000000000000000000000000000000000000000000000000000",
        "signatureHex": "0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
        "publicKeyHex": "0000000000000000000000000000000000000000000000000000000000000000",
        "kid": "0000000000000000",
        "alg": "Ed25519"
    }))
    .expect("golden vector")
}

#[test]
fn verify_attestation_rejects_path_traversal_attestation() {
    let server = server();
    let attestation = json!({"../../etc/passwd": "malicious"});
    let verdict = server.verify_attestation(rmcp::handler::server::wrapper::Parameters(
        VerifyAttestationRequest {
            attestation,
            expected_prev_hash: None,
        },
    ));
    assert!(
        !verdict.0.valid,
        "path traversal attestation must be invalid, got {:?}",
        verdict.0
    );
    assert_eq!(verdict.0.code, "malformed_attestation");
}

#[test]
fn verify_attestation_rejects_reserved_windows_names() {
    let server = server();
    for name in ["CON", "PRN", "AUX", "NUL", "COM1", "LPT1"] {
        let attestation = json!({name: "x"});
        let verdict = server.verify_attestation(rmcp::handler::server::wrapper::Parameters(
            VerifyAttestationRequest {
                attestation,
                expected_prev_hash: None,
            },
        ));
        assert!(
            !verdict.0.valid,
            "reserved name {name} must be rejected, got {:?}",
            verdict.0
        );
    }
}

#[test]
fn verify_checkpoint_rejects_unknown_algorithm() {
    let checkpoint = CheckpointV2 {
        tree_size: 1,
        root: [0x42; 32],
        signatures: vec![SignatureSlot {
            alg: 0xffu32, // unknown algorithm
            key_id: [1u8; 32],
            signed_at: 0,
            bytes: vec![2u8; 8],
        }],
    };
    let policy = VerifyPolicy {
        version: 1,
        trusted_algs: vec![AlgorithmId::Ed25519],
        min_signatures: 1,
    };
    // With a trusted policy that excludes the unknown algorithm, the verdict
    // must be Reject — an unknown algorithm must never be accepted.
    let verdict = nexus_mcp::verify::verify_checkpoint(
        &serde_json::to_value(&checkpoint).expect("serialize"),
        &policy,
        VerifyMode::Enforce,
    )
    .expect("checkpoint parses");
    assert_eq!(
        verdict.decision,
        Decision::Reject,
        "unknown algorithm checkpoint must be rejected"
    );
}

#[test]
fn merkle_proof_rejects_out_of_range_leaf_index() {
    let leaves: Vec<[u8; 32]> = vec![
        leaf_hash_bytes(b"a"),
        leaf_hash_bytes(b"b"),
        leaf_hash_bytes(b"c"),
    ];
    let root = merkle_root(&leaves);
    // Index 3 is out of range for a 3-leaf tree: proof generation must fail.
    assert!(inclusion_proof(&leaves, 3).is_none());
    // Verification against a non-existent leaf must fail.
    let bad_proof = inclusion_proof(&leaves, 0).expect("proof for leaf 0");
    assert!(
        !verify_inclusion(&[0xff; 32], 3, 3, &bad_proof, &root),
        "out-of-range index must not verify"
    );
}

#[test]
fn consistency_proof_rejects_smaller_second_tree() {
    let leaves1: Vec<[u8; 32]> = vec![leaf_hash_bytes(b"a"), leaf_hash_bytes(b"b")];
    let leaves2: Vec<[u8; 32]> = vec![leaf_hash_bytes(b"a")]; // smaller: shrink attack
    let root1 = merkle_root(&leaves1);
    let root2 = merkle_root(&leaves2);
    // A consistency proof from a larger tree to a smaller one (shrink attack)
    // must not be producible; if it is, verification must reject it.
    match consistency_proof(&leaves1, 2, 1) {
        None => {} // correctly refused to produce a shrink proof
        Some(proof) => {
            assert!(
                !verify_consistency(1, &root2, 2, &root1, &proof),
                "shrink attack must be rejected"
            );
        }
    }
}

#[test]
fn signed_receipt_rejects_malformed_hex_signature() {
    let mut receipt = golden_vector();
    receipt["signatureHex"] = json!("not-hex-at-all!!!");
    let signed: SignedReceipt = serde_json::from_value(receipt).expect("parse");
    assert!(
        verify_receipt_strict(&signed, None).is_err(),
        "malformed hex signature must fail verification"
    );
}

#[test]
fn signed_receipt_rejects_wrong_kid_length() {
    let mut receipt = golden_vector();
    receipt["kid"] = json!("short");
    let signed: SignedReceipt = serde_json::from_value(receipt).expect("parse");
    assert!(
        verify_receipt_strict(&signed, None).is_err(),
        "kid must be 16 hex chars"
    );
}

#[test]
fn unsigned_checkpoint_is_not_accepted() {
    // An unsigned checkpoint must not be accepted.
    let checkpoint = CheckpointV2 {
        tree_size: 1,
        root: [0x00; 32],
        signatures: Vec::new(),
    };
    let policy = VerifyPolicy {
        version: 1,
        trusted_algs: vec![AlgorithmId::Ed25519],
        min_signatures: 1,
    };
    let verdict = nexus_mcp::verify::verify_checkpoint(
        &serde_json::to_value(&checkpoint).expect("serialize"),
        &policy,
        VerifyMode::Enforce,
    )
    .expect("checkpoint parses");
    assert_eq!(verdict.decision, Decision::Reject);
}
