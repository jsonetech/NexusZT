//! Calls the C ABI the way a native consumer would, and pins the header.

use nexus_acp::merkle::{consistency_proof, inclusion_proof, leaf_hash_bytes, merkle_root};
use nexus_acp::policy::{Decision, Verdict};
use nexus_acp::receipt::{
    build_v1_1, sign_with_spi, DecidedBy, ReceiptBuildInput, GENESIS_PREV_HASH,
};
use nexus_acp::spi::{ReceiptSigner as _, TurnCounters};
use nexus_acp::verify_policy::{AlgorithmId, CheckpointV2, SignatureSlot};
use nexus_acp_ffi::codes;
use nexus_acp_ffi::{
    nexus_acp_verify_checkpoint, nexus_acp_verify_consistency, nexus_acp_verify_inclusion,
    nexus_acp_verify_receipt,
};
use nexus_acp_nexus::CryptoReceiptSigner;
use nexus_crypto::Ed25519ReceiptSigner;
use serde_json::json;

const HEADER: &str = include_str!("../include/nexus_acp.h");

#[test]
fn the_header_declares_exactly_the_exported_functions() {
    for name in [
        "nexus_acp_verify_inclusion",
        "nexus_acp_verify_consistency",
        "nexus_acp_verify_receipt",
        "nexus_acp_verify_checkpoint",
    ] {
        assert_eq!(
            HEADER.matches(name).count(),
            1,
            "the header must declare {name} exactly once"
        );
    }
    assert_eq!(
        HEADER.matches("nexus_acp_verify_").count(),
        4,
        "the header declares a function this crate does not export"
    );
}

#[test]
fn the_header_mirrors_the_code_table() {
    for (name, value) in [
        ("NEXUS_ACP_OK", codes::OK),
        ("NEXUS_ACP_ERR_VERIFICATION", codes::ERR_VERIFICATION),
        ("NEXUS_ACP_ERR_CHAIN", codes::ERR_CHAIN),
        ("NEXUS_ACP_ERR_PROOF", codes::ERR_PROOF),
        ("NEXUS_ACP_ERR_UNKNOWN_ALG", codes::ERR_UNKNOWN_ALG),
        ("NEXUS_ACP_ERR_POLICY", codes::ERR_POLICY),
        ("NEXUS_ACP_ERR_MALFORMED", codes::ERR_MALFORMED),
        ("NEXUS_ACP_ERR_NULL_PTR", codes::ERR_NULL_PTR),
        ("NEXUS_ACP_ERR_INTERNAL", codes::ERR_INTERNAL),
    ] {
        let expected = if value < 0 {
            format!("#define {name} ({value})")
        } else {
            format!("#define {name} {value}")
        };
        assert!(HEADER.contains(&expected), "missing `{expected}`");
    }
}

#[test]
fn inclusion_and_consistency_proofs_round_trip_through_the_abi() {
    let records: [&[u8]; 4] = [b"alpha", b"beta", b"gamma", b"delta"];
    let leaves: Vec<[u8; 32]> = records.iter().map(|r| leaf_hash_bytes(r)).collect();
    let root = merkle_root(&leaves);
    let proof = inclusion_proof(&leaves, 2).expect("proof").concat();

    let code = unsafe {
        nexus_acp_verify_inclusion(
            records[2].as_ptr(),
            records[2].len(),
            2,
            4,
            proof.as_ptr(),
            proof.len(),
            root.as_ptr(),
        )
    };
    assert_eq!(code, codes::OK);

    let wrong_index = unsafe {
        nexus_acp_verify_inclusion(
            records[2].as_ptr(),
            records[2].len(),
            1,
            4,
            proof.as_ptr(),
            proof.len(),
            root.as_ptr(),
        )
    };
    assert_eq!(wrong_index, codes::ERR_PROOF);

    let null_root = unsafe {
        nexus_acp_verify_inclusion(
            records[2].as_ptr(),
            records[2].len(),
            2,
            4,
            proof.as_ptr(),
            proof.len(),
            std::ptr::null(),
        )
    };
    assert_eq!(null_root, codes::ERR_NULL_PTR);

    let ragged = unsafe {
        nexus_acp_verify_inclusion(
            records[2].as_ptr(),
            records[2].len(),
            2,
            4,
            proof.as_ptr(),
            proof.len() - 1,
            root.as_ptr(),
        )
    };
    assert_eq!(ragged, codes::ERR_MALFORMED);

    let old_root = merkle_root(&leaves[..2]);
    let consistency = consistency_proof(&leaves, 2, 4).expect("proof").concat();
    let ok = unsafe {
        nexus_acp_verify_consistency(
            2,
            4,
            consistency.as_ptr(),
            consistency.len(),
            old_root.as_ptr(),
            root.as_ptr(),
        )
    };
    assert_eq!(ok, codes::OK);
    let rewritten = [0xdeu8; 32];
    let detected = unsafe {
        nexus_acp_verify_consistency(
            2,
            4,
            consistency.as_ptr(),
            consistency.len(),
            rewritten.as_ptr(),
            root.as_ptr(),
        )
    };
    assert_eq!(detected, codes::ERR_PROOF);
}

fn signed_receipt(seq: u64, prev_hash: &str) -> (serde_json::Value, String) {
    let signer = CryptoReceiptSigner::new(Ed25519ReceiptSigner::from_bytes(&[1u8; 32]));
    let params = json!({"sessionId": "ffi", "toolCall": {"toolCallId": "tc1", "kind": "read"}});
    let verdict = Verdict {
        decision: Decision::Allow,
        option_id: None,
        rule_id: "K3.allow_kind",
    };
    let receipt = build_v1_1(&ReceiptBuildInput {
        params: &params,
        verdict: &verdict,
        policy_hash: "aa",
        counters: &TurnCounters::default(),
        ts: "2026-12-12T00:00:00Z",
        kid: &signer.kid(),
        seq,
        prev_hash,
        decided_by: DecidedBy::Policy,
        final_outcome: json!({"outcome": "selected"}),
        breaker_open: false,
        redaction: "root-relative",
    });
    let signed = sign_with_spi(&signer, receipt).expect("signing succeeds");
    (
        serde_json::to_value(&signed).expect("serialize"),
        signed.payload_sha256,
    )
}

fn call_receipt(value: &serde_json::Value, expected_prev: Option<&str>) -> i32 {
    let json = serde_json::to_vec(value).expect("serialize");
    let (prev, len) = match expected_prev {
        Some(prev) => (prev.as_ptr(), prev.len()),
        None => (std::ptr::null(), 0),
    };
    unsafe { nexus_acp_verify_receipt(json.as_ptr(), json.len(), prev, len) }
}

#[test]
fn a_signed_receipt_round_trips_and_a_tampered_one_is_refused() {
    let (first, first_hash) = signed_receipt(0, GENESIS_PREV_HASH);
    assert_eq!(call_receipt(&first, None), codes::OK);
    let (second, _) = signed_receipt(1, &first_hash);
    assert_eq!(call_receipt(&second, Some(&first_hash)), codes::OK);
    assert_ne!(call_receipt(&second, Some(GENESIS_PREV_HASH)), codes::OK);

    let mut tampered = first.clone();
    tampered["receipt"]["ruleId"] = json!("K9.tampered");
    assert_eq!(call_receipt(&tampered, None), codes::ERR_VERIFICATION);

    let garbage = json!({"not": "a receipt"});
    assert_eq!(call_receipt(&garbage, None), codes::ERR_MALFORMED);
}

fn slot(alg: AlgorithmId) -> SignatureSlot {
    SignatureSlot {
        alg: alg.code(),
        key_id: [1u8; 32],
        signed_at: 0,
        bytes: vec![2u8; 8],
    }
}

fn call_checkpoint(checkpoint: &CheckpointV2, policy: &serde_json::Value, mode: u32) -> (i32, i32) {
    let checkpoint = serde_json::to_vec(checkpoint).expect("serialize");
    let policy = serde_json::to_vec(policy).expect("serialize");
    let mut shadow = i32::MIN;
    let code = unsafe {
        nexus_acp_verify_checkpoint(
            checkpoint.as_ptr(),
            checkpoint.len(),
            policy.as_ptr(),
            policy.len(),
            mode,
            &mut shadow,
        )
    };
    (code, shadow)
}

#[test]
fn checkpoint_policy_outcomes_map_onto_the_code_table() {
    let checkpoint = CheckpointV2 {
        tree_size: 3,
        root: [0xde; 32],
        signatures: vec![slot(AlgorithmId::Ed25519)],
    };
    let pq_only = json!({"version": 1, "trusted_algs": ["ml_dsa65"], "min_signatures": 1});
    assert_eq!(
        call_checkpoint(&checkpoint, &pq_only, 0),
        (codes::ERR_POLICY, codes::ERR_POLICY)
    );
    assert_eq!(
        call_checkpoint(&checkpoint, &pq_only, 1),
        (codes::OK, codes::ERR_POLICY),
        "Observe accepts, but the shadow reports what Enforce would reject"
    );

    let classical = json!({"version": 1, "trusted_algs": ["ed25519"], "min_signatures": 1});
    assert_eq!(
        call_checkpoint(&checkpoint, &classical, 0),
        (codes::OK, codes::OK)
    );

    let unknown = CheckpointV2 {
        tree_size: 3,
        root: [0xde; 32],
        signatures: vec![
            slot(AlgorithmId::Ed25519),
            SignatureSlot {
                alg: 99,
                ..slot(AlgorithmId::Ed25519)
            },
        ],
    };
    assert_eq!(
        call_checkpoint(&unknown, &classical, 0),
        (codes::ERR_UNKNOWN_ALG, codes::ERR_UNKNOWN_ALG)
    );
    assert_eq!(
        call_checkpoint(&checkpoint, &json!("garbage"), 0),
        (codes::ERR_MALFORMED, codes::ERR_MALFORMED),
        "early errors write the shadow too"
    );
    assert_eq!(
        call_checkpoint(&checkpoint, &classical, 7),
        (codes::ERR_MALFORMED, codes::ERR_MALFORMED)
    );
}
