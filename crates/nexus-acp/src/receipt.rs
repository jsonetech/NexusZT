// SPDX-License-Identifier: Apache-2.0
//! Canonical JSON serialization (zero-float), SHA-256 hashing, v1.1 Ed25519
//! receipt signing with domain separation, `verify_strict`, and boot KAT.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use ed25519_dalek::{Signature as EdSignature, Signer as _, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

use crate::merkle::{leaf_hash, merkle_root};
use crate::policy::{Decision, Verdict};
use crate::spi::{Checkpoint, ReceiptSigner, TurnCounters};
use bon::Builder;

/// Pinned receipt schema version (`v1.1`).
pub const RECEIPT_VERSION: &str = "1.1";
/// Domain separation prefix applied before signing/verifying v1.1 receipts.
pub const RECEIPT_DOMAIN: &[u8] = b"nexus-acp/receipt/v1.1\0";
/// Receipt schema version (`v1.2`) adding `kind`, `decisionRef`, `decidedBy: "agent"`, and `audit_gap`.
pub const RECEIPT_VERSION_V1_2: &str = "1.2";
/// Domain separation prefix applied before signing/verifying v1.2 receipts.
pub const RECEIPT_DOMAIN_V1_2: &[u8] = b"nexus-acp/receipt/v1.2\0";
/// 64-zero genesis `prevHash` for `seq == 0`.
pub const GENESIS_PREV_HASH: &str =
    "0000000000000000000000000000000000000000000000000000000000000000";

/// Explicit receipt kind introduced in schema v1.2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReceiptKind {
    /// Permission or elicitation policy decision.
    Decision,
    /// Unpermissioned or post-decision operation observation (`fs/*`, `terminal/*`).
    Observation,
    /// Signed declaration of lost observation receipts due to sink overflow.
    AuditGap,
    /// Honest, probed execution posture of the runtime (`E/I/A/K` tiers).
    Posture,
    /// Session close record (`record_count`, `session_hash`, `duration_ms`,
    /// optional externally anchored root hash). Additive; does not alter the
    /// canonical bytes of existing kinds.
    SessionEnd,
    /// A domain attestation sealed through the gateway (for example a
    /// verified cook). Additive; does not alter the canonical bytes of
    /// existing kinds.
    VerifiedCook,
    /// A generic domain attestation sealed through the gateway for a
    /// product-domain profile (for example a record of a regulated activity).
    /// Additive; does not alter the canonical bytes of existing kinds.
    DomainAttestation,
    /// Versioned AI system / multi-agent stack inventory entry and Art. 6(3)
    /// classification assessment. Additive; never alters bytes of `1..=7`.
    InventoryEntry,
    /// Normalized protocol event (MCP, A2A, AG-UI, System, or Art. 50
    /// disclosure) linked by `correlation_id`. Additive.
    ProtocolEvent,
    /// Persisted Art. 14 human oversight decision with anti-anchoring witness
    /// and mandatory rationale. Additive.
    HumanOversight,
    /// Annex IV `2(g)` dated and signed validation test report. Additive.
    TestReport,
    /// Annex IV `2(f)` pre-determined change envelope. Additive.
    ChangeEnvelope,
    /// Art. 18 WORM retention lock attestation seal. Additive.
    RetentionSeal,
}

impl ReceiptKind {
    /// Stable wire code. Never reuse a code of a retired kind.
    #[must_use]
    pub const fn code(self) -> u32 {
        match self {
            Self::Decision => 1,
            Self::Observation => 2,
            Self::AuditGap => 3,
            Self::Posture => 4,
            Self::SessionEnd => 5,
            Self::VerifiedCook => 6,
            Self::DomainAttestation => 7,
            Self::InventoryEntry => 8,
            Self::ProtocolEvent => 9,
            Self::HumanOversight => 10,
            Self::TestReport => 11,
            Self::ChangeEnvelope => 12,
            Self::RetentionSeal => 13,
        }
    }

    /// Decode a wire code; an unknown code is a typed reject, never a guess.
    ///
    /// # Errors
    ///
    /// Returns [`UnknownKind`] for any code this build does not know.
    pub fn from_code(code: u32) -> Result<Self, UnknownKind> {
        match code {
            1 => Ok(Self::Decision),
            2 => Ok(Self::Observation),
            3 => Ok(Self::AuditGap),
            4 => Ok(Self::Posture),
            5 => Ok(Self::SessionEnd),
            6 => Ok(Self::VerifiedCook),
            7 => Ok(Self::DomainAttestation),
            8 => Ok(Self::InventoryEntry),
            9 => Ok(Self::ProtocolEvent),
            10 => Ok(Self::HumanOversight),
            11 => Ok(Self::TestReport),
            12 => Ok(Self::ChangeEnvelope),
            13 => Ok(Self::RetentionSeal),
            other => Err(UnknownKind(other)),
        }
    }
}

/// A receipt kind code this build does not know.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("unknown receipt kind code {0}")]
pub struct UnknownKind(pub u32);

/// Maps a regulation ID (for example `EU-852/2004` or `REG-001`) to one or
/// more [`ReceiptKind`] values that satisfy it.
///
/// Used by the compliance validation pipeline to prove that a receipt belongs
/// to a regulated domain. Additive; does not alter the canonical bytes of
/// existing kinds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct ComplianceMap {
    /// Regulation identifier (for example `EU-852/2004`, `REG-001`).
    pub regulation_id: String,
    /// Receipt kinds that satisfy this regulation.
    pub kinds: Vec<ReceiptKind>,
}

impl ComplianceMap {
    /// Create a new compliance map entry.
    #[must_use]
    pub fn new(regulation_id: impl Into<String>, kinds: Vec<ReceiptKind>) -> Self {
        Self {
            regulation_id: regulation_id.into(),
            kinds,
        }
    }

    /// Check whether this receipt kind satisfies the regulation.
    #[must_use]
    pub fn satisfies(&self, kind: ReceiptKind) -> bool {
        self.kinds.contains(&kind)
    }
}

/// Validation error for compliance checks.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ComplianceError {
    /// The kind is not trusted for this regulation.
    #[error("kind {0:?} is not trusted for regulation {1}")]
    UntrustedKind(ReceiptKind, String),
    /// The regulation ID is not known.
    #[error("unknown regulation {0}")]
    UnknownRegulation(String),
}

/// Returns the default industry-agnostic Evidence Plane control-to-`ReceiptKind`
/// compliance mapping. Regulatory labels belong in `config/profiles/`.
#[must_use]
pub fn evidence_plane_default_map() -> Vec<ComplianceMap> {
    vec![
        ComplianceMap::new("EP-INVENTORY", vec![ReceiptKind::InventoryEntry]),
        ComplianceMap::new(
            "EP-TRACEABILITY",
            vec![
                ReceiptKind::Decision,
                ReceiptKind::Observation,
                ReceiptKind::AuditGap,
                ReceiptKind::ProtocolEvent,
            ],
        ),
        ComplianceMap::new("EP-OVERSIGHT", vec![ReceiptKind::HumanOversight]),
        ComplianceMap::new("EP-CHANGE-CONTROL", vec![ReceiptKind::ChangeEnvelope]),
        ComplianceMap::new("EP-VALIDATION", vec![ReceiptKind::TestReport]),
        ComplianceMap::new("EP-RETENTION", vec![ReceiptKind::RetentionSeal]),
    ]
}

/// Compliance validation: checks that a receipt kind is trusted for a given
/// regulation. Returns [`ComplianceError`] if the kind is not trusted.
pub fn compliance_verify(
    kind: ReceiptKind,
    compliance_map: &[ComplianceMap],
) -> Result<(), ComplianceError> {
    for entry in compliance_map {
        if entry.satisfies(kind) {
            return Ok(());
        }
    }
    Err(ComplianceError::UntrustedKind(kind, "unknown".to_string()))
}

/// Reference linking an observation receipt back to its authorizing decision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DecisionRef {
    /// Sequence number of the authorizing decision receipt in the same session chain.
    pub seq: u64,
    /// Canonical SHA-256 request hash of the authorizing decision receipt.
    pub request_hash: String,
}

/// Optional reference linking a decision or observation to the posture receipt under
/// which it was taken. Absent means no posture was recorded, never `null`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PostureRef {
    /// Sequence number of the referenced posture receipt in the same session chain.
    pub seq: u64,
    /// Canonical SHA-256 hex (`payload_sha256`) of the referenced posture receipt.
    pub hash: String,
}

/// Signed link from the first receipt of a respawned chain to the terminal state
/// of its predecessor. Omitted from canonical bytes when absent, so receipts that
/// never crossed a process boundary keep their frozen byte shape.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PredecessorRef {
    /// Session id of the predecessor chain.
    pub session_id: String,
    /// Last sequence number present in the predecessor chain.
    pub last_seq: u64,
    /// Recovered `payload_sha256` of the predecessor chain's terminal receipt.
    pub terminal_hash: String,
}

impl PredecessorRef {
    /// Builds the wire-shape JSON value embedded in a receipt payload.
    #[must_use]
    pub fn to_value(&self) -> Value {
        serde_json::json!({
            "sessionId": self.session_id,
            "lastSeq": self.last_seq,
            "terminalHash": self.terminal_hash,
        })
    }

    /// Reads a predecessor reference from a receipt payload, if present.
    #[must_use]
    pub fn from_receipt(receipt: &Value) -> Option<Self> {
        let link = receipt.get("predecessorRef")?;
        let session_id = link["sessionId"].as_str()?;
        let last_seq = link["lastSeq"].as_u64()?;
        let terminal_hash = link["terminalHash"].as_str()?;
        Some(Self {
            session_id: session_id.to_owned(),
            last_seq,
            terminal_hash: terminal_hash.to_owned(),
        })
    }

    /// Returns whether this reference matches a chain position exactly.
    #[must_use]
    pub fn matches_chain(&self, session_id: &str, next_seq: u64, terminal_hash: &str) -> bool {
        self.session_id == session_id
            && self.last_seq.saturating_add(1) == next_seq
            && self.terminal_hash == terminal_hash
    }
}

/// Who actually made the final decision returned on the wire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DecidedBy {
    /// Policy engine decided automatically (`allow` or `deny`).
    Policy,
    /// Human operator decided (`policyVerdict == "ask"`).
    Human,
    /// Protocol-level cancellation (`$/cancel_request`) or mode transition.
    Protocol,
    /// Agent executed an operation on its own authority without requesting permission.
    Agent,
}

/// Errors produced during receipt canonicalization, signing, verification, or persistence.
#[derive(Debug, thiserror::Error)]
pub enum ReceiptError {
    /// A JSON float was encountered (forbidden for cross-language canonical determinism).
    #[error("floating-point numbers are forbidden in canonical receipts")]
    FloatForbidden,
    /// Duplicate JSON object key encountered during strict parse.
    #[error("duplicate JSON key forbidden in canonical receipts: {0}")]
    DuplicateKey(String),
    /// Failed to decode hex-encoded key or signature.
    #[error("invalid hex encoding: {0}")]
    InvalidHex(String),
    /// Key or signature length did not match Ed25519 requirements.
    #[error("invalid length: expected {expected} bytes, got {actual}")]
    InvalidLength {
        /// Expected byte length.
        expected: usize,
        /// Actual decoded byte length.
        actual: usize,
    },
    /// Ed25519 signature, schema, or hash verification failed.
    #[error("receipt verification failed: {0}")]
    VerificationFailed(String),
    /// A respawn presented a missing or mismatched predecessor reference, or a
    /// receipt regressed its sequence: continuing would fork the audit trail.
    #[error("chain bifurcation detected: {0}")]
    ChainFork(String),
    /// A JSON value nested deeper than [`MAX_CANONICAL_DEPTH`]: refusing it keeps
    /// canonicalization from recursing until the stack overflows.
    #[error("JSON nesting exceeds {limit} levels")]
    NestingTooDeep {
        /// The maximum accepted nesting depth.
        limit: usize,
    },
    /// File I/O error.
    #[error("receipt store I/O error: {0}")]
    Io(#[from] std::io::Error),
    /// JSON parsing error.
    #[error("receipt JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

/// Detached signed v1.1 audit receipt envelope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignedReceipt {
    /// Canonical v1.1 receipt payload.
    pub receipt: Value,
    /// Lowercase hex SHA-256 of `canonical_strict(&receipt)`.
    pub payload_sha256: String,
    /// Lowercase hex 64-byte Ed25519 signature over `RECEIPT_DOMAIN || canonical_strict(&receipt)`.
    pub signature_hex: String,
    /// Lowercase hex 32-byte Ed25519 verifying key.
    pub public_key_hex: String,
    /// 16-char lowercase hex key id (`SHA-256(pubkey)[0..8]`).
    pub kid: String,
    /// Pinned algorithm (`"Ed25519"`).
    pub alg: String,
    /// Optional additional algorithm signature slots (e.g. Ed25519 + ML-DSA-65
    /// when `DoubleSigner` is active). Omitted from JSON when `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature_slots: Option<Vec<crate::verify_policy::SignatureSlot>>,
    /// Optional salted commitments selectively bound to this receipt. Omitted
    /// from JSON when `None` so existing canonical envelopes stay identical.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub salted_commitments: Option<Vec<crate::salted_commitment::SaltedCommitment>>,
}

/// Computes the 16-char lowercase hex `kid` (`SHA-256(pubkey)[0..8]`).
#[must_use]
pub fn compute_kid(pubkey: &[u8; 32]) -> String {
    let digest = Sha256::digest(pubkey);
    encode_hex(&digest[..8])
}

/// Recursively sorts all JSON object keys lexicographically without whitespace,
/// rejecting any floating-point number.
///
/// # Errors
///
/// Returns [`ReceiptError::FloatForbidden`] if any JSON number is a float.
pub fn canonical_strict(v: &Value) -> Result<Vec<u8>, ReceiptError> {
    let sorted = sort_and_check_value(v)?;
    Ok(serde_json::to_vec(&sorted)?)
}

/// Parses raw JSON text, rejecting duplicate object keys and floats, and
/// returns canonical sorted UTF-8 bytes without whitespace.
///
/// # Errors
///
/// Returns [`ReceiptError::DuplicateKey`], [`ReceiptError::FloatForbidden`], or
/// [`ReceiptError::Json`].
pub fn canonical_strict_str(raw_json: &str) -> Result<Vec<u8>, ReceiptError> {
    check_no_duplicate_keys(raw_json)?;
    let val: Value = serde_json::from_str(raw_json)?;
    canonical_strict(&val)
}

fn check_no_duplicate_keys(raw: &str) -> Result<(), ReceiptError> {
    use std::collections::BTreeSet;
    enum Frame {
        Obj {
            keys: BTreeSet<String>,
            expect_key: bool,
        },
        Arr,
    }

    let bytes = raw.as_bytes();
    let mut i = 0;
    let mut stack: Vec<Frame> = Vec::new();

    while i < bytes.len() {
        match bytes[i] {
            b' ' | b'\t' | b'\n' | b'\r' => i += 1,
            b'{' => {
                stack.push(Frame::Obj {
                    keys: BTreeSet::new(),
                    expect_key: true,
                });
                i += 1;
            }
            b'}' => {
                stack.pop();
                i += 1;
            }
            b'[' => {
                stack.push(Frame::Arr);
                i += 1;
            }
            b']' => {
                stack.pop();
                i += 1;
            }
            b',' => {
                if let Some(Frame::Obj { expect_key, .. }) = stack.last_mut() {
                    *expect_key = true;
                }
                i += 1;
            }
            b':' => {
                if let Some(Frame::Obj { expect_key, .. }) = stack.last_mut() {
                    *expect_key = false;
                }
                i += 1;
            }
            b'"' => {
                let start = i;
                i += 1;
                while i < bytes.len() {
                    if bytes[i] == b'\\' {
                        i += 2;
                    } else if bytes[i] == b'"' {
                        i += 1;
                        break;
                    } else {
                        i += 1;
                    }
                }
                // A trailing `\` in an unterminated string steps past the end.
                i = i.min(bytes.len());
                if let Some(Frame::Obj { keys, expect_key }) = stack.last_mut() {
                    if *expect_key {
                        let key_slice = &raw[start..i];
                        let decoded: String = serde_json::from_str(key_slice)?;
                        if !keys.insert(decoded.clone()) {
                            return Err(ReceiptError::DuplicateKey(decoded));
                        }
                    }
                }
            }
            _ => i += 1,
        }
    }
    Ok(())
}

/// Best-effort canonical JSON serialization (for internal cache keys).
///
/// Bounded like [`canonical_strict`]: past [`MAX_CANONICAL_DEPTH`] the value is
/// returned as-is instead of recursing further, so a hostile payload cannot
/// overflow the stack. This matches [`serde_json`]'s own parse limit (128
/// levels), so any value parsed from network input stays inside the bound;
/// callers that build values programmatically should prefer
/// [`canonical_strict`], which reports the refusal.
#[must_use]
pub fn canonical(v: &Value) -> Vec<u8> {
    let sorted = sort_value_lenient(v, 0);
    serde_json::to_vec(&sorted).unwrap_or_default()
}

/// Deepest JSON nesting `canonical_strict` accepts. Real receipts are shallow
/// (a handful of levels); the limit exists so a hostile payload cannot recurse
/// until the stack overflows.
pub const MAX_CANONICAL_DEPTH: usize = 128;

fn sort_and_check_value(v: &Value) -> Result<Value, ReceiptError> {
    sort_and_check_value_at(v, 0)
}

fn sort_and_check_value_at(v: &Value, depth: usize) -> Result<Value, ReceiptError> {
    if depth > MAX_CANONICAL_DEPTH {
        return Err(ReceiptError::NestingTooDeep {
            limit: MAX_CANONICAL_DEPTH,
        });
    }
    match v {
        Value::Number(n) => {
            if !n.is_i64() && !n.is_u64() {
                return Err(ReceiptError::FloatForbidden);
            }
            Ok(Value::Number(n.clone()))
        }
        Value::Object(map) => {
            let mut btree = BTreeMap::new();
            for (k, val) in map {
                btree.insert(k.clone(), sort_and_check_value_at(val, depth + 1)?);
            }
            let mut ordered = Map::new();
            for (k, val) in btree {
                ordered.insert(k, val);
            }
            Ok(Value::Object(ordered))
        }
        Value::Array(arr) => {
            let mut out = Vec::with_capacity(arr.len());
            for item in arr {
                out.push(sort_and_check_value_at(item, depth + 1)?);
            }
            Ok(Value::Array(out))
        }
        other => Ok(other.clone()),
    }
}

fn sort_value_lenient(v: &Value, depth: usize) -> Value {
    if depth > MAX_CANONICAL_DEPTH {
        return v.clone();
    }
    match v {
        Value::Object(map) => {
            let mut btree = BTreeMap::new();
            for (k, val) in map {
                btree.insert(k.clone(), sort_value_lenient(val, depth + 1));
            }
            let mut ordered = Map::new();
            for (k, val) in btree {
                ordered.insert(k, val);
            }
            Value::Object(ordered)
        }
        Value::Array(arr) => Value::Array(
            arr.iter()
                .map(|val| sort_value_lenient(val, depth + 1))
                .collect(),
        ),
        other => other.clone(),
    }
}

/// Computes lowercase hexadecimal SHA-256 of `bytes`.
#[must_use]
pub fn sha256_hex(bytes: &[u8]) -> String {
    encode_hex(&Sha256::digest(bytes))
}

fn domain_for_version(version: Option<&str>) -> Result<&'static [u8], ReceiptError> {
    match version {
        Some(RECEIPT_VERSION) => Ok(RECEIPT_DOMAIN),
        Some(RECEIPT_VERSION_V1_2) => Ok(RECEIPT_DOMAIN_V1_2),
        Some(other) => Err(ReceiptError::VerificationFailed(format!(
            "unsupported receipt version: {other}"
        ))),
        None => Err(ReceiptError::VerificationFailed(
            "missing receipt version field 'v'".to_owned(),
        )),
    }
}

/// Computes `<domain-for-v> || canonical_strict(receipt)` dispatching on `receipt["v"]`.
///
/// # Errors
///
/// Returns [`ReceiptError`] if `receipt["v"]` is unsupported, contains floats, or fails serialization.
pub fn domain_separated_bytes(receipt: &Value) -> Result<Vec<u8>, ReceiptError> {
    let domain = domain_for_version(receipt["v"].as_str())?;
    let canon = canonical_strict(receipt)?;
    let mut out = Vec::with_capacity(domain.len() + canon.len());
    out.extend_from_slice(domain);
    out.extend_from_slice(&canon);
    Ok(out)
}

/// Input parameters for constructing a v1.1 audit receipt.
#[derive(Builder)]
pub struct ReceiptBuildInput<'a> {
    /// Raw ACP request `params`.
    pub params: &'a Value,
    /// Policy verdict.
    pub verdict: &'a Verdict,
    /// Canonical SHA-256 hex of the active policy.
    pub policy_hash: &'a str,
    /// Per-turn counters at decision time.
    pub counters: &'a TurnCounters,
    /// RFC 3339 UTC timestamp from injected [`crate::spi::Clock`].
    pub ts: &'a str,
    /// Signer `kid` (hex16).
    pub kid: &'a str,
    /// Per-session sequence number (`>= 0`).
    pub seq: u64,
    /// Canonical SHA-256 hex of the previous receipt (or [`GENESIS_PREV_HASH`]).
    pub prev_hash: &'a str,
    /// Who actually decided on the wire.
    pub decided_by: DecidedBy,
    /// Final outcome object returned on the wire.
    pub final_outcome: Value,
    /// Whether the upstream circuit breaker was open.
    pub breaker_open: bool,
    /// Redaction mode (`"root-relative"` or `"hash-only"`).
    pub redaction: &'a str,
}

/// Input parameters for constructing a v1.2 audit receipt (`decision`, `observation`, or `audit_gap`).
#[derive(Builder)]
pub struct ReceiptV12BuildInput<'a> {
    /// Base receipt parameters.
    pub base: ReceiptBuildInput<'a>,
    /// Explicit v1.2 receipt kind.
    pub kind: ReceiptKind,
    /// Optional reference to the authorizing decision receipt (`seq`, `requestHash`).
    pub decision_ref: Option<&'a DecisionRef>,
    /// Optional reference to the posture receipt this receipt was taken under.
    /// Omitted from canonical bytes when `None` so the 18 frozen vectors stay identical.
    pub posture_ref: Option<&'a PostureRef>,
    /// Optional gap metadata payload when `kind == ReceiptKind::AuditGap`.
    pub gap: Option<Value>,
}

/// Input parameters for constructing a v1.2 `ReceiptKind::Posture` receipt.
///
/// Posture receipts use the v1.2 version and domain (they are a kind, not a new
/// version) but carry a distinct, domain-separated payload: the probed `E/I/A/K`
/// tiers, platform, degradation flag, and optional probe evidence.
pub struct PostureBuildInput<'a> {
    /// RFC 3339 UTC timestamp from the injected clock.
    pub ts: &'a str,
    /// Signer `kid` (hex16).
    pub kid: &'a str,
    /// ACP session id owning this posture chain position.
    pub session_id: &'a str,
    /// Per-session sequence number.
    pub seq: u64,
    /// Canonical SHA-256 hex of the previous receipt (or [`GENESIS_PREV_HASH`]).
    pub prev_hash: &'a str,
    /// Verified enforcement tier (`0..=3`).
    pub e_tier: u8,
    /// Verified isolation tier (`0..=3`).
    pub i_tier: u8,
    /// Verified attestation tier (`0..=3`).
    pub a_tier: u8,
    /// Verified key-custody tier (`0..=3`).
    pub k_tier: u8,
    /// Platform identifier the probe ran on.
    pub platform: &'a str,
    /// `true` when declared posture was degraded to match the probe.
    pub degraded: bool,
    /// Present when the host is nested (WSL/VM); omitted when unknown.
    pub host_is_nested: Option<bool>,
    /// Optional fine-grained mechanism evidence.
    pub probe_evidence: Option<&'a Value>,
}

/// Borrowed fields used by [`build_posture`] to produce a v1.2 posture payload.
pub struct PosturePayloadFields<'a> {
    /// RFC 3339 UTC timestamp.
    pub ts: &'a str,
    /// Signer `kid` (hex16).
    pub kid: &'a str,
    /// ACP session id owning this posture chain position.
    pub session_id: &'a str,
    /// Per-session sequence number.
    pub seq: u64,
    /// Canonical SHA-256 hex of the previous receipt.
    pub prev_hash: &'a str,
    /// Verified enforcement tier.
    pub e_tier: u8,
    /// Verified isolation tier.
    pub i_tier: u8,
    /// Verified attestation tier.
    pub a_tier: u8,
    /// Verified key-custody tier.
    pub k_tier: u8,
    /// Platform identifier.
    pub platform: &'a str,
    /// Whether declared posture was degraded.
    pub degraded: bool,
    /// Nested-host hint, when known.
    pub host_is_nested: Option<bool>,
    /// Optional fine-grained mechanism evidence.
    pub probe_evidence: Option<&'a Value>,
    /// Version of the emitting agent, when the source pins one.
    pub agent_version: Option<&'a str>,
}

/// Source of fields for a v1.2 posture payload.
///
/// The frozen [`PostureBuildInput`] supplies no agent version so legacy vectors
/// keep their bytes; the production wire input supplies a mandatory, non-empty one.
pub trait PosturePayloadSource {
    /// Borrows the fields for one posture receipt.
    fn posture_fields(&self) -> PosturePayloadFields<'_>;
}

impl PosturePayloadSource for PostureBuildInput<'_> {
    fn posture_fields(&self) -> PosturePayloadFields<'_> {
        PosturePayloadFields {
            ts: self.ts,
            kid: self.kid,
            session_id: self.session_id,
            seq: self.seq,
            prev_hash: self.prev_hash,
            e_tier: self.e_tier,
            i_tier: self.i_tier,
            a_tier: self.a_tier,
            k_tier: self.k_tier,
            platform: self.platform,
            degraded: self.degraded,
            host_is_nested: self.host_is_nested,
            probe_evidence: self.probe_evidence,
            agent_version: None,
        }
    }
}

/// Production posture build input that pins an agent version in the receipt.
pub struct PostureWithAgentVersion<'a> {
    /// Base posture fields, including the chain position and clock/signer values.
    pub base: PostureBuildInput<'a>,
    /// Non-empty version of the emitting agent.
    pub agent_version: &'a str,
}

impl PosturePayloadSource for PostureWithAgentVersion<'_> {
    fn posture_fields(&self) -> PosturePayloadFields<'_> {
        let mut fields = self.base.posture_fields();
        fields.agent_version = Some(self.agent_version);
        fields
    }
}

/// Builds a v1.2 audit receipt JSON payload.
#[must_use]
pub fn build_v1_2(input: &ReceiptV12BuildInput<'_>) -> Value {
    let kind_str = match input.kind {
        ReceiptKind::Decision => "decision",
        ReceiptKind::Observation => "observation",
        ReceiptKind::AuditGap => "audit_gap",
        // `build_posture` is the real constructor. This arm only keeps the match
        // exhaustive; the resulting envelope lacks tier fields and verification
        // rejects it, so misuse fails closed.
        ReceiptKind::Posture => "posture",
        ReceiptKind::SessionEnd => "session_end",
        ReceiptKind::VerifiedCook => "verified_cook",
        ReceiptKind::DomainAttestation => "domain_attestation",
        ReceiptKind::InventoryEntry => "inventory_entry",
        ReceiptKind::ProtocolEvent => "protocol_event",
        ReceiptKind::HumanOversight => "human_oversight",
        ReceiptKind::TestReport => "test_report",
        ReceiptKind::ChangeEnvelope => "change_envelope",
        ReceiptKind::RetentionSeal => "retention_seal",
    };
    let verdict_str = match input.kind {
        ReceiptKind::Observation => "observed",
        ReceiptKind::AuditGap => "gap",
        ReceiptKind::Posture => "posture",
        ReceiptKind::SessionEnd => "session_end",
        ReceiptKind::VerifiedCook => "verified_cook",
        ReceiptKind::DomainAttestation => "domain_attestation",
        ReceiptKind::InventoryEntry => "inventory_entry",
        ReceiptKind::ProtocolEvent => "protocol_event",
        ReceiptKind::HumanOversight => "human_oversight",
        ReceiptKind::TestReport => "test_report",
        ReceiptKind::ChangeEnvelope => "change_envelope",
        ReceiptKind::RetentionSeal => "retention_seal",
        ReceiptKind::Decision => match input.base.verdict.decision {
            Decision::Allow => "allow",
            Decision::Deny => "deny",
            Decision::Ask => "ask",
            Decision::Cancelled => "cancelled",
        },
    };
    let decided_by_str = match input.base.decided_by {
        DecidedBy::Policy => "policy",
        DecidedBy::Human => "human",
        DecidedBy::Protocol => "protocol",
        DecidedBy::Agent => "agent",
    };
    let decision_ref_val = input.decision_ref.map_or(Value::Null, |dr| {
        serde_json::json!({
            "seq": dr.seq,
            "requestHash": dr.request_hash,
        })
    });

    let mut obj = serde_json::json!({
        "v": RECEIPT_VERSION_V1_2,
        "kind": kind_str,
        "ts": input.base.ts,
        "kid": input.base.kid,
        "alg": "Ed25519",
        "sessionId": input.base.params["sessionId"],
        "toolCallId": input.base.params["toolCall"]["toolCallId"],
        "seq": input.base.seq,
        "prevHash": input.base.prev_hash,
        "toolKind": input.base.params["toolCall"]["kind"],
        "policyHash": input.base.policy_hash,
        "requestHash": sha256_hex(&canonical(input.base.params)),
        "policyVerdict": verdict_str,
        "ruleId": input.base.verdict.rule_id,
        "decidedBy": decided_by_str,
        "finalOutcome": input.base.final_outcome,
        "optionId": input.base.verdict.option_id,
        "decisionRef": decision_ref_val,
        "budgetUsed": {
            "toolCalls": input.base.counters.tool_calls,
            "execute": input.base.counters.execute,
        },
        "breakerOpen": input.base.breaker_open,
        "redaction": input.base.redaction,
    });
    if let Some(posture) = input.posture_ref {
        obj["postureRef"] = serde_json::json!({
            "seq": posture.seq,
            "hash": posture.hash,
        });
    }
    if let Some(gap_val) = &input.gap {
        obj["gap"] = gap_val.clone();
    }
    obj
}

/// Builds a v1.2 `posture` receipt JSON payload.
///
/// The envelope stays in the v1.2 domain so existing verification dispatches on
/// `receipt["v"]` unchanged; the posture-specific fields use the snake_case shape
/// shared with `nx-receipt-format::PosturePayload`. A source that pins an agent
/// version adds `agentVersion`; sources without one keep the frozen byte shape.
#[must_use]
pub fn build_posture<T: PosturePayloadSource + ?Sized>(input: &T) -> Value {
    let fields = input.posture_fields();
    let mut obj = serde_json::json!({
        "v": RECEIPT_VERSION_V1_2,
        "kind": "posture",
        "ts": fields.ts,
        "kid": fields.kid,
        "alg": "Ed25519",
        "sessionId": fields.session_id,
        "seq": fields.seq,
        "prevHash": fields.prev_hash,
        "e_tier": fields.e_tier,
        "i_tier": fields.i_tier,
        "a_tier": fields.a_tier,
        "k_tier": fields.k_tier,
        "platform": fields.platform,
        "degraded": fields.degraded,
    });
    if let Some(nested) = fields.host_is_nested {
        obj["host_is_nested"] = serde_json::json!(nested);
    }
    if let Some(evidence) = fields.probe_evidence {
        obj["probe_evidence"] = evidence.clone();
    }
    if let Some(version) = fields.agent_version {
        obj["agentVersion"] = serde_json::json!(version);
    }
    obj
}

/// Input parameters for constructing a v1.2 `ReceiptKind::SessionEnd` close
/// receipt. The `anchor` carries the TSA-anchored root hash resolved externally
/// via `anchor_with_failover` (`None` = `AnchorStatus::Pending`, never an
/// unsigned local clock).
pub struct SessionEndBuildInput<'a> {
    /// RFC 3339 UTC timestamp from the injected clock.
    pub ts: &'a str,
    /// Signer `kid` (hex16).
    pub kid: &'a str,
    /// ACP session id owning this close chain position.
    pub session_id: &'a str,
    /// Per-session sequence number.
    pub seq: u64,
    /// Canonical SHA-256 hex of the previous receipt (or [`GENESIS_PREV_HASH`]).
    pub prev_hash: &'a str,
    /// Number of records in the session queue at close time.
    pub record_count: u64,
    /// Canonical SHA-256 hex over the session queue.
    pub session_hash: &'a str,
    /// Session lifetime in milliseconds.
    pub duration_ms: u64,
    /// TSA-anchored root hash, omitted when absent (`Pending`).
    pub anchor: Option<&'a str>,
}

/// Builds a v1.2 `session_end` close receipt JSON payload.
///
/// The envelope stays in the v1.2 domain; the close-specific fields mirror
/// `nx-receipt-format::SessionEndPayload` (`record_count`, `session_hash`,
/// `duration_ms`, optional `anchor`). `anchor` is omitted from canonical bytes
/// when `None` so a `Pending` close keeps a stable shape.
#[must_use]
pub fn build_session_end(input: &SessionEndBuildInput<'_>) -> Value {
    let mut obj = serde_json::json!({
        "v": RECEIPT_VERSION_V1_2,
        "kind": "session_end",
        "ts": input.ts,
        "kid": input.kid,
        "alg": "Ed25519",
        "sessionId": input.session_id,
        "seq": input.seq,
        "prevHash": input.prev_hash,
        "recordCount": input.record_count,
        "sessionHash": input.session_hash,
        "durationMs": input.duration_ms,
    });
    if let Some(anchor) = input.anchor {
        obj["anchor"] = serde_json::json!(anchor);
    }
    obj
}

/// Builds a v1.1 audit receipt JSON payload.
#[must_use]
pub fn build_v1_1(input: &ReceiptBuildInput<'_>) -> Value {
    let verdict_str = match input.verdict.decision {
        Decision::Allow => "allow",
        Decision::Deny => "deny",
        Decision::Ask => "ask",
        Decision::Cancelled => "cancelled",
    };

    let decided_by_str = match input.decided_by {
        DecidedBy::Policy => "policy",
        DecidedBy::Human => "human",
        DecidedBy::Protocol => "protocol",
        DecidedBy::Agent => "agent",
    };

    serde_json::json!({
        "v": RECEIPT_VERSION,
        "ts": input.ts,
        "kid": input.kid,
        "alg": "Ed25519",
        "sessionId": input.params["sessionId"],
        "toolCallId": input.params["toolCall"]["toolCallId"],
        "seq": input.seq,
        "prevHash": input.prev_hash,
        "toolKind": input.params["toolCall"]["kind"],
        "policyHash": input.policy_hash,
        "requestHash": sha256_hex(&canonical(input.params)),
        "policyVerdict": verdict_str,
        "ruleId": input.verdict.rule_id,
        "decidedBy": decided_by_str,
        "finalOutcome": input.final_outcome,
        "optionId": input.verdict.option_id,
        "budgetUsed": {
            "toolCalls": input.counters.tool_calls,
            "execute": input.counters.execute,
        },
        "breakerOpen": input.breaker_open,
        "redaction": input.redaction,
    })
}

/// Signs a v1.1 `receipt` using a [`ReceiptSigner`] SPI implementation.
///
/// # Errors
///
/// Returns [`ReceiptError`] if canonicalization fails (e.g. float found) or signing fails.
pub fn sign_with_spi(
    signer: &dyn ReceiptSigner,
    receipt: Value,
) -> Result<SignedReceipt, ReceiptError> {
    let domain = domain_for_version(receipt["v"].as_str())?;
    let canon = canonical_strict(&receipt)?;
    let payload_sha256 = sha256_hex(&canon);
    let mut domain_bytes = Vec::with_capacity(domain.len() + canon.len());
    domain_bytes.extend_from_slice(domain);
    domain_bytes.extend_from_slice(&canon);

    let sig = signer
        .sign(&domain_bytes)
        .map_err(|e| ReceiptError::VerificationFailed(e.to_string()))?;
    let pk = signer.public_key_bytes();

    Ok(SignedReceipt {
        receipt,
        payload_sha256,
        signature_hex: encode_hex(&sig),
        public_key_hex: encode_hex(&pk),
        kid: signer.kid(),
        alg: "Ed25519".to_owned(),
        signature_slots: None,
        salted_commitments: None,
    })
}

/// Validates the posture-specific fields of a v1.2 posture receipt.
fn verify_posture_shape(receipt: &Value) -> Result<(), ReceiptError> {
    for field in ["e_tier", "i_tier", "a_tier", "k_tier"] {
        match receipt[field].as_u64() {
            Some(tier) if tier <= 3 => {}
            _ => {
                return Err(ReceiptError::VerificationFailed(format!(
                    "posture {field} must be an integer tier in 0..=3"
                )))
            }
        }
    }
    if receipt["platform"].as_str().is_none_or(str::is_empty) {
        return Err(ReceiptError::VerificationFailed(
            "posture receipt requires a non-empty platform".to_owned(),
        ));
    }
    if !receipt["degraded"].is_boolean() {
        return Err(ReceiptError::VerificationFailed(
            "posture receipt requires a boolean degraded flag".to_owned(),
        ));
    }
    if let Some(nested) = receipt.get("host_is_nested") {
        if !nested.is_boolean() {
            return Err(ReceiptError::VerificationFailed(
                "posture host_is_nested must be a boolean when present".to_owned(),
            ));
        }
    }
    if let Some(evidence) = receipt.get("probe_evidence") {
        if !evidence.is_object() {
            return Err(ReceiptError::VerificationFailed(
                "posture probe_evidence must be an object when present".to_owned(),
            ));
        }
    }
    if let Some(version) = receipt.get("agentVersion") {
        if version.as_str().is_none_or(str::is_empty) {
            return Err(ReceiptError::VerificationFailed(
                "posture agentVersion must be a non-empty string when present".to_owned(),
            ));
        }
    }
    Ok(())
}

/// Verifies a v1.1 [`SignedReceipt`] strictly (`verify_strict`, zero-float canonicalization,
/// domain separation, `kid` match, `policyVerdict=="ask"` coherence, and optional `prevHash`).
///
/// This proves the receipt is **internally consistent**: the signature is checked
/// against the public key *embedded in the receipt itself*, so anyone can mint a
/// receipt that passes with a key of their own. It does not prove who signed it.
/// Use [`verify_receipt_trusted`] wherever "valid" has to mean "issued by us".
///
/// # Errors
///
/// Returns [`ReceiptError`] if any check fails.
pub fn verify_receipt_strict(
    signed: &SignedReceipt,
    expected_prev_hash: Option<&str>,
) -> Result<(), ReceiptError> {
    let version = signed.receipt["v"].as_str();
    let domain = domain_for_version(version)?;
    if version == Some(RECEIPT_VERSION_V1_2) {
        let kind = signed.receipt["kind"].as_str();
        if !matches!(
            kind,
            Some(
                "decision"
                    | "observation"
                    | "audit_gap"
                    | "posture"
                    | "session_end"
                    | "verified_cook"
                    | "domain_attestation"
            )
        ) {
            return Err(ReceiptError::VerificationFailed(
                "invalid or missing v1.2 receipt kind".to_owned(),
            ));
        }
        if kind == Some("observation") {
            if signed.receipt["decidedBy"].as_str() != Some("agent") {
                return Err(ReceiptError::VerificationFailed(
                    "v1.2 observation receipt must have decidedBy=agent".to_owned(),
                ));
            }
            if signed.receipt["finalOutcome"]["outcome"].as_str() != Some("observed") {
                return Err(ReceiptError::VerificationFailed(
                    "v1.2 observation receipt must have finalOutcome.outcome=observed".to_owned(),
                ));
            }
        }
        if kind == Some("posture") {
            verify_posture_shape(&signed.receipt)?;
        }
    }
    if signed.alg != "Ed25519" || signed.receipt["alg"].as_str() != Some("Ed25519") {
        return Err(ReceiptError::VerificationFailed(
            "invalid receipt algorithm (expected Ed25519)".to_owned(),
        ));
    }
    if let Some(prev) = expected_prev_hash {
        if signed.receipt["prevHash"].as_str() != Some(prev) {
            return Err(ReceiptError::VerificationFailed(
                "prevHash chain mismatch".to_owned(),
            ));
        }
    }
    if signed.receipt["policyVerdict"].as_str() == Some("ask") {
        let by = signed.receipt["decidedBy"].as_str();
        if by != Some("human") && by != Some("protocol") {
            return Err(ReceiptError::VerificationFailed(
                "policyVerdict=ask must have decidedBy in {human, protocol}".to_owned(),
            ));
        }
    }

    let canon = canonical_strict(&signed.receipt)?;
    let expected_hash = sha256_hex(&canon);
    if expected_hash != signed.payload_sha256 {
        return Err(ReceiptError::VerificationFailed(
            "payload SHA-256 mismatch".to_owned(),
        ));
    }

    let pk_bytes = decode_hex(&signed.public_key_hex)?;
    let pk: [u8; 32] = pk_bytes
        .try_into()
        .map_err(|v: Vec<u8>| ReceiptError::InvalidLength {
            expected: 32,
            actual: v.len(),
        })?;
    let expected_kid = compute_kid(&pk);
    if signed.kid != expected_kid || signed.receipt["kid"].as_str() != Some(expected_kid.as_str()) {
        return Err(ReceiptError::VerificationFailed("kid mismatch".to_owned()));
    }

    let sig_bytes = decode_hex(&signed.signature_hex)?;
    let sig: [u8; 64] = sig_bytes
        .try_into()
        .map_err(|v: Vec<u8>| ReceiptError::InvalidLength {
            expected: 64,
            actual: v.len(),
        })?;

    let mut domain_bytes = Vec::with_capacity(domain.len() + canon.len());
    domain_bytes.extend_from_slice(domain);
    domain_bytes.extend_from_slice(&canon);

    verify_ed25519_signature(&pk, &domain_bytes, &sig)
}

/// Verifies one raw Ed25519 signature over `message` against `public_key`.
///
/// Uses `verify_strict` (canonical S and small-order key/public checks). This
/// is the primitive C2SP `tlog-cosignature` verification builds on: witnesses
/// sign the exact canonical checkpoint note bytes, so no receipt domain prefix
/// is added here.
///
/// # Errors
///
/// Returns [`ReceiptError::VerificationFailed`] when the key cannot be decoded
/// or the signature does not verify strictly.
pub fn verify_ed25519_signature(
    public_key: &[u8; 32],
    message: &[u8],
    signature: &[u8; 64],
) -> Result<(), ReceiptError> {
    let vk = VerifyingKey::from_bytes(public_key)
        .map_err(|err| ReceiptError::VerificationFailed(err.to_string()))?;
    let ed_sig = EdSignature::from_bytes(signature);
    vk.verify_strict(message, &ed_sig)
        .map_err(|_| ReceiptError::VerificationFailed("Ed25519 verify_strict failed".to_owned()))
}

/// Returns `true` when the public key embedded in `signed` is exactly `public_key`.
///
/// Says nothing about whether the signature is good; combine it with
/// [`verify_receipt_strict`], or call [`verify_receipt_trusted`].
#[must_use]
pub fn is_signed_by(signed: &SignedReceipt, public_key: &[u8; 32]) -> bool {
    decode_hex(&signed.public_key_hex).is_ok_and(|embedded| embedded.as_slice() == public_key)
}

/// Verifies `signed` like [`verify_receipt_strict`] and additionally requires it to
/// have been signed by `trusted_public_key`.
///
/// [`verify_receipt_strict`] only checks a receipt against the key it carries, so
/// it accepts a receipt forged with any key. This function closes that gap: the
/// embedded key must be the trusted one, and the strict checks then tie the
/// signature, the `kid` and the payload to it.
///
/// # Errors
///
/// Returns [`ReceiptError`] if the receipt carries a different key or if any check
/// of [`verify_receipt_strict`] fails.
pub fn verify_receipt_trusted(
    signed: &SignedReceipt,
    expected_prev_hash: Option<&str>,
    trusted_public_key: &[u8; 32],
) -> Result<(), ReceiptError> {
    if !is_signed_by(signed, trusted_public_key) {
        return Err(ReceiptError::VerificationFailed(
            "receipt is not signed by the trusted key".to_owned(),
        ));
    }
    verify_receipt_strict(signed, expected_prev_hash)
}

/// Boot Known-Answer Test (RFC 8032 §7.1 Tests 1-3) verifying the linked
/// Ed25519 cryptographic primitive before accepting traffic.
///
/// Each vector checks seed -> public key -> signature over an empty, 1-byte and
/// 2-byte message, then strict verification. The RFC 8032 test seeds are used
/// exclusively for this self-test and never for signing production receipts.
#[must_use]
pub fn ed25519_kat() -> bool {
    /// One RFC 8032 §7.1 vector: seed, public key, message, signature.
    type KatVector = ([u8; 32], [u8; 32], &'static [u8], [u8; 64]);
    const VECTORS: [KatVector; 3] = [
        // -----TEST 1
        (
            [
                0x9d, 0x61, 0xb1, 0x9d, 0xef, 0xfd, 0x5a, 0x60, 0xba, 0x84, 0x4a, 0xf4, 0x92, 0xec,
                0x2c, 0xc4, 0x44, 0x49, 0xc5, 0x69, 0x7b, 0x32, 0x69, 0x19, 0x70, 0x3b, 0xac, 0x03,
                0x1c, 0xae, 0x7f, 0x60,
            ],
            [
                0xd7, 0x5a, 0x98, 0x01, 0x82, 0xb1, 0x0a, 0xb7, 0xd5, 0x4b, 0xfe, 0xd3, 0xc9, 0x64,
                0x07, 0x3a, 0x0e, 0xe1, 0x72, 0xf3, 0xda, 0xa6, 0x23, 0x25, 0xaf, 0x02, 0x1a, 0x68,
                0xf7, 0x07, 0x51, 0x1a,
            ],
            b"",
            [
                0xe5, 0x56, 0x43, 0x00, 0xc3, 0x60, 0xac, 0x72, 0x90, 0x86, 0xe2, 0xcc, 0x80, 0x6e,
                0x82, 0x8a, 0x84, 0x87, 0x7f, 0x1e, 0xb8, 0xe5, 0xd9, 0x74, 0xd8, 0x73, 0xe0, 0x65,
                0x22, 0x49, 0x01, 0x55, 0x5f, 0xb8, 0x82, 0x15, 0x90, 0xa3, 0x3b, 0xac, 0xc6, 0x1e,
                0x39, 0x70, 0x1c, 0xf9, 0xb4, 0x6b, 0xd2, 0x5b, 0xf5, 0xf0, 0x59, 0x5b, 0xbe, 0x24,
                0x65, 0x51, 0x41, 0x43, 0x8e, 0x7a, 0x10, 0x0b,
            ],
        ),
        // -----TEST 2
        (
            [
                0x4c, 0xcd, 0x08, 0x9b, 0x28, 0xff, 0x96, 0xda, 0x9d, 0xb6, 0xc3, 0x46, 0xec, 0x11,
                0x4e, 0x0f, 0x5b, 0x8a, 0x31, 0x9f, 0x35, 0xab, 0xa6, 0x24, 0xda, 0x8c, 0xf6, 0xed,
                0x4f, 0xb8, 0xa6, 0xfb,
            ],
            [
                0x3d, 0x40, 0x17, 0xc3, 0xe8, 0x43, 0x89, 0x5a, 0x92, 0xb7, 0x0a, 0xa7, 0x4d, 0x1b,
                0x7e, 0xbc, 0x9c, 0x98, 0x2c, 0xcf, 0x2e, 0xc4, 0x96, 0x8c, 0xc0, 0xcd, 0x55, 0xf1,
                0x2a, 0xf4, 0x66, 0x0c,
            ],
            &[0x72],
            [
                0x92, 0xa0, 0x09, 0xa9, 0xf0, 0xd4, 0xca, 0xb8, 0x72, 0x0e, 0x82, 0x0b, 0x5f, 0x64,
                0x25, 0x40, 0xa2, 0xb2, 0x7b, 0x54, 0x16, 0x50, 0x3f, 0x8f, 0xb3, 0x76, 0x22, 0x23,
                0xeb, 0xdb, 0x69, 0xda, 0x08, 0x5a, 0xc1, 0xe4, 0x3e, 0x15, 0x99, 0x6e, 0x45, 0x8f,
                0x36, 0x13, 0xd0, 0xf1, 0x1d, 0x8c, 0x38, 0x7b, 0x2e, 0xae, 0xb4, 0x30, 0x2a, 0xee,
                0xb0, 0x0d, 0x29, 0x16, 0x12, 0xbb, 0x0c, 0x00,
            ],
        ),
        // -----TEST 3
        (
            [
                0xc5, 0xaa, 0x8d, 0xf4, 0x3f, 0x9f, 0x83, 0x7b, 0xed, 0xb7, 0x44, 0x2f, 0x31, 0xdc,
                0xb7, 0xb1, 0x66, 0xd3, 0x85, 0x35, 0x07, 0x6f, 0x09, 0x4b, 0x85, 0xce, 0x3a, 0x2e,
                0x0b, 0x44, 0x58, 0xf7,
            ],
            [
                0xfc, 0x51, 0xcd, 0x8e, 0x62, 0x18, 0xa1, 0xa3, 0x8d, 0xa4, 0x7e, 0xd0, 0x02, 0x30,
                0xf0, 0x58, 0x08, 0x16, 0xed, 0x13, 0xba, 0x33, 0x03, 0xac, 0x5d, 0xeb, 0x91, 0x15,
                0x48, 0x90, 0x80, 0x25,
            ],
            &[0xaf, 0x82],
            [
                0x62, 0x91, 0xd6, 0x57, 0xde, 0xec, 0x24, 0x02, 0x48, 0x27, 0xe6, 0x9c, 0x3a, 0xbe,
                0x01, 0xa3, 0x0c, 0xe5, 0x48, 0xa2, 0x84, 0x74, 0x3a, 0x44, 0x5e, 0x36, 0x80, 0xd7,
                0xdb, 0x5a, 0xc3, 0xac, 0x18, 0xff, 0x9b, 0x53, 0x8d, 0x16, 0xf2, 0x90, 0xae, 0x67,
                0xf7, 0x60, 0x98, 0x4d, 0xc6, 0x59, 0x4a, 0x7c, 0x15, 0xe9, 0x71, 0x6e, 0xd2, 0x8d,
                0xc0, 0x27, 0xbe, 0xce, 0xea, 0x1e, 0xc4, 0x0a,
            ],
        ),
    ];

    for (seed, expected_public, message, expected_signature) in VECTORS {
        let signing_key = SigningKey::from_bytes(&seed);
        let verifying_key = signing_key.verifying_key();
        if verifying_key.to_bytes() != expected_public {
            return false;
        }
        let signature = signing_key.sign(message);
        if signature.to_bytes() != expected_signature {
            return false;
        }
        if verifying_key.verify_strict(message, &signature).is_err() {
            return false;
        }
    }
    true
}

/// Appends `line` and a newline to the JSON-lines file at `path`, creating the file
/// and its parent directories, and returns only once the data has reached the disk.
///
/// The line goes out in a single `write`, so concurrent appenders (several proxies
/// sharing one log) cannot interleave inside a line. If the file does not end with
/// a newline (a crash or a full disk left a torn line behind), an incomplete
/// fragment is moved to `<path>.torn` and cut off, so it can never end up in the
/// middle of the log; a complete record that only lacks its newline is kept.
/// Writers serialize on `<path>.lock`, so the repair never cuts a line another
/// writer is still producing.
///
/// # Errors
///
/// Returns the underlying I/O error if the directory, the file or the flush fails.
pub fn append_line_durably(path: &Path, line: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    // A sidecar, not the log itself: Windows locks are mandatory and would
    // block readers of the log. Released when the handle is dropped.
    let lock = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(sidecar(path, ".lock"))?;
    lock.lock()?;
    let mut file = OpenOptions::new()
        .create(true)
        .read(true)
        .append(true)
        .open(path)?;

    let mut buf = Vec::with_capacity(line.len() + 2);
    if file.metadata()?.len() > 0 {
        file.seek(SeekFrom::End(-1))?;
        let mut last = [0u8; 1];
        file.read_exact(&mut last)?;
        if last[0] != b'\n' && !cut_torn_tail(path, &mut file)? {
            buf.push(b'\n');
        }
    }
    buf.extend_from_slice(line);
    buf.push(b'\n');

    file.write_all(&buf)?;
    file.sync_data()
}

fn sidecar(path: &Path, suffix: &str) -> std::path::PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

/// Whether `line`, read from the log with its terminator, is the fragment of an
/// interrupted write: not newline-terminated and not a complete JSON value.
#[must_use]
pub fn is_torn_tail(line: &[u8]) -> bool {
    !line.ends_with(b"\n") && serde_json::from_slice::<serde_json::Value>(line).is_err()
}

/// Cuts an incomplete last line, keeping a copy in `<path>.torn`. Returns `false`
/// when the last line is a complete record. The caller holds the log lock.
fn cut_torn_tail(path: &Path, file: &mut fs::File) -> std::io::Result<bool> {
    let mut start = file.metadata()?.len();
    let mut chunk = [0u8; 4096];
    let mut tail = Vec::new();
    while start > 0 {
        let step = start.min(chunk.len() as u64);
        start -= step;
        file.seek(SeekFrom::Start(start))?;
        let part = &mut chunk[..step as usize];
        file.read_exact(part)?;
        let newline = part.iter().rposition(|&b| b == b'\n');
        let from = newline.map_or(0, |i| i + 1);
        tail.splice(0..0, part[from..].iter().copied());
        if newline.is_some() {
            start += from as u64;
            break;
        }
    }
    if !is_torn_tail(&tail) {
        return Ok(false);
    }
    let mut kept = OpenOptions::new()
        .create(true)
        .append(true)
        .open(sidecar(path, ".torn"))?;
    kept.write_all(&tail)?;
    kept.write_all(b"\n")?;
    kept.sync_data()?;
    // An append-only handle cannot truncate on Windows.
    let writer = OpenOptions::new().write(true).open(path)?;
    writer.set_len(start)?;
    writer.sync_data()?;
    Ok(true)
}

/// Calls `visit(line_number, text)` for every non-blank line of the JSON-lines file at
/// `path` (1-based numbers). A missing file has no lines. Bytes that are not valid UTF-8
/// (a write torn inside a multi-byte character) are replaced, so such a fragment is
/// handed over as text that simply is not a receipt, instead of failing the whole read.
fn for_each_line<F>(path: &Path, mut visit: F) -> Result<(), ReceiptError>
where
    F: FnMut(usize, &str) -> Result<(), ReceiptError>,
{
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(err) => return Err(err.into()),
    };
    let mut reader = BufReader::new(file);
    let mut raw = Vec::new();
    let mut line_no = 0usize;
    loop {
        raw.clear();
        if reader.read_until(b'\n', &mut raw)? == 0 {
            return Ok(());
        }
        line_no += 1;
        let text = String::from_utf8_lossy(&raw);
        let text = text.trim();
        if !text.is_empty() {
            visit(line_no, text)?;
        }
    }
}

/// What [`ReceiptStore::recover_chains`] found in the receipt log.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChainRecovery {
    /// Next `(seq, prevHash)` for every `sessionId` that has receipts.
    pub chains: BTreeMap<String, (u64, String)>,
    /// Predecessor link built from the recovered terminal state of each session.
    /// The restore path attaches this to the first receipt emitted after a respawn.
    pub predecessors: BTreeMap<String, PredecessorRef>,
    /// 1-based numbers of the lines that were ignored because they are not receipts
    /// at all (typically a write torn by a crash or a full disk).
    pub skipped_lines: Vec<usize>,
}

/// Append-only JSONL store for signed ACP receipts.
#[derive(Debug, Clone)]
pub struct ReceiptStore {
    path: PathBuf,
}

impl ReceiptStore {
    /// Creates a new receipt store backed by `path`.
    #[must_use]
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Returns the underlying JSONL file path.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Appends a signed receipt as a single JSON line and flushes it to disk
    /// (see [`append_line_durably`]).
    ///
    /// # Errors
    ///
    /// Returns [`ReceiptError`] if creating parent directories, serializing, or writing fails.
    pub fn append(&self, receipt: &SignedReceipt) -> Result<(), ReceiptError> {
        let line = serde_json::to_string(receipt)?;
        append_line_durably(&self.path, line.as_bytes())?;
        Ok(())
    }

    /// Reads up to `limit` most recent receipts (newest first).
    ///
    /// Lines that are not receipts (a torn write) are skipped; use
    /// [`Self::recover_chains`] to find out about them.
    ///
    /// # Errors
    ///
    /// Returns [`ReceiptError`] if reading fails.
    pub fn read_recent(&self, limit: usize) -> Result<Vec<SignedReceipt>, ReceiptError> {
        let mut items = Vec::new();
        for_each_line(&self.path, |_, line| {
            if let Ok(signed) = serde_json::from_str::<SignedReceipt>(line) {
                items.push(signed);
            }
            Ok(())
        })?;
        items.reverse();
        items.truncate(limit);
        Ok(items)
    }

    /// Scans the JSONL store, validates `prevHash` links per `sessionId`, and
    /// recovers the next `(seq, prevHash)` per `sessionId` so receipt chains
    /// remain unbroken across process restarts.
    ///
    /// Lines that are not receipts at all (a write torn by a crash or a full disk)
    /// never joined a chain, so they are skipped and reported in
    /// [`ChainRecovery::skipped_lines`]. A line that *is* a receipt but fails
    /// verification (bad signature, a `prevHash` that does not continue its
    /// session's chain, a deleted receipt) is never skipped: continuing from it
    /// would silently fork the audit trail.
    ///
    /// # Errors
    ///
    /// Returns [`ReceiptError`] if reading fails or any receipt in the log is invalid.
    pub fn recover_chains(&self) -> Result<ChainRecovery, ReceiptError> {
        let mut recovery = ChainRecovery::default();
        let mut next_seq: BTreeMap<String, u64> = BTreeMap::new();
        for_each_line(&self.path, |line_no, line| {
            let Ok(signed) = serde_json::from_str::<SignedReceipt>(line) else {
                recovery.skipped_lines.push(line_no);
                return Ok(());
            };

            let sid = signed.receipt["sessionId"].as_str().unwrap_or("");
            let expected_prev = recovery
                .chains
                .get(sid)
                .map_or(GENESIS_PREV_HASH, |(_, h)| h.as_str());
            verify_receipt_strict(&signed, Some(expected_prev))?;

            let expected_seq = next_seq.get(sid).copied().unwrap_or(0);
            if let Some(seq) = signed.receipt["seq"].as_u64() {
                if seq != expected_seq {
                    return Err(ReceiptError::ChainFork(format!(
                        "session {sid} receipt seq {seq} does not continue at {expected_seq}"
                    )));
                }
                if let Some(predecessor) = PredecessorRef::from_receipt(&signed.receipt) {
                    if !predecessor.matches_chain(sid, expected_seq, expected_prev) {
                        return Err(ReceiptError::ChainFork(format!(
                            "session {sid} predecessorRef does not match recovered chain state"
                        )));
                    }
                }
                next_seq.insert(sid.to_owned(), seq.saturating_add(1));
                recovery.chains.insert(
                    sid.to_owned(),
                    (seq.saturating_add(1), signed.payload_sha256),
                );
            }
            Ok(())
        })?;
        recovery.predecessors = recovery
            .chains
            .iter()
            .map(|(sid, (next, terminal_hash))| {
                (
                    sid.clone(),
                    PredecessorRef {
                        session_id: sid.clone(),
                        last_seq: next.saturating_sub(1),
                        terminal_hash: terminal_hash.clone(),
                    },
                )
            })
            .collect();
        Ok(recovery)
    }

    /// Like [`Self::recover_chains`], keeping only the recovered chains.
    ///
    /// # Errors
    ///
    /// Returns [`ReceiptError`] under the same conditions as [`Self::recover_chains`].
    pub fn load_last_chains(&self) -> Result<BTreeMap<String, (u64, String)>, ReceiptError> {
        Ok(self.recover_chains()?.chains)
    }

    /// Recovers the chains and verifies the log against an externally anchored
    /// [`Checkpoint`] (see [`crate::spi::Anchor`]).
    ///
    /// The anchor commits to the RFC 9162 Merkle root of the receipt lines (in
    /// file order, leaf = `SHA-256(0x00 || canonical_strict(line))`). A holder
    /// of the signing key can rewrite and re-sign the whole log, but cannot
    /// make the rewritten prefix match a checkpoint that was already
    /// published: that mismatch is reported as [`ReceiptError::ChainFork`].
    /// Extending the log past the anchored size is fine, and a log shorter
    /// than the anchored size is a truncation.
    ///
    /// # Errors
    ///
    /// Returns [`ReceiptError`] under the same conditions as
    /// [`Self::recover_chains`], and [`ReceiptError::ChainFork`] if the log has
    /// skipped lines (its leaf sequence is then unknowable), is shorter than
    /// the checkpoint, or does not match the anchored root.
    pub fn recover_chains_anchored(
        &self,
        anchored: &Checkpoint,
    ) -> Result<ChainRecovery, ReceiptError> {
        let recovery = self.recover_chains()?;
        if !recovery.skipped_lines.is_empty() {
            return Err(ReceiptError::ChainFork(format!(
                "cannot verify the anchored checkpoint: {} torn line(s) in the log",
                recovery.skipped_lines.len()
            )));
        }

        let mut leaves = Vec::new();
        for_each_line(&self.path, |_, line| {
            let signed: SignedReceipt = serde_json::from_str(line)?;
            let record = serde_json::to_value(&signed)?;
            leaves.push(leaf_hash(&record)?);
            Ok(())
        })?;

        let size = u64::try_from(leaves.len()).unwrap_or(u64::MAX);
        if size < anchored.tree_size {
            return Err(ReceiptError::ChainFork(format!(
                "log has {size} receipt(s) but the anchored checkpoint commits to {}: \
                 truncation or rewrite",
                anchored.tree_size
            )));
        }
        let prefix_len = usize::try_from(anchored.tree_size).map_err(|_| {
            ReceiptError::ChainFork("anchored checkpoint size exceeds addressable memory".into())
        })?;
        let prefix_root = merkle_root(&leaves[..prefix_len]);
        if prefix_root != anchored.root {
            return Err(ReceiptError::ChainFork(
                "log does not match the anchored checkpoint: the log was rewritten".to_owned(),
            ));
        }
        Ok(recovery)
    }
}

/// Validates predecessor references presented at the restore boundary against the
/// currently recovered chain state.
///
/// Every session that carries prior chain state must present a matching
/// [`PredecessorRef`]. A missing reference means the respawn would silently
/// restart at `seq == 0`; a mismatched reference means the chain would be
/// bifurcated. Both fail closed with [`ReceiptError::ChainFork`].
///
/// # Errors
///
/// Returns [`ReceiptError::ChainFork`] when a reference is missing, names the
/// wrong session, or disagrees with the recovered `lastSeq`/`terminalHash`.
pub fn validate_restore_predecessors(
    recovered: &BTreeMap<String, (u64, String)>,
    presented: &BTreeMap<String, PredecessorRef>,
) -> Result<(), ReceiptError> {
    for (sid, (next_seq, terminal_hash)) in recovered {
        let Some(reference) = presented.get(sid) else {
            return Err(ReceiptError::ChainFork(format!(
                "missing predecessorRef for respawned session {sid}"
            )));
        };
        if !reference.matches_chain(sid, *next_seq, terminal_hash) {
            return Err(ReceiptError::ChainFork(format!(
                "predecessorRef for session {sid} does not match recovered chain state"
            )));
        }
    }
    for sid in presented.keys() {
        if !recovered.contains_key(sid) {
            return Err(ReceiptError::ChainFork(format!(
                "predecessorRef for session {sid} has no recovered chain"
            )));
        }
    }
    Ok(())
}

/// Encodes `bytes` as lowercase hexadecimal.
#[must_use]
pub fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

/// Decodes a hexadecimal string into raw bytes.
///
/// # Errors
///
/// Returns [`ReceiptError::InvalidHex`] if the length is odd or any character is non-hex.
pub fn decode_hex(s: &str) -> Result<Vec<u8>, ReceiptError> {
    if !s.len().is_multiple_of(2) {
        return Err(ReceiptError::InvalidHex("odd hex string length".to_owned()));
    }
    let mut out = Vec::with_capacity(s.len() / 2);
    for chunk in s.as_bytes().as_chunks::<2>().0 {
        let hi = hex_nibble(chunk[0])?;
        let lo = hex_nibble(chunk[1])?;
        out.push((hi << 4) | lo);
    }
    Ok(out)
}

fn hex_nibble(b: u8) -> Result<u8, ReceiptError> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(ReceiptError::InvalidHex(format!(
            "invalid hex byte 0x{b:02x}"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn legacy_input() -> PostureBuildInput<'static> {
        PostureBuildInput {
            ts: "2026-12-15T00:00:00Z",
            kid: "0123456789abcdef",
            session_id: "sess",
            seq: 0,
            prev_hash: GENESIS_PREV_HASH,
            e_tier: 1,
            i_tier: 0,
            a_tier: 1,
            k_tier: 1,
            platform: "linux-x86_64",
            degraded: false,
            host_is_nested: None,
            probe_evidence: None,
        }
    }

    #[test]
    fn receipt_kind_codes_are_a_permanent_contract() {
        // A code is never reused or renumbered: a retired kind keeps its code.
        for (kind, code) in [
            (ReceiptKind::Decision, 1),
            (ReceiptKind::Observation, 2),
            (ReceiptKind::AuditGap, 3),
            (ReceiptKind::Posture, 4),
            (ReceiptKind::SessionEnd, 5),
            (ReceiptKind::VerifiedCook, 6),
            (ReceiptKind::DomainAttestation, 7),
            (ReceiptKind::InventoryEntry, 8),
            (ReceiptKind::ProtocolEvent, 9),
            (ReceiptKind::HumanOversight, 10),
            (ReceiptKind::TestReport, 11),
            (ReceiptKind::ChangeEnvelope, 12),
            (ReceiptKind::RetentionSeal, 13),
        ] {
            assert_eq!(kind.code(), code, "{kind:?}");
            assert_eq!(ReceiptKind::from_code(code), Ok(kind));
        }
        let map = evidence_plane_default_map();
        assert!(compliance_verify(ReceiptKind::InventoryEntry, &map).is_ok());
        assert!(compliance_verify(ReceiptKind::ProtocolEvent, &map).is_ok());
        assert!(compliance_verify(ReceiptKind::HumanOversight, &map).is_ok());
        assert!(compliance_verify(ReceiptKind::TestReport, &map).is_ok());
        assert!(compliance_verify(ReceiptKind::ChangeEnvelope, &map).is_ok());
        assert!(compliance_verify(ReceiptKind::RetentionSeal, &map).is_ok());
        assert!(
            ReceiptKind::from_code(99).is_err(),
            "an unknown code is a typed reject"
        );
    }

    #[test]
    fn build_posture_omits_agent_version_for_legacy_input() {
        let receipt = build_posture(&legacy_input());
        assert!(receipt.get("agentVersion").is_none());
    }

    #[test]
    fn build_posture_includes_agent_version_from_production_source() {
        let receipt = build_posture(&PostureWithAgentVersion {
            base: legacy_input(),
            agent_version: "nexus-sentinel/0.1.0",
        });
        assert_eq!(receipt["agentVersion"], "nexus-sentinel/0.1.0");
        assert_eq!(receipt["kind"], "posture");
        assert_eq!(receipt["v"], RECEIPT_VERSION_V1_2);
    }
}
