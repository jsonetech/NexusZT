//! Pure verification logic behind the MCP tools.
//!
//! Every function here delegates to the public `nexus-acp` API and only shapes
//! its result for JSON; the MCP layer adds input decoding, never a second
//! verification rule set. That is what keeps the tool verdicts identical to the
//! CLI's.

use nexus_acp::merkle::{verify_consistency, verify_inclusion};
use nexus_acp::receipt::{verify_receipt_strict, ReceiptError, SignedReceipt};
use nexus_acp::verify_policy::{
    verify_with_mode, CheckpointV2, VerifyDecision, VerifyMode, VerifyPolicy, VerifyVerdict,
};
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
}

impl AttestationVerdict {
    fn malformed(error: String) -> Self {
        Self {
            valid: false,
            code: CODE_MALFORMED_ATTESTATION.to_owned(),
            error: Some(error),
            kid: None,
            payload_sha256: None,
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

/// Verifies a signed receipt exactly like [`nexus_acp::verify_receipt_strict`].
///
/// `attestation` is the `SignedReceipt` envelope as a JSON value, or a string
/// containing its JSON text. A value that is not a signed receipt is reported
/// as an invalid verdict (`malformed_attestation`), never as a protocol error.
#[must_use]
pub fn verify_attestation(
    attestation: &Value,
    expected_prev_hash: Option<&str>,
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
    let signed = match serde_json::from_value::<SignedReceipt>(parsed) {
        Ok(signed) => signed,
        Err(error) => {
            return AttestationVerdict::malformed(format!(
                "attestation is not a signed receipt: {error}"
            ))
        }
    };

    let kid = Some(signed.kid.clone());
    let payload_sha256 = Some(signed.payload_sha256.clone());
    match verify_receipt_strict(&signed, expected_prev_hash) {
        Ok(()) => AttestationVerdict {
            valid: true,
            code: CODE_OK.to_owned(),
            error: None,
            kid,
            payload_sha256,
        },
        Err(error) => AttestationVerdict {
            valid: false,
            code: receipt_error_code(&error).to_owned(),
            error: Some(error.to_string()),
            kid,
            payload_sha256,
        },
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
/// Returns a message when `checkpoint` or `policy` is not the expected JSON shape.
pub fn verify_checkpoint(
    checkpoint: &Value,
    policy: &Value,
    mode: VerifyMode,
) -> Result<CheckpointVerdict, String> {
    let checkpoint: CheckpointV2 = serde_json::from_value(checkpoint.clone())
        .map_err(|error| format!("checkpoint is not a CheckpointV2: {error}"))?;
    let policy: VerifyPolicy = serde_json::from_value(policy.clone())
        .map_err(|error| format!("policy is not a VerifyPolicy: {error}"))?;
    Ok(verify_with_mode(&checkpoint, &policy, mode).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_hash32_rejects_bad_hex_and_bad_length() {
        assert!(decode_hash32("root", &"ab".repeat(32)).is_ok());
        assert!(decode_hash32("root", "zz").is_err());
        assert!(decode_hash32("root", "ab").is_err());
    }

    #[test]
    fn malformed_attestation_is_an_invalid_verdict() {
        let verdict = verify_attestation(&serde_json::json!("{not json"), None);
        assert!(!verdict.valid);
        assert_eq!(verdict.code, CODE_MALFORMED_ATTESTATION);
        assert!(verdict.error.is_some());
        assert!(verdict.kid.is_none());
    }
}
