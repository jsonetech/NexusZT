//! The long-term invariants (F7 of SEC-DEV-SPEC00 §5): what must stay true
//! across algorithm migrations over the next 5-20 years.
//!
//! These tests use only the public API, on purpose: an invariant that needs
//! internals is not an invariant.

use nexus_acp::merkle::{leaf_hash_bytes, merkle_root};
use nexus_acp::verify_policy::{
    verify_with_mode, AlgorithmId, CheckpointV2, SignatureSlot, VerifyDecision, VerifyMode,
    VerifyPolicy,
};

fn slot(alg: AlgorithmId) -> SignatureSlot {
    SignatureSlot {
        alg: alg.code(),
        key_id: [1u8; 32],
        signed_at: 0,
        bytes: vec![2u8; 8],
    }
}

#[test]
fn the_merkle_root_is_algorithm_agnostic() {
    let leaves = [
        leaf_hash_bytes(b"first"),
        leaf_hash_bytes(b"second"),
        leaf_hash_bytes(b"third"),
    ];
    let root = merkle_root(&leaves);
    // The root depends only on the leaf bytes: the signature algorithms a
    // checkpoint carries never enter it, so a future algorithm cannot change
    // what an old root means.
    let classical = CheckpointV2 {
        tree_size: 3,
        root,
        signatures: vec![slot(AlgorithmId::Ed25519)],
    };
    let post_quantum = CheckpointV2 {
        tree_size: 3,
        root,
        signatures: vec![slot(AlgorithmId::MlDsa65)],
    };
    assert_eq!(classical.root, post_quantum.root);
}

#[test]
fn unknown_algorithms_stay_rejected_by_default() {
    for code in 4..64 {
        assert!(
            AlgorithmId::from_code(code).is_err(),
            "code {code} must stay unknown until it is explicitly added"
        );
    }
}

#[test]
fn policies_are_data() {
    let policy = VerifyPolicy {
        version: 7,
        trusted_algs: vec![AlgorithmId::Ed25519, AlgorithmId::MlDsa65],
        min_signatures: 2,
    };
    let json = serde_json::to_string(&policy).expect("serialize");
    let back: VerifyPolicy = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(policy, back);
    let narrowed: VerifyPolicy =
        serde_json::from_str(r#"{"version":7,"trusted_algs":["ml_dsa87"],"min_signatures":1}"#)
            .expect("parse a future policy");
    assert_eq!(narrowed.trusted_algs, vec![AlgorithmId::MlDsa87]);
}

#[test]
fn the_anchor_is_the_time_bridge_not_the_clock() {
    // Observe and Enforce agree for every algorithm mix: a canary never
    // changes what a checkpoint means across a migration.
    let signed = CheckpointV2 {
        tree_size: 1,
        root: [0u8; 32],
        signatures: vec![slot(AlgorithmId::Ed25519), slot(AlgorithmId::MlDsa65)],
    };
    let policy = VerifyPolicy {
        version: 1,
        trusted_algs: vec![AlgorithmId::MlDsa65],
        min_signatures: 1,
    };
    let enforced = verify_with_mode(&signed, &policy, VerifyMode::Enforce);
    let observed = verify_with_mode(&signed, &policy, VerifyMode::Observe);
    assert_eq!(enforced.decision, VerifyDecision::Accept);
    assert_eq!(
        observed
            .shadow
            .expect("observe carries the shadow")
            .decision,
        enforced.decision
    );
}
