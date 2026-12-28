//! Evidence-Plane receipt verification (kind codes `8..=13`).
//!
//! [`nexus_acp::receipt::verify_receipt_strict`] only accepts the v1.2 kinds
//! frozen before the Evidence Plane (codes `1..=7`). Receipts sealed by the
//! Evidence Plane (`InventoryEntry`, `ProtocolEvent`, `HumanOversight`,
//! `TestReport`, `ChangeEnvelope`, `RetentionSeal`) are additive kinds whose
//! canonical bytes follow the same rules, so this module verifies them with
//! the same strict checks — zero-float canonicalization, `payload_sha256`,
//! `kid` match, and the Ed25519 signature over the domain-separated bytes —
//! extended to the `8..=13` kind set. Codes `1..=7` are delegated to
//! [`nexus_acp::receipt::verify_receipt_strict`] unchanged.
//!
//! Additive: it never alters the verification of existing receipts.

use nexus_acp::receipt::{
    canonical_strict, compute_kid, decode_hex, sha256_hex, verify_ed25519_signature,
    verify_receipt_strict, SignedReceipt, RECEIPT_DOMAIN_V1_2, RECEIPT_VERSION_V1_2,
};

/// Maps a v1.2 `kind` string to its stable wire code.
///
/// The code table is never renumbered; an unknown string is `None`, never a
/// guess.
#[must_use]
pub fn kind_code_from_name(kind: &str) -> Option<u32> {
    match kind {
        "decision" => Some(1),
        "observation" => Some(2),
        "audit_gap" => Some(3),
        "posture" => Some(4),
        "session_end" => Some(5),
        "verified_cook" => Some(6),
        "domain_attestation" => Some(7),
        "inventory_entry" => Some(8),
        "protocol_event" => Some(9),
        "human_oversight" => Some(10),
        "test_report" => Some(11),
        "change_envelope" => Some(12),
        "retention_seal" => Some(13),
        _ => None,
    }
}

/// `true` when `code` is an Evidence-Plane kind (`8..=13`).
#[must_use]
pub const fn is_evidence_plane_kind(code: u32) -> bool {
    code >= 8 && code <= 13
}

/// Resolves the kind code of a signed receipt envelope.
///
/// Prefers `finalOutcome.kindCode` (what the seal path records) and cross-checks
/// it against the `kind` string; a disagreement is `None` (malformed envelope),
/// never a silent pick.
#[must_use]
pub fn receipt_kind_code(signed: &SignedReceipt) -> Option<u32> {
    let from_outcome = signed.receipt["finalOutcome"]["kindCode"].as_u64();
    let from_name = signed.receipt["kind"]
        .as_str()
        .and_then(kind_code_from_name)
        .map(u64::from);
    match (from_outcome, from_name) {
        (Some(code), Some(name)) if code == name => Some(code as u32),
        (Some(code), None) => Some(code as u32),
        (None, Some(name)) => Some(name as u32),
        _ => None,
    }
}

/// Verifies a sealed receipt envelope strictly, Evidence-Plane kinds included.
///
/// Kind codes `1..=7` are delegated to [`verify_receipt_strict`]. Codes
/// `8..=13` receive the same strict treatment: v1.2 version, pinned `Ed25519`
/// algorithm, zero-float canonical `payload_sha256`, `kid` match between the
/// envelope and the receipt, and the Ed25519 signature over
/// `RECEIPT_DOMAIN_V1_2 ‖ canonical(receipt)`.
///
/// # Errors
///
/// Returns `Err(detail)` when the envelope is malformed, the kind is unknown,
/// or any strict check fails. The message never contains the payload.
pub fn verify_evidence_receipt(signed: &SignedReceipt) -> Result<u32, String> {
    let code = receipt_kind_code(signed)
        .ok_or_else(|| "the receipt carries no recognizable kind code".to_owned())?;
    if !is_evidence_plane_kind(code) {
        // Kinds 1..=7 keep the frozen strict verification, including its own
        // kind whitelist and per-kind coherence rules.
        verify_receipt_strict(signed, None).map_err(|err| err.to_string())?;
        return Ok(code);
    }

    if signed.receipt["v"].as_str() != Some(RECEIPT_VERSION_V1_2) {
        return Err("evidence receipt must be schema v1.2".to_owned());
    }
    if signed.alg != "Ed25519" || signed.receipt["alg"].as_str() != Some("Ed25519") {
        return Err("invalid receipt algorithm (expected Ed25519)".to_owned());
    }

    let canon = canonical_strict(&signed.receipt)
        .map_err(|err| format!("canonicalization failed: {err}"))?;
    if sha256_hex(&canon) != signed.payload_sha256 {
        return Err("payload SHA-256 mismatch".to_owned());
    }

    let pk_bytes = decode_hex(&signed.public_key_hex).map_err(|err| err.to_string())?;
    let pk: [u8; 32] = pk_bytes
        .try_into()
        .map_err(|v: Vec<u8>| format!("public key must be 32 bytes, got {}", v.len()))?;
    let expected_kid = compute_kid(&pk);
    if signed.kid != expected_kid || signed.receipt["kid"].as_str() != Some(expected_kid.as_str()) {
        return Err("kid mismatch".to_owned());
    }

    let sig_bytes = decode_hex(&signed.signature_hex).map_err(|err| err.to_string())?;
    let sig: [u8; 64] = sig_bytes
        .try_into()
        .map_err(|v: Vec<u8>| format!("signature must be 64 bytes, got {}", v.len()))?;

    let mut domain_bytes = Vec::with_capacity(RECEIPT_DOMAIN_V1_2.len() + canon.len());
    domain_bytes.extend_from_slice(RECEIPT_DOMAIN_V1_2);
    domain_bytes.extend_from_slice(&canon);
    verify_ed25519_signature(&pk, &domain_bytes, &sig)
        .map_err(|err| format!("Ed25519 signature invalid: {err}"))?;

    Ok(code)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_acp::policy::Verdict;
    use nexus_acp::receipt::{
        build_v1_2, sign_with_spi, DecidedBy, ReceiptBuildInput, ReceiptKind, ReceiptV12BuildInput,
        GENESIS_PREV_HASH,
    };
    use nexus_acp::spi::{ReceiptSigner, SignError, TurnCounters};
    use serde_json::json;

    struct TestSigner(ed25519_dalek::SigningKey);

    impl TestSigner {
        fn new(seed: u8) -> Self {
            Self(ed25519_dalek::SigningKey::from_bytes(&[seed; 32]))
        }
    }

    impl ReceiptSigner for TestSigner {
        fn kid(&self) -> String {
            compute_kid(&self.0.verifying_key().to_bytes())
        }
        fn public_key_bytes(&self) -> [u8; 32] {
            self.0.verifying_key().to_bytes()
        }
        fn sign(&self, payload: &[u8]) -> Result<Vec<u8>, SignError> {
            use ed25519_dalek::Signer as _;
            Ok(self.0.sign(payload).to_bytes().to_vec())
        }
    }

    fn seal_evidence_receipt(
        signer: &TestSigner,
        kind: ReceiptKind,
        kind_code: u32,
    ) -> SignedReceipt {
        let receipt = build_v1_2(&ReceiptV12BuildInput {
            base: ReceiptBuildInput {
                params: &json!({
                    "sessionId": "agent-session",
                    "toolCall": { "toolCallId": "call-1", "kind": "tool" },
                }),
                verdict: &Verdict {
                    decision: nexus_acp::Decision::Allow,
                    option_id: None,
                    rule_id: "V0.agent_tool_call",
                },
                policy_hash: &"a".repeat(64),
                counters: &TurnCounters::default(),
                ts: "2026-12-28T00:00:00Z",
                kid: &signer.kid(),
                seq: 0,
                prev_hash: GENESIS_PREV_HASH,
                decided_by: DecidedBy::Agent,
                final_outcome: json!({
                    "attestationCommitment": "b".repeat(64),
                    "commitmentAlg": "HMAC-SHA-256",
                    "kindCode": kind_code,
                }),
                breaker_open: false,
                redaction: "hash-only",
            },
            kind,
            decision_ref: None,
            posture_ref: None,
            gap: None,
        });
        sign_with_spi(signer, receipt).expect("sign")
    }

    #[test]
    fn verifies_every_evidence_plane_kind() {
        let signer = TestSigner::new(7);
        let kinds = [
            (ReceiptKind::InventoryEntry, 8u32),
            (ReceiptKind::ProtocolEvent, 9),
            (ReceiptKind::HumanOversight, 10),
            (ReceiptKind::TestReport, 11),
            (ReceiptKind::ChangeEnvelope, 12),
            (ReceiptKind::RetentionSeal, 13),
        ];
        for (kind, code) in kinds {
            let signed = seal_evidence_receipt(&signer, kind, code);
            let verified = verify_evidence_receipt(&signed).expect("evidence kind verifies");
            assert_eq!(verified, code);
        }
    }

    #[test]
    fn a_tampered_evidence_receipt_fails_signature() {
        let signer = TestSigner::new(9);
        let mut signed = seal_evidence_receipt(&signer, ReceiptKind::ProtocolEvent, 9);
        // Flip one hex nibble of the signature.
        let mut bytes = signed.signature_hex.into_bytes();
        let last = bytes.len() - 1;
        bytes[last] = if bytes[last] == b'0' { b'1' } else { b'0' };
        signed.signature_hex = String::from_utf8(bytes).expect("ascii");
        let err = verify_evidence_receipt(&signed).expect_err("tampered signature");
        assert!(err.contains("Ed25519"), "unexpected error: {err}");
    }

    #[test]
    fn a_kind_mismatch_between_outcome_and_name_is_rejected() {
        let signer = TestSigner::new(11);
        let mut signed = seal_evidence_receipt(&signer, ReceiptKind::ProtocolEvent, 9);
        // Lie about the kind string while keeping kindCode 9.
        signed.receipt["kind"] = json!("retention_seal");
        // Re-sign is not attempted: the mismatch alone must fail closed.
        assert!(receipt_kind_code(&signed).is_none());
        assert!(verify_evidence_receipt(&signed).is_err());
    }

    #[test]
    fn unknown_kind_codes_are_rejected() {
        let signer = TestSigner::new(13);
        let mut signed = seal_evidence_receipt(&signer, ReceiptKind::ProtocolEvent, 9);
        signed.receipt["finalOutcome"]["kindCode"] = json!(99);
        signed.receipt["kind"] = json!("not_a_kind");
        assert!(verify_evidence_receipt(&signed).is_err());
    }

    #[test]
    fn legacy_kinds_delegate_to_strict_verification() {
        let signer = TestSigner::new(17);
        let receipt = build_v1_2(&ReceiptV12BuildInput {
            base: ReceiptBuildInput {
                params: &json!({
                    "sessionId": "s1",
                    "toolCall": { "toolCallId": "call-9", "kind": "fs/read" },
                }),
                verdict: &Verdict {
                    decision: nexus_acp::Decision::Allow,
                    option_id: None,
                    rule_id: "O2.observed",
                },
                policy_hash: &"c".repeat(64),
                counters: &TurnCounters::default(),
                ts: "2026-12-28T00:00:01Z",
                kid: &signer.kid(),
                seq: 1,
                prev_hash: GENESIS_PREV_HASH,
                decided_by: DecidedBy::Agent,
                final_outcome: json!({ "outcome": "observed" }),
                breaker_open: false,
                redaction: "hash-only",
            },
            kind: ReceiptKind::Observation,
            decision_ref: None,
            posture_ref: None,
            gap: None,
        });
        let signed = sign_with_spi(&signer, receipt).expect("sign");
        assert_eq!(
            verify_evidence_receipt(&signed).expect("observation verifies"),
            2
        );
    }
}
