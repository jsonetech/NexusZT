//! The long-term invariants (F7 of SEC-DEV-SPEC00 §5): what must stay true
//! across algorithm migrations over the next 5-20 years.
//!
//! These tests use only the public API, on purpose: an invariant that needs
//! internals is not an invariant.

use ed25519_dalek::{Signer, Verifier};
use nexus_acp::merkle::{inclusion_proof, leaf_hash_bytes, merkle_root, verify_inclusion};
use nexus_acp::verify_policy::{
    verify_with_mode, AlgorithmId, CheckpointV2, SignatureSlot, VerifyDecision, VerifyMode,
    VerifyPolicy,
};
use sha2::{Digest, Sha256};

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
    let raw = [&b"first"[..], b"second", b"third"];
    let leaves: Vec<[u8; 32]> = raw.iter().map(|data| leaf_hash_bytes(data)).collect();
    let root = merkle_root(&leaves);

    // Adding a signature slot never changes what a slot signs: an existing
    // signature stays valid through a rotation.
    let one = CheckpointV2 {
        tree_size: 3,
        root,
        signatures: vec![slot(AlgorithmId::Ed25519)],
    };
    let two = CheckpointV2 {
        tree_size: 3,
        root,
        signatures: vec![slot(AlgorithmId::Ed25519), slot(AlgorithmId::MlDsa65)],
    };
    assert_eq!(one.signing_message(), two.signing_message());

    // An inclusion proof verifies against that root regardless of the slots,
    // and a checkpoint whose root is not the tree's is caught by the proof.
    let proof = inclusion_proof(&leaves, 1).expect("proof");
    assert!(verify_inclusion(&leaves[1], 1, 3, &proof, &one.root));
    assert!(verify_inclusion(&leaves[1], 1, 3, &proof, &two.root));
    let wrong = CheckpointV2 {
        root: [0xff; 32],
        ..one
    };
    assert!(!verify_inclusion(&leaves[1], 1, 3, &proof, &wrong.root));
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
    // The signature binds the checkpoint; the policy only decides. A policy
    // verdict alone therefore never proves a checkpoint - the signature check
    // is what catches a rewrite, and the policy is what a canary compares.
    let signing = ed25519_dalek::SigningKey::from_bytes(&[9u8; 32]);
    let verifying = signing.verifying_key();
    let mut key_id = [0u8; 32];
    key_id.copy_from_slice(&Sha256::digest(verifying.to_bytes()));

    let unsigned = CheckpointV2 {
        tree_size: 7,
        root: [0x42; 32],
        signatures: Vec::new(),
    };
    let message = unsigned.signing_message();
    let signature = signing.sign(&message);
    let signed = CheckpointV2 {
        signatures: vec![SignatureSlot {
            alg: AlgorithmId::Ed25519.code(),
            key_id,
            signed_at: 1_767_225_600,
            bytes: signature.to_bytes().to_vec(),
        }],
        ..unsigned
    };
    verifying
        .verify(&message, &signature)
        .expect("the real Ed25519 signature verifies");

    let policy = VerifyPolicy {
        version: 1,
        trusted_algs: vec![AlgorithmId::Ed25519],
        min_signatures: 1,
    };
    assert_eq!(
        verify_with_mode(&signed, &policy, VerifyMode::Enforce).decision,
        VerifyDecision::Accept
    );

    // Rewriting the root keeps the policy verdict (it does no cryptography)
    // and only the signature check catches it.
    let rewritten = CheckpointV2 {
        root: [0xff; 32],
        ..signed
    };
    assert_eq!(
        verify_with_mode(&rewritten, &policy, VerifyMode::Enforce).decision,
        VerifyDecision::Accept
    );
    assert!(verifying
        .verify(&rewritten.signing_message(), &signature)
        .is_err());
}
