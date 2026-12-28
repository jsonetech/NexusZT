//! Pure verification logic behind the MCP tools.
//!
//! Every function here delegates to the public `nexus-acp` / `nexus-verify`
//! APIs and only shapes its result for JSON; the MCP layer adds input
//! decoding, never a second verification rule set. That is what keeps the tool
//! verdicts identical to the CLI's. Evidence-Plane receipts (codes `8..=13`)
//! are additive v1.2 kinds the frozen `verify_receipt_strict` whitelist
//! predates; they are audited with [`nexus_verify::audit_agent_receipt_envelope`],
//! the same strict checks applied to the Evidence-Plane kind set.

use nexus_acp::merkle::{verify_consistency, verify_inclusion};
use nexus_acp::receipt::{
    is_signed_by, verify_receipt_strict, verify_receipt_trusted, ReceiptError, SignedReceipt,
};
use nexus_acp::verify_policy::{
    verify_with_mode, CheckpointV2, VerifyDecision, VerifyMode, VerifyPolicy, VerifyVerdict,
};
use nexus_verify::{agent_evidence_kind_code, audit_agent_receipt_envelope};
use rmcp::schemars;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Stable code reported when a verification accepted its input.
pub const CODE_OK: &str = "ok";
/// Stable code reported when the attestation is not a signed receipt at all.
pub const CODE_MALFORMED_ATTESTATION: &str = "malformed_attestation";

/// Verdict for one signed attestation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AttestationVerdict {
    /// Whether `nexus-acp` accepted the receipt.
    pub valid: bool,
    /// `ok`, `malformed_attestation`, or the receipt error variant.
    pub code: String,
    /// Receipt error text, absent when valid.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// `kid` carried by the attestation, when it could be parsed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kid: Option<String>,
    /// Payload SHA-256 carried by the attestation, when it could be parsed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload_sha256: Option<String>,
    /// Signature structurally valid against the embedded public key.
    pub integrity_ok: bool,
    /// `"verified"` when the embedded key matches a server-trusted anchor,
    /// otherwise `"unverified"`.
    pub authenticity: String,
}

impl AttestationVerdict {
    fn malformed(error: String) -> Self {
        Self {
            valid: false,
            code: CODE_MALFORMED_ATTESTATION.to_owned(),
            error: Some(error),
            kid: None,
            payload_sha256: None,
            integrity_ok: false,
            authenticity: "unverified".to_owned(),
        }
    }
}

/// Maps a receipt error to a stable machine code.
#[must_use]
pub fn receipt_error_code(error: &ReceiptError) -> &'static str {
    match error {
        ReceiptError::FloatForbidden => "float_forbidden",
        ReceiptError::DuplicateKey(_) => "duplicate_key",
        ReceiptError::InvalidHex(_) => "invalid_hex",
        ReceiptError::InvalidLength { .. } => "invalid_length",
        ReceiptError::VerificationFailed(_) => "verification_failed",
        ReceiptError::ChainFork(_) => "chain_fork",
        ReceiptError::NestingTooDeep { .. } => "nesting_too_deep",
        ReceiptError::Io(_) => "io",
        ReceiptError::Json(_) => "json",
    }
}

/// Resolves the Evidence-Plane kind code (`8..=13`) of a signed receipt, or
/// `None` when the receipt is not an Evidence-Plane kind.
///
/// Prefers `finalOutcome.kindCode` (what the seal path records) and
/// cross-checks it against the `kind` string; a disagreement resolves to
/// `None`, sending the receipt down the frozen strict path (which rejects it).
fn evidence_plane_kind_code(signed: &SignedReceipt) -> Option<u32> {
    let from_outcome = signed.receipt["finalOutcome"]["kindCode"].as_u64();
    let from_name = signed.receipt["kind"]
        .as_str()
        .and_then(agent_evidence_kind_code)
        .map(u64::from);
    match (from_outcome, from_name) {
        (Some(outcome), Some(name)) if outcome == name => Some(outcome as u32),
        (Some(outcome), None) if (8..=13).contains(&outcome) => Some(outcome as u32),
        (None, Some(name)) => Some(name as u32),
        _ => None,
    }
}

/// Verifies a signed receipt exactly like [`nexus_acp::verify_receipt_strict`].
///
/// Evidence-Plane receipts (codes `8..=13`) are additive v1.2 kinds the
/// frozen whitelist predates; they receive the same strict treatment through
/// [`nexus_verify::audit_agent_receipt_envelope`] (canonicalization,
/// `payload_sha256`, `kid`, Ed25519 over the domain-separated bytes).
///
/// `attestation` is the `SignedReceipt` envelope as a JSON value, or a string
/// containing its JSON text. A value that is not a signed receipt is reported
/// as an invalid verdict (`malformed_attestation`), never as a protocol error.
///
/// `trusted_keys`, when non-empty, is the server's set of trusted Ed25519
/// public keys. When set, a receipt whose embedded key matches one of them is
/// reported with `authenticity: "verified"` and is additionally checked with
/// [`verify_receipt_trusted`]; when unset or empty, `authenticity` is always
/// `"unverified"` regardless of structural validity. `valid` always reflects
/// structural integrity only, never trust.
#[must_use]
pub fn verify_attestation(
    attestation: &Value,
    expected_prev_hash: Option<&str>,
    trusted_keys: Option<&[[u8; 32]]>,
) -> AttestationVerdict {
    let parsed = match attestation {
        Value::String(raw) => serde_json::from_str::<Value>(raw),
        value => Ok(value.clone()),
    };
    let parsed = match parsed {
        Ok(value) => value,
        Err(error) => {
            return AttestationVerdict::malformed(format!("attestation is not valid JSON: {error}"))
        }
    };
    let signed = match serde_json::from_value::<SignedReceipt>(parsed.clone()) {
        Ok(signed) => signed,
        Err(error) => {
            return AttestationVerdict::malformed(format!(
                "attestation is not a signed receipt: {error}"
            ))
        }
    };

    let kid = Some(signed.kid.clone());
    let payload_sha256 = Some(signed.payload_sha256.clone());

    // Authenticity: does the embedded key match a server-trusted anchor?
    let trusted_keys = trusted_keys.unwrap_or(&[]);
    let key_trusted = trusted_keys.iter().any(|key| is_signed_by(&signed, key));
    let authenticity = if trusted_keys.is_empty() || !key_trusted {
        "unverified".to_owned()
    } else {
        "verified".to_owned()
    };

    if let Some(code) = evidence_plane_kind_code(&signed) {
        let (valid, code, error) = match audit_agent_receipt_envelope(&parsed) {
            Ok(verified) if verified == code => (true, None, None),
            Ok(verified) => (
                false,
                Some("verification_failed".to_owned()),
                Some(format!(
                    "kind code disagreement: header {code}, audited {verified}"
                )),
            ),
            Err(failure) => (
                false,
                Some(failure.as_str().to_owned()),
                Some(format!("evidence receipt rejected: {}", failure.as_str())),
            ),
        };
        // The optional chain check applies to Evidence-Plane receipts too.
        let chain_broken = valid
            && expected_prev_hash
                .is_some_and(|expected| signed.receipt["prevHash"].as_str() != Some(expected));
        if chain_broken {
            return AttestationVerdict {
                valid: false,
                code: "verification_failed".to_owned(),
                error: Some("prevHash chain mismatch".to_owned()),
                kid,
                payload_sha256,
                integrity_ok: false,
                authenticity,
            };
        }
        return AttestationVerdict {
            valid,
            code: code.unwrap_or_else(|| CODE_OK.to_owned()),
            error,
            kid,
            payload_sha256,
            integrity_ok: valid,
            authenticity,
        };
    }

    let (integrity_ok, code, error) = if key_trusted {
        let trusted_key = trusted_keys
            .iter()
            .find(|key| is_signed_by(&signed, key))
            .copied()
            .expect("a matching trusted key was found");
        match verify_receipt_trusted(&signed, expected_prev_hash, &trusted_key) {
            Ok(()) => (true, CODE_OK.to_owned(), None),
            Err(error) => (
                false,
                receipt_error_code(&error).to_owned(),
                Some(error.to_string()),
            ),
        }
    } else {
        match verify_receipt_strict(&signed, expected_prev_hash) {
            Ok(()) => (true, CODE_OK.to_owned(), None),
            Err(error) => (
                false,
                receipt_error_code(&error).to_owned(),
                Some(error.to_string()),
            ),
        }
    };

    AttestationVerdict {
        valid: integrity_ok,
        code,
        error,
        kid,
        payload_sha256,
        integrity_ok,
        authenticity,
    }
}

/// Decodes one hex-encoded SHA-256 field.
///
/// # Errors
///
/// Returns a message naming the field when it is not hex or not 32 bytes.
pub fn decode_hash32(field: &str, hex: &str) -> Result<[u8; 32], String> {
    let bytes = nexus_acp::decode_hex(hex).map_err(|error| format!("{field}: {error}"))?;
    bytes
        .try_into()
        .map_err(|error: Vec<u8>| format!("{field}: expected 32 bytes, got {}", error.len()))
}

/// Verdict for one Merkle proof.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ProofVerdict {
    /// Whether the proof connects the leaf (old root) to the root (new root).
    pub valid: bool,
}

/// Checks an RFC 9162 inclusion proof with [`nexus_acp::merkle::verify_inclusion`].
#[must_use]
pub fn verify_inclusion_proof(
    leaf: &[u8; 32],
    sequence: u64,
    tree_size: u64,
    proof: &[[u8; 32]],
    root: &[u8; 32],
) -> ProofVerdict {
    ProofVerdict {
        valid: verify_inclusion(leaf, sequence, tree_size, proof, root),
    }
}

/// Checks an RFC 9162 consistency proof with [`nexus_acp::merkle::verify_consistency`].
#[must_use]
pub fn verify_consistency_proof(
    old_size: u64,
    old_root: &[u8; 32],
    new_size: u64,
    new_root: &[u8; 32],
    proof: &[[u8; 32]],
) -> ProofVerdict {
    ProofVerdict {
        valid: verify_consistency(old_size, old_root, new_size, new_root, proof),
    }
}

/// Applied decision reported by a checkpoint verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    /// The checkpoint satisfies the policy.
    Accept,
    /// The checkpoint does not satisfy the policy.
    Reject,
}

impl From<VerifyDecision> for Decision {
    fn from(decision: VerifyDecision) -> Self {
        match decision {
            VerifyDecision::Accept => Self::Accept,
            VerifyDecision::Reject => Self::Reject,
        }
    }
}

/// What enforce mode would have decided, carried by an observe verdict.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ShadowVerdict {
    /// The decision enforce mode would have made.
    pub decision: Decision,
    /// The rule that produced it.
    pub rule_id: String,
}

/// Verdict for one checkpoint, mirroring [`nexus_acp::verify_policy::VerifyVerdict`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct CheckpointVerdict {
    /// Decision the host applies.
    pub decision: Decision,
    /// Rule that produced the applied decision.
    pub rule_id: String,
    /// In observe mode: what enforce mode would have decided.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shadow: Option<ShadowVerdict>,
}

impl From<VerifyVerdict> for CheckpointVerdict {
    fn from(verdict: VerifyVerdict) -> Self {
        Self {
            decision: verdict.decision.into(),
            rule_id: verdict.rule_id.to_owned(),
            shadow: verdict.shadow.map(|shadow| ShadowVerdict {
                decision: shadow.decision.into(),
                rule_id: shadow.rule_id.to_owned(),
            }),
        }
    }
}

/// Verifies a `CheckpointV2` under a `VerifyPolicy`, exactly like [`verify_with_mode`].
///
/// # Errors
///
/// Returns a message when `checkpoint` is not the expected JSON shape.
pub fn verify_checkpoint(
    checkpoint: &Value,
    policy: &VerifyPolicy,
    mode: VerifyMode,
) -> Result<CheckpointVerdict, String> {
    let checkpoint: CheckpointV2 = serde_json::from_value(checkpoint.clone())
        .map_err(|error| format!("checkpoint is not a CheckpointV2: {error}"))?;
    Ok(verify_with_mode(&checkpoint, policy, mode).into())
}

/// One correlated protocol event supplied to `get_evidence_correlation_check`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CorrelationEventNode {
    /// Receipt identifier of the event node.
    pub receipt_id: String,
    /// Shared correlation identifier across MCP / A2A / AG-UI.
    pub correlation_id: String,
    /// Optional causal parent `receipt_id` inside the same correlation chain.
    #[serde(default)]
    pub parent_event_id: Option<String>,
}

/// Verdict returned by `get_evidence_correlation_check`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct CorrelationCheckVerdict {
    /// `true` when the correlation chain has unique ids, a single correlation id,
    /// no dangling parent links, and no causal cycles.
    pub valid: bool,
    /// Number of nodes checked.
    pub node_count: usize,
    /// Number of root nodes (`parentEventId == None`).
    pub root_count: usize,
    /// Machine-readable issue codes (empty when valid).
    pub issues: Vec<String>,
}

/// Checks causal DAG integrity across a slice of correlated protocol events.
#[must_use]
pub fn check_evidence_correlation(events: &[CorrelationEventNode]) -> CorrelationCheckVerdict {
    use std::collections::{HashMap, HashSet};

    let mut issues = Vec::new();
    let mut ids: HashMap<&str, Option<&str>> = HashMap::new();
    let mut correlation: Option<&str> = None;
    let mut root_count = 0usize;

    for ev in events {
        if ev.receipt_id.trim().is_empty() {
            issues.push("empty_receipt_id".to_owned());
            continue;
        }
        if ev.correlation_id.trim().is_empty() {
            issues.push(format!("empty_correlation_id:{}", ev.receipt_id));
        } else if let Some(expected) = correlation {
            if ev.correlation_id != expected {
                issues.push(format!("mismatched_correlation_id:{}", ev.receipt_id));
            }
        } else {
            correlation = Some(ev.correlation_id.as_str());
        }

        if ids
            .insert(ev.receipt_id.as_str(), ev.parent_event_id.as_deref())
            .is_some()
        {
            issues.push(format!("duplicate_receipt_id:{}", ev.receipt_id));
        }
        if ev.parent_event_id.is_none() {
            root_count += 1;
        }
    }

    for (&id, &parent) in &ids {
        if let Some(pid) = parent {
            if pid == id {
                issues.push(format!("self_cycle:{id}"));
            } else if !ids.contains_key(pid) {
                issues.push(format!("dangling_parent:{id}->{pid}"));
            }
        }
    }

    // Cycle detection by following parent pointers.
    for &start in ids.keys() {
        let mut seen = HashSet::new();
        let mut cursor = Some(start);
        while let Some(cur) = cursor {
            if !seen.insert(cur) {
                issues.push(format!("cycle_detected:{start}"));
                break;
            }
            cursor = ids
                .get(cur)
                .copied()
                .flatten()
                .filter(|p| ids.contains_key(*p));
        }
    }

    issues.sort();
    issues.dedup();
    CorrelationCheckVerdict {
        valid: issues.is_empty(),
        node_count: events.len(),
        root_count,
        issues,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer as _, SigningKey};
    use nexus_acp::receipt::{
        build_v1_2, compute_kid, sign_with_spi, DecidedBy, ReceiptBuildInput, ReceiptKind,
        ReceiptV12BuildInput, GENESIS_PREV_HASH,
    };
    use nexus_acp::spi::{ReceiptSigner, SignError, TurnCounters};
    use serde_json::json;

    struct TestSigner(SigningKey);

    impl ReceiptSigner for TestSigner {
        fn kid(&self) -> String {
            compute_kid(&self.0.verifying_key().to_bytes())
        }
        fn public_key_bytes(&self) -> [u8; 32] {
            self.0.verifying_key().to_bytes()
        }
        fn sign(&self, payload: &[u8]) -> Result<Vec<u8>, SignError> {
            Ok(self.0.sign(payload).to_bytes().to_vec())
        }
    }

    /// Builds a signed v1.2 receipt envelope shaped like the gateway seal path.
    fn signed_receipt(signer: &TestSigner, kind: ReceiptKind, seq: u64, prev_hash: &str) -> Value {
        let receipt = build_v1_2(&ReceiptV12BuildInput {
            base: ReceiptBuildInput {
                params: &json!({
                    "sessionId": "agent-session",
                    "toolCall": { "toolCallId": format!("call-{seq}"), "kind": "tool" },
                }),
                verdict: &nexus_acp::policy::Verdict {
                    decision: nexus_acp::policy::Decision::Allow,
                    option_id: None,
                    rule_id: "V0.agent_tool_call",
                },
                policy_hash: &"a".repeat(64),
                counters: &TurnCounters::default(),
                ts: "2026-12-28T00:00:00Z",
                kid: &signer.kid(),
                seq,
                prev_hash,
                decided_by: DecidedBy::Agent,
                final_outcome: json!({
                    "attestationCommitment": "b".repeat(64),
                    "commitmentAlg": "HMAC-SHA-256",
                    "kindCode": kind.code(),
                }),
                breaker_open: false,
                redaction: "hash-only",
            },
            kind,
            decision_ref: None,
            posture_ref: None,
            gap: None,
        });
        serde_json::to_value(sign_with_spi(signer, receipt).expect("sign")).expect("json")
    }

    #[test]
    fn an_evidence_plane_receipt_verifies_through_the_mcp_tool() {
        // The frozen `verify_receipt_strict` whitelist predates the Evidence
        // Plane; agent receipts (codes 8..=13) must still verify.
        let signer = TestSigner(SigningKey::from_bytes(&[0x42; 32]));
        for kind in [
            ReceiptKind::InventoryEntry,
            ReceiptKind::ProtocolEvent,
            ReceiptKind::HumanOversight,
            ReceiptKind::TestReport,
            ReceiptKind::ChangeEnvelope,
            ReceiptKind::RetentionSeal,
        ] {
            let receipt = signed_receipt(&signer, kind, 0, GENESIS_PREV_HASH);
            let verdict = verify_attestation(&receipt, None, None);
            assert!(
                verdict.valid,
                "kind {} rejected: {:?}",
                kind.code(),
                verdict.error
            );
            assert_eq!(verdict.code, CODE_OK);
        }
    }

    #[test]
    fn a_tampered_evidence_receipt_is_rejected() {
        let signer = TestSigner(SigningKey::from_bytes(&[0x43; 32]));
        let mut receipt = signed_receipt(&signer, ReceiptKind::ProtocolEvent, 0, GENESIS_PREV_HASH);
        let signature = receipt["signatureHex"].as_str().expect("sig").to_owned();
        let mut chars: Vec<char> = signature.chars().collect();
        let last = chars.len() - 1;
        chars[last] = if chars[last] == '0' { '1' } else { '0' };
        receipt["signatureHex"] = json!(chars.into_iter().collect::<String>());
        let verdict = verify_attestation(&receipt, None, None);
        assert!(!verdict.valid);
        assert_eq!(verdict.code, "invalid_signature");
    }

    #[test]
    fn a_legacy_kind_receipt_still_uses_the_frozen_strict_path() {
        let signer = TestSigner(SigningKey::from_bytes(&[0x44; 32]));
        // A `decision` receipt (code 1) is not an Evidence-Plane kind: the
        // frozen strict path decides, exactly as before this fix.
        let receipt = signed_receipt(&signer, ReceiptKind::Decision, 1, GENESIS_PREV_HASH);
        let verdict = verify_attestation(&receipt, None, None);
        assert!(verdict.valid, "{:?}", verdict.error);
        assert_eq!(verdict.code, CODE_OK);
    }

    #[test]
    fn the_expected_prev_hash_applies_to_evidence_receipts() {
        let signer = TestSigner(SigningKey::from_bytes(&[0x45; 32]));
        let first = signed_receipt(&signer, ReceiptKind::ProtocolEvent, 0, GENESIS_PREV_HASH);
        let second = signed_receipt(
            &signer,
            ReceiptKind::ProtocolEvent,
            1,
            first["payloadSha256"].as_str().expect("hash"),
        );
        let ok = verify_attestation(
            &second,
            Some(first["payloadSha256"].as_str().expect("hash")),
            None,
        );
        assert!(ok.valid, "{:?}", ok.error);
        let broken = verify_attestation(&second, Some(&"ff".repeat(32)), None);
        assert!(!broken.valid);
        assert_eq!(broken.error.as_deref(), Some("prevHash chain mismatch"));
    }

    #[test]
    fn decode_hash32_rejects_bad_hex_and_bad_length() {
        assert!(decode_hash32("root", &"ab".repeat(32)).is_ok());
        assert!(decode_hash32("root", "zz").is_err());
        assert!(decode_hash32("root", "ab").is_err());
    }

    #[test]
    fn malformed_attestation_is_an_invalid_verdict() {
        let verdict = verify_attestation(&serde_json::json!("{not json"), None, None);
        assert!(!verdict.valid);
        assert_eq!(verdict.code, CODE_MALFORMED_ATTESTATION);
        assert!(verdict.error.is_some());
        assert!(verdict.kid.is_none());
    }

    #[test]
    fn correlation_check_accepts_valid_dag_and_rejects_dangling_or_cycle() {
        let ok = check_evidence_correlation(&[
            CorrelationEventNode {
                receipt_id: "r1".into(),
                correlation_id: "c1".into(),
                parent_event_id: None,
            },
            CorrelationEventNode {
                receipt_id: "r2".into(),
                correlation_id: "c1".into(),
                parent_event_id: Some("r1".into()),
            },
        ]);
        assert!(ok.valid);
        assert_eq!(ok.root_count, 1);

        let dangling = check_evidence_correlation(&[CorrelationEventNode {
            receipt_id: "r2".into(),
            correlation_id: "c1".into(),
            parent_event_id: Some("missing".into()),
        }]);
        assert!(!dangling.valid);
        assert!(dangling
            .issues
            .contains(&"dangling_parent:r2->missing".to_owned()));

        let cyclic = check_evidence_correlation(&[
            CorrelationEventNode {
                receipt_id: "a".into(),
                correlation_id: "c1".into(),
                parent_event_id: Some("b".into()),
            },
            CorrelationEventNode {
                receipt_id: "b".into(),
                correlation_id: "c1".into(),
                parent_event_id: Some("a".into()),
            },
        ]);
        assert!(!cyclic.valid);
        assert!(cyclic
            .issues
            .iter()
            .any(|i| i.starts_with("cycle_detected:")));
    }

    #[test]
    fn verify_attestation_with_no_trusted_keys_is_unverified() {
        let signer = TestSigner(SigningKey::from_bytes(&[0x61; 32]));
        let receipt = signed_receipt(&signer, ReceiptKind::Decision, 0, GENESIS_PREV_HASH);
        let verdict = verify_attestation(&receipt, None, None);
        assert!(verdict.valid);
        assert!(verdict.integrity_ok);
        assert_eq!(verdict.authenticity, "unverified");
        assert_eq!(verdict.code, CODE_OK);
    }

    #[test]
    fn verify_attestation_with_trusted_matching_key_is_verified() {
        let signer = TestSigner(SigningKey::from_bytes(&[0x62; 32]));
        let receipt = signed_receipt(&signer, ReceiptKind::Decision, 0, GENESIS_PREV_HASH);
        let trusted_key = signer.0.verifying_key().to_bytes();
        let verdict = verify_attestation(&receipt, None, Some(&[trusted_key]));
        assert!(verdict.valid);
        assert!(verdict.integrity_ok);
        assert_eq!(verdict.authenticity, "verified");
        assert_eq!(verdict.code, CODE_OK);
    }

    #[test]
    fn verify_attestation_with_trusted_nonmatching_key_is_unverified() {
        let signer = TestSigner(SigningKey::from_bytes(&[0x63; 32]));
        let receipt = signed_receipt(&signer, ReceiptKind::Decision, 0, GENESIS_PREV_HASH);
        let wrong_key = [0x99u8; 32];
        let verdict = verify_attestation(&receipt, None, Some(&[wrong_key]));
        assert!(verdict.valid);
        assert!(verdict.integrity_ok);
        assert_eq!(verdict.authenticity, "unverified");
        assert_eq!(verdict.code, CODE_OK);
    }

    #[test]
    fn verify_attestation_with_tampered_signature() {
        let signer = TestSigner(SigningKey::from_bytes(&[0x64; 32]));
        let mut receipt = signed_receipt(&signer, ReceiptKind::Decision, 0, GENESIS_PREV_HASH);
        let signature = receipt["signatureHex"].as_str().expect("sig").to_owned();
        let mut chars: Vec<char> = signature.chars().collect();
        let last = chars.len() - 1;
        chars[last] = if chars[last] == '0' { '1' } else { '0' };
        receipt["signatureHex"] = json!(chars.into_iter().collect::<String>());
        let verdict = verify_attestation(&receipt, None, None);
        assert!(!verdict.valid);
        assert!(!verdict.integrity_ok);
        assert_eq!(verdict.authenticity, "unverified");
    }
}
