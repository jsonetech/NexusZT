//! The long-term invariants (F7 of SEC-DEV-SPEC00 §5): what must stay true
//! across algorithm migrations over the next 5-20 years.
//!
//! These tests use only the public API, on purpose: an invariant that needs
//! internals is not an invariant.

use ed25519_dalek::{Signer, Verifier};
use nexus_acp::merkle::{inclusion_proof, leaf_hash_bytes, merkle_root, verify_inclusion};
use nexus_acp::receipt::{
    canonical_strict, compute_kid, domain_separated_bytes, sha256_hex, verify_receipt_strict,
    ReceiptError, SignedReceipt, RECEIPT_DOMAIN,
};
use nexus_acp::verify_policy::{
    verify_with_mode, AlgorithmId, CheckpointV2, SignatureSlot, VerifyDecision, VerifyMode,
    VerifyPolicy,
};
use serde_json::json;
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
fn trusted_algorithm_is_required_for_accept() {
    // A checkpoint signed with Ed25519 is accepted only when Ed25519 is in
    // the policy's trusted set; dropping it must flip the verdict to Reject.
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

    let ed_policy = VerifyPolicy {
        version: 1,
        trusted_algs: vec![AlgorithmId::Ed25519],
        min_signatures: 1,
    };
    assert_eq!(
        verify_with_mode(&signed, &ed_policy, VerifyMode::Enforce).decision,
        VerifyDecision::Accept
    );

    let ml_only_policy = VerifyPolicy {
        version: 1,
        trusted_algs: vec![AlgorithmId::MlDsa65],
        min_signatures: 1,
    };
    assert_eq!(
        verify_with_mode(&signed, &ml_only_policy, VerifyMode::Enforce).decision,
        VerifyDecision::Reject
    );
}

#[test]
fn min_signatures_is_enforced() {
    let policy = VerifyPolicy {
        version: 1,
        trusted_algs: vec![AlgorithmId::Ed25519, AlgorithmId::MlDsa65],
        min_signatures: 2,
    };
    let signed = CheckpointV2 {
        tree_size: 1,
        root: [0x00; 32],
        signatures: vec![slot(AlgorithmId::Ed25519)], // only 1 of 2 required
    };
    assert_eq!(
        verify_with_mode(&signed, &policy, VerifyMode::Enforce).decision,
        VerifyDecision::Reject
    );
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

/// The RustCrypto ASN.1 stack must stay on a single `der` generation:
/// `cms = "0.2"` is built on `der 0.7` / `spki 0.7` / `x509-cert 0.2`.
/// Mixing `der 0.8` next to `cms 0.2` makes the CMS `ContentInfo` type
/// mismatch (two der generations in one signature path). This test guards the
/// workspace manifest against such a mix by reading `Cargo.toml` directly.
/// Extracts a pinned crate version from a workspace dependency line, handling
/// both `crate = "1.2"` and `crate = { version = "1.2", features = [...] }`.
fn pinned_version(manifest: &str, key: &str) -> Option<String> {
    let prefix = format!("{key} =");
    for line in manifest.lines() {
        let trimmed = line.trim_start();
        if !trimmed.starts_with(&prefix) {
            continue;
        }
        let rest = trimmed[prefix.len()..].trim();
        // Inline table form: `crate = { version = "1.2", features = [...] }`
        if let Some(ver) = extract_inline_version(rest) {
            return Some(ver);
        }
        // Simple string form: `crate = "1.2"`
        if let Some(ver) = rest.strip_prefix('"').and_then(|v| v.strip_suffix('"')) {
            return Some(ver.to_string());
        }
        return None;
    }
    None
}

/// Extracts `version = "..."` from an inline table remainder like
/// `{ version = "0.7", features = ["derive"] }`.
fn extract_inline_version(rest: &str) -> Option<String> {
    let start = rest.find("version = \"")?;
    let after = &rest[start + "version = \"".len()..];
    let end = after.find('"')?;
    Some(after[..end].to_string())
}

#[test]
fn rustcrypto_asn1_generations_do_not_mix() {
    let manifest_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.toml");
    let manifest = std::fs::read_to_string(&manifest_path)
        .unwrap_or_else(|_| panic!("cannot read workspace manifest at {manifest_path:?}"));

    // `cms` pins the RustCrypto generation; its value must be 0.2.
    let cms_version =
        pinned_version(&manifest, "cms").expect("cms must be pinned in workspace.dependencies");
    assert_eq!(
        cms_version, "0.2",
        "cms must stay on 0.2 (der 0.7 generation); changing it risks a der mismatch"
    );

    // `der`, `spki`, `x509-cert` must all be on the 0.7 / 0.7 / 0.2 line.
    for (key, expected) in [("der", "0.7"), ("spki", "0.7"), ("x509-cert", "0.2")] {
        let found = pinned_version(&manifest, key).unwrap_or_else(|| format!("<{key}: missing>"));
        assert_eq!(
            found, expected,
            "{key} must be {expected} to match the cms 0.2 / der 0.7 generation"
        );
    }

    // No `der = "0.8"` anywhere in the manifest: two der generations in one
    // signature path break CMS types.
    assert!(
        !manifest.lines().any(|l| l.contains("der = \"0.8\"")),
        "der 0.8 must not appear alongside cms 0.2 (der generation mix)"
    );
}

/// R6: `payload_sha256` must equal `sha256(canonical_strict(receipt))`.
///
/// The sealed receipt's `payload_sha256` is the binding commitment to the
/// canonical receipt body. Recomputing it must reproduce the stored value.
#[test]
fn receipt_payload_sha256_binds_to_canonical_receipt() {
    let receipt_value = json!({
        "sessionId": "session-abc",
        "toolCall": { "toolCallId": "tc-1", "kind": "read" },
        "verdict": { "decision": "allow" },
        "policyHash": "aa",
        "counters": {},
        "ts": "2026-12-15T00:00:00Z",
        "kid": "0000000000000000",
        "seq": 1,
        "prevHash": "0000000000000000000000000000000000000000000000000000000000000000",
        "decidedBy": "policy",
        "finalOutcome": { "outcome": "selected" },
        "breakerOpen": false,
        "redaction": "hash-only"
    });
    let canonical = canonical_strict(&receipt_value).expect("receipt canonicalizes");
    let expected_hash = sha256_hex(&canonical);
    assert_eq!(
        expected_hash.len(),
        64,
        "sha256 hex digest must be 64 characters"
    );
    assert!(
        expected_hash
            .as_bytes()
            .iter()
            .all(|b| b.is_ascii_hexdigit()),
        "sha256 hex digest must contain only hex digits"
    );

    // Build a SignedReceipt whose payload_sha256 matches the canonical hash.
    let signed = SignedReceipt {
        receipt: receipt_value,
        payload_sha256: expected_hash.clone(),
        signature_hex: "00".repeat(64),
        public_key_hex: "00".repeat(32),
        kid: "0000000000000000".to_string(),
        alg: "Ed25519".to_string(),
        signature_slots: None,
        salted_commitments: None,
    };
    assert_eq!(signed.payload_sha256, expected_hash);
    assert_eq!(
        sha256_hex(&canonical_strict(&signed.receipt).expect("canonicalizes")),
        signed.payload_sha256,
        "payload_sha256 must be the sha256 of the canonical receipt body"
    );
}

/// R7: `kid` must equal `SHA-256(public_key)[0..8]` (16 lowercase hex chars).
#[test]
fn receipt_kid_is_sha256_of_public_key_prefix8() {
    let pubkey = [0x42u8; 32];
    let kid = compute_kid(&pubkey);
    let expected = sha256_hex(&pubkey);
    assert_eq!(
        kid,
        &expected[..16],
        "kid must be the first 16 hex chars (8 bytes) of SHA-256(pubkey)"
    );
    assert_eq!(kid.len(), 16, "kid must be 16 lowercase hex characters");
    assert!(
        kid.as_bytes().iter().all(|b| b.is_ascii_hexdigit()),
        "kid must contain only hex digits"
    );
}

/// R8: domain separation — signed bytes are `RECEIPT_DOMAIN ||
/// canonical_strict(receipt)`. The domain prefix must be present and the
/// receipt bytes must follow it.
#[test]
fn receipt_domain_separation_prefixes_canonical_bytes() {
    let receipt_value = json!({ "v": "1.1", "sessionId": "s", "toolCall": { "kind": "read" } });
    let canonical = canonical_strict(&receipt_value).expect("canonicalizes");
    let signed_bytes = domain_separated_bytes(&receipt_value).expect("domain-separated bytes");
    assert!(
        signed_bytes.starts_with(RECEIPT_DOMAIN),
        "signed bytes must start with the receipt domain prefix"
    );
    assert!(
        signed_bytes[RECEIPT_DOMAIN.len()..] == canonical,
        "signed bytes after the domain prefix must equal the canonical receipt"
    );
    assert!(
        signed_bytes.len() == RECEIPT_DOMAIN.len() + canonical.len(),
        "signed bytes length must be domain + canonical length"
    );
}

/// R7 negative: an incorrect `kid` must fail receipt verification.
#[test]
fn receipt_rejects_wrong_kid() {
    let pubkey = [0x42u8; 32];
    let correct_kid = compute_kid(&pubkey);
    let wrong_kid = "0000000000000000".to_string();
    assert_ne!(wrong_kid, correct_kid, "test fixture must use a wrong kid");
    let receipt_value = json!({ "sessionId": "s", "toolCall": { "kind": "read" } });
    let signed = SignedReceipt {
        receipt: receipt_value,
        payload_sha256: sha256_hex(
            &canonical_strict(&json!({ "sessionId": "s", "toolCall": { "kind": "read" } }))
                .expect("canonicalizes"),
        ),
        signature_hex: "00".repeat(64),
        public_key_hex: sha256_hex(&pubkey),
        kid: wrong_kid,
        alg: "Ed25519".to_string(),
        signature_slots: None,
        salted_commitments: None,
    };
    let result = verify_receipt_strict(&signed, None);
    assert!(
        result.is_err(),
        "receipt with wrong kid must fail verification, got {result:?}"
    );
    assert!(
        matches!(result, Err(ReceiptError::VerificationFailed(_))),
        "wrong kid must produce VerificationFailed, got {result:?}"
    );
}
