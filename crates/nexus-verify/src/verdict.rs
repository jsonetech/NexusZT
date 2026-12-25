//! The verdict model: check ids, statuses, typed failure codes and the
//! structured result the library, the CLI and (in F3b) the WASM build share.

use serde::Serialize;

/// Check id: the receipt's Ed25519 signature against its embedded key.
pub const CHECK_RECEIPT_SIGNATURE: &str = "receipt_signature";
/// Check id: the chain link to the previous receipt.
pub const CHECK_CHAIN_PREV_HASH: &str = "chain_prev_hash";
/// Check id: the RFC 9162 inclusion proof.
pub const CHECK_MERKLE_INCLUSION: &str = "merkle_inclusion";
/// Check id: the checkpoint root against the proof.
pub const CHECK_CHECKPOINT_ROOT: &str = "checkpoint_root";
/// Check id: the RFC 3161 timestamp token, when the bundle carries one.
pub const CHECK_TSA_TOKEN: &str = "tsa_token";
/// Check id: the receipt key against the bundle's key directory.
pub const CHECK_KEY_DIRECTORY: &str = "key_directory";
/// Check id: the selective-redaction descriptor against the payload.
pub const CHECK_PAYLOAD_REDACTION: &str = "payload_redaction";
/// Check id: the offline distinct-operator witness quorum (additive F5 check).
pub use crate::checkpoint_note::CHECK_WITNESS_QUORUM;
/// Check id: optional post-quantum (ML-DSA) signature slot (additive check,
/// emitted only when a receipt carries ML-DSA signature slots).
pub const CHECK_PQ_SIGNATURE: &str = "pq_signature";

/// Every check id, in verdict order.
pub const CHECK_IDS: [&str; 7] = [
    CHECK_RECEIPT_SIGNATURE,
    CHECK_CHAIN_PREV_HASH,
    CHECK_MERKLE_INCLUSION,
    CHECK_CHECKPOINT_ROOT,
    CHECK_TSA_TOKEN,
    CHECK_KEY_DIRECTORY,
    CHECK_PAYLOAD_REDACTION,
];

/// Outcome of one check.
///
/// [`CheckStatus::Redacted`] is deliberately not [`CheckStatus::Ok`]: a field
/// the producer exported hash-only was not verified, it was only found to be
/// consistently redacted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckStatus {
    /// The check ran and passed.
    Ok,
    /// The check ran and failed.
    Failed,
    /// The bundle does not carry what the check needs.
    NotChecked,
    /// The optional evidence is not in the bundle.
    NotPresent,
    /// The producer redacted what the check would have inspected; nothing was
    /// verified, the redaction itself was found consistent.
    Redacted,
}

impl CheckStatus {
    /// Stable label of the status for the human output.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Failed => "FAILED",
            Self::NotChecked => "not checked",
            Self::NotPresent => "not in bundle",
            Self::Redacted => "redacted",
        }
    }
}

/// Typed failure code of a check.
///
/// This is the stable machine contract of a non-green verdict: a code is
/// never renumbered or reused once shipped, and an unknown code is a
/// rejection on the consumer side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum VerifyCode {
    /// The receipt signature, payload hash or key id does not verify.
    ReceiptSignatureInvalid,
    /// The receipt's chain fields are missing or incoherent.
    ChainMalformed,
    /// The receipt does not link to the predecessor the bundle declares.
    ChainPrevHashMismatch,
    /// The inclusion proof, leaf or root could not be read.
    MerkleProofMalformed,
    /// The leaf does not follow the proof to the checkpoint root.
    MerkleInclusionInvalid,
    /// The checkpoint root or the proof is not readable.
    CheckpointMalformed,
    /// The proof rebuilds a different root than the declared checkpoint.
    CheckpointRootMismatch,
    /// A timestamp token is present but no trusted roots came with it.
    TsaMissingRoots,
    /// The timestamp token is not DER, not hex, or carries no TSTInfo.
    TsaMalformedToken,
    /// A trusted timestamp root is not hex.
    TsaMalformedRoot,
    /// The token's message imprint does not cover the checkpoint root.
    TsaImprintMismatch,
    /// The token's message imprint uses a digest this build does not know.
    TsaUnsupportedDigest,
    /// A key directory entry is inconsistent (key, fingerprint or key id).
    KeyDirectoryMalformed,
    /// The directory's key for this key id is not the receipt's key.
    KeyDirectoryMismatch,
    /// The key directory has no entry for the receipt's key id.
    UnknownIssuer,
    /// The redaction descriptor is not readable or does not match its shape.
    RedactionMalformed,
    /// A field the descriptor names is still exported in clear.
    RedactionNotApplied,
    /// A redacted field's hash commitment differs from the descriptor's.
    RedactionHashMismatch,
    /// A field the descriptor names is not in the payload.
    RedactionPathMissing,
    /// The offline witness cosignature quorum failed (including split view).
    WitnessQuorumInvalid,
    /// The TSA certificate chain does not reach a root in the verifier's policy.
    TsaCertUntrusted,
    /// The signer certificate lacks the critical `id-kp-timeStamping` EKU.
    TsaEkuMissing,
    /// A certificate in the signer chain is not valid at the token's genTime.
    TsaCertExpired,
    /// The CMS signature or signed attributes of the timestamp token do not verify.
    TsaSignatureInvalid,
    /// No token is present while the policy requires a timestamp.
    TsaRequiredMissing,
    /// The receipt key is not listed in the verifier's external issuer policy.
    IssuerRequiredMissing,
    /// The verifier's witness quorum requirement is not met.
    WitnessQuorumUnmet,
    /// A post-quantum ML-DSA signature slot is present but unavailable in this verifier.
    MlDsaUnavailable,
}

impl VerifyCode {
    /// Stable snake_case label, the same one serde writes.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ReceiptSignatureInvalid => "receipt_signature_invalid",
            Self::ChainMalformed => "chain_malformed",
            Self::ChainPrevHashMismatch => "chain_prev_hash_mismatch",
            Self::MerkleProofMalformed => "merkle_proof_malformed",
            Self::MerkleInclusionInvalid => "merkle_inclusion_invalid",
            Self::CheckpointMalformed => "checkpoint_malformed",
            Self::CheckpointRootMismatch => "checkpoint_root_mismatch",
            Self::TsaMissingRoots => "tsa_missing_roots",
            Self::TsaMalformedToken => "tsa_malformed_token",
            Self::TsaMalformedRoot => "tsa_malformed_root",
            Self::TsaImprintMismatch => "tsa_imprint_mismatch",
            Self::TsaUnsupportedDigest => "tsa_unsupported_digest",
            Self::KeyDirectoryMalformed => "key_directory_malformed",
            Self::KeyDirectoryMismatch => "key_directory_mismatch",
            Self::UnknownIssuer => "unknown_issuer",
            Self::RedactionMalformed => "redaction_malformed",
            Self::RedactionNotApplied => "redaction_not_applied",
            Self::RedactionHashMismatch => "redaction_hash_mismatch",
            Self::RedactionPathMissing => "redaction_path_missing",
            Self::WitnessQuorumInvalid => "witness_quorum_invalid",
            Self::TsaCertUntrusted => "tsa_cert_untrusted",
            Self::TsaEkuMissing => "tsa_eku_missing",
            Self::TsaCertExpired => "tsa_cert_expired",
            Self::TsaSignatureInvalid => "tsa_signature_invalid",
            Self::TsaRequiredMissing => "tsa_required_missing",
            Self::IssuerRequiredMissing => "issuer_required_missing",
            Self::WitnessQuorumUnmet => "witness_quorum_unmet",
            Self::MlDsaUnavailable => "ml_dsa_unavailable",
        }
    }
}

/// One named check of the verdict.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckResult {
    /// Stable id ([`CHECK_RECEIPT_SIGNATURE`], ...).
    pub id: &'static str,
    /// What the check decided.
    pub status: CheckStatus,
    /// Typed failure or untrusted-anchor code; a failed or untrusted check carries one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<VerifyCode>,
    /// One sentence: what was checked, or why it failed.
    pub detail: String,
}

impl CheckResult {
    /// A passing check.
    #[must_use]
    pub fn ok(id: &'static str, detail: impl Into<String>) -> Self {
        Self {
            id,
            status: CheckStatus::Ok,
            code: None,
            detail: detail.into(),
        }
    }

    /// A failing check with its typed code.
    #[must_use]
    pub fn failed(id: &'static str, code: VerifyCode, detail: impl Into<String>) -> Self {
        Self {
            id,
            status: CheckStatus::Failed,
            code: Some(code),
            detail: detail.into(),
        }
    }

    /// A check the bundle gives nothing to decide.
    #[must_use]
    pub fn not_checked(id: &'static str, detail: impl Into<String>) -> Self {
        Self {
            id,
            status: CheckStatus::NotChecked,
            code: None,
            detail: detail.into(),
        }
    }

    /// A check that withheld trust because no verifier-chosen anchor matched.
    ///
    /// Not a failure: the bundle stays coherent, but the claim is not
    /// established. The code names the missing trust anchor.
    #[must_use]
    pub fn untrusted(id: &'static str, code: VerifyCode, detail: impl Into<String>) -> Self {
        Self {
            id,
            status: CheckStatus::NotChecked,
            code: Some(code),
            detail: detail.into(),
        }
    }

    /// A check whose optional evidence is absent.
    #[must_use]
    pub fn not_present(id: &'static str, detail: impl Into<String>) -> Self {
        Self {
            id,
            status: CheckStatus::NotPresent,
            code: None,
            detail: detail.into(),
        }
    }

    /// A check that found only producer-redacted content.
    #[must_use]
    pub fn redacted(id: &'static str, detail: impl Into<String>) -> Self {
        Self {
            id,
            status: CheckStatus::Redacted,
            code: None,
            detail: detail.into(),
        }
    }
}

/// The trust level reached under a verifier-chosen policy (D0).
///
/// Timestamping and witness quorum are orthogonal to this level and are
/// reported by [`Verdict::timestamped`] and [`Verdict::witnessed`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum VerdictLevel {
    /// A core cryptographic or CMS check failed.
    #[default]
    Invalid,
    /// Signature, chain and inclusion hold, but the issuer is not in the
    /// verifier's policy.
    Coherent,
    /// The receipt key is listed in the verifier's external issuer policy.
    IssuerTrusted,
}

impl VerdictLevel {
    /// Stable uppercase label.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Invalid => "INVALID",
            Self::Coherent => "COHERENT",
            Self::IssuerTrusted => "ISSUER_TRUSTED",
        }
    }
}

/// The structured verdict of one bundle.
///
/// The three policy fields are absent in the legacy no-policy path so its
/// JSON stays byte-identical to the committed conformance corpus; they are
/// populated only by [`crate::verify_bundle_with_policy`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Verdict {
    /// No check failed (`not_checked`, `not_present` and `redacted` do not
    /// invalidate).
    pub valid: bool,
    /// Every check, in a fixed order ([`CHECK_IDS`]).
    pub checks: Vec<CheckResult>,
    /// What the bundle establishes, as one sentence per established claim.
    pub proves: Vec<String>,
    /// What it does not establish, so a green verdict is never read as more.
    pub does_not_prove: Vec<String>,
    /// Trust level reached under the verifier's policy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<VerdictLevel>,
    /// Whether a trusted RFC 3161 timestamp chained to a policy root was verified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timestamped: Option<bool>,
    /// Whether the verifier's distinct-operator witness quorum was verified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub witnessed: Option<bool>,
}

impl Verdict {
    /// The check with `id`, when the verdict has one.
    #[must_use]
    pub fn check(&self, id: &str) -> Option<&CheckResult> {
        self.checks.iter().find(|check| check.id == id)
    }

    /// Whether a trusted timestamp was verified.
    #[must_use]
    pub fn is_timestamped(&self) -> bool {
        self.timestamped.unwrap_or(false)
    }

    /// Whether the witness quorum was verified.
    #[must_use]
    pub fn is_witnessed(&self) -> bool {
        self.witnessed.unwrap_or(false)
    }

    /// The reached trust level, or `Invalid` / `Coherent` inferred from `valid`
    /// for a legacy verdict.
    #[must_use]
    pub fn reached_level(&self) -> VerdictLevel {
        self.level.unwrap_or(if self.valid {
            VerdictLevel::Coherent
        } else {
            VerdictLevel::Invalid
        })
    }
}
