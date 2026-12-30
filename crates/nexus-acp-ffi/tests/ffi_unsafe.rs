// SPDX-License-Identifier: Apache-2.0
//! FFI memory-safety tests: malformed inputs to the C ABI must be rejected
//! with the documented error codes, never a panic or memory corruption.
//! Adversarial counterpart to `ffi.rs` (Anexo C, Fase 2).

use nexus_acp::merkle::{inclusion_proof, leaf_hash_bytes, merkle_root, verify_inclusion};
use nexus_acp::receipt::{
    build_v1_1, sign_with_spi, DecidedBy, ReceiptBuildInput, GENESIS_PREV_HASH,
};
use nexus_acp::spi::{ReceiptSigner as _, TurnCounters};
use nexus_acp::verify_policy::{AlgorithmId, CheckpointV2, SignatureSlot, VerifyMode};
use nexus_acp_ffi::codes;
use nexus_acp_ffi::{
    nexus_acp_verify_checkpoint, nexus_acp_verify_consistency, nexus_acp_verify_inclusion,
    nexus_acp_verify_receipt,
};
use nexus_acp_nexus::CryptoReceiptSigner;
use nexus_crypto::Ed25519ReceiptSigner;
use serde_json::json;

fn signer() -> CryptoReceiptSigner {
    CryptoReceiptSigner::new(Ed25519ReceiptSigner::from_bytes([7u8; 32]))
}

fn signed_receipt() -> (CryptoReceiptSigner, Vec<u8>) {
    let signer = signer();
    let params = json!({
        "sessionId": "s",
        "toolCall": { "toolCallId": "tc-1", "kind": "read" },
        "verdict": { "decision": "allow" },
        "policyHash": "aa",
        "counters": {},
        "ts": "2026-12-15T00:00:00Z",
        "kid": signer.kid(),
        "seq": 1,
        "prevHash": GENESIS_PREV_HASH,
        "decidedBy": "policy",
        "finalOutcome": {},
        "breakerOpen": false,
        "redaction": "hash-only"
    });
    let verdict = nexus_acp::policy::Verdict {
        decision: nexus_acp::policy::Decision::Allow,
        option_id: None,
        rule_id: "K3",
    };
    let body = build_v1_1(&ReceiptBuildInput {
        params: &params,
        verdict: &verdict,
        policy_hash: "aa",
        counters: &TurnCounters::default(),
        ts: "2026-12-15T00:00:00Z",
        kid: &signer.kid(),
        seq: 1,
        prev_hash: GENESIS_PREV_HASH,
        decided_by: DecidedBy::Policy,
        final_outcome: json!({}),
        breaker_open: false,
        redaction: "hash-only",
    });
    let signed = sign_with_spi(&signer, body).expect("sign");
    let bytes = serde_json::to_vec(&signed).expect("serialize");
    (signer, bytes)
}

#[test]
fn null_receipt_bytes_return_malformed_not_panic() {
    // Passing a null pointer / zero length must yield ERR_MALFORMED, not a
    // panic or segfault. The FFI boundary validates length before dereferencing.
    unsafe {
        let code = nexus_acp_verify_receipt(std::ptr::null(), 0);
        assert_eq!(
            code,
            codes::ERR_MALFORMED,
            "null receipt must be ERR_MALFORMED"
        );
    }
}

#[test]
fn empty_receipt_bytes_return_malformed() {
    unsafe {
        let code = nexus_acp_verify_receipt(&[], 0);
        assert_eq!(
            code,
            codes::ERR_MALFORMED,
            "empty receipt must be ERR_MALFORMED"
        );
    }
}

#[test]
fn garbage_bytes_return_malformed_not_crash() {
    let garbage = b"this is not a receipt at all {{{\xff\xfe";
    unsafe {
        let code = nexus_acp_verify_receipt(garbage.as_ptr(), garbage.len());
        assert_eq!(
            code,
            codes::ERR_MALFORMED,
            "garbage bytes must be ERR_MALFORMED, got {code}"
        );
    }
}

#[test]
fn inclusion_proof_with_out_of_range_index_is_refused() {
    let leaves: Vec<[u8; 32]> = vec![
        leaf_hash_bytes(b"a"),
        leaf_hash_bytes(b"b"),
        leaf_hash_bytes(b"c"),
    ];
    let root = merkle_root(&leaves);
    assert!(inclusion_proof(&leaves, 3).is_err(), "index 3 out of range");
    // Verification with an out-of-range leaf index must fail.
    let proof = inclusion_proof(&leaves, 0).expect("proof for leaf 0");
    assert!(
        !verify_inclusion(&[0xffu8; 32], 3, 3, &proof, &root),
        "out-of-range index must not verify"
    );
}

#[test]
fn unknown_algorithm_checkpoint_is_rejected() {
    let checkpoint = CheckpointV2 {
        tree_size: 1,
        root: [0x42; 32],
        signatures: vec![SignatureSlot {
            alg: 0xFFu8, // unknown algorithm code
            key_id: [1u8; 32],
            signed_at: 0,
            bytes: vec![2u8; 8],
        }],
    };
    let policy = nexus_acp::verify_policy::VerifyPolicy {
        version: 1,
        trusted_algs: vec![AlgorithmId::Ed25519],
        min_signatures: 1,
    };
    let verdict = verify_with_mode(&checkpoint, &policy, VerifyMode::Enforce);
    assert_eq!(
        verdict.decision,
        nexus_acp::policy::Decision::Reject,
        "unknown algorithm must be rejected"
    );
}

#[test]
fn tampered_receipt_fails_verification() {
    let (_signer, mut bytes) = signed_receipt();
    // Flip a byte in the middle of the receipt.
    if bytes.len() > 20 {
        bytes[20] ^= 0xff;
    }
    unsafe {
        let code = nexus_acp_verify_receipt(bytes.as_ptr(), bytes.len());
        assert!(
            code != codes::OK,
            "tampered receipt must not verify as OK, got {code}"
        );
    }
}
