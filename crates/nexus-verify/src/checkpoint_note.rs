//! Offline C2SP-compatible checkpoint note and witness quorum verification (F5/D2).
//!
//! BLUEPRINT v3.0 §2 replaces a custom witness protocol with C2SP
//! `tlog-checkpoint` / `tlog-cosignature`, and §8 requires a 2-of-3 witness
//! quorum verifiable offline (no witness call, no operator state).
//!
//! # D2 note format (the canonical format)
//!
//! The canonical body is three newline-terminated lines:
//!
//! ```text
//! nexus-zt.log/<opaque-log-id>\n
//! <tree_size>\n
//! <base64(32-byte root)>\n
//! ```
//!
//! The origin is opaque and stable: `nexus-zt.log/` followed by a lowercase hex
//! id that does not reveal the tenant/client name. [`opaque_log_id`] derives
//! such an id deterministically from a public log name, and
//! [`NoteBody::new_opaque_from_log`] uses it. A hand-written id must be hex and
//! 16..=64 characters long (`validate_opaque_log_id`).
//!
//! A blank line separates the body from the signature lines. Every signature
//! line starts with U+2014 EM DASH + space (`— `), never `-- `:
//!
//! ```text
//! — <origin> <base64(id_clave[4] ‖ firma[64])>
//! — <witness_id> <base64(id_clave[4] ‖ hora[8] ‖ firma[64])>
//! ```
//!
//! * The log signature (type `0x01`) is Ed25519 over the body text with its
//!   trailing newline. Its payload is `key_id[4] ‖ signature[64]`.
//! * An Ed25519 cosignature (type `0x04`) signs
//!   `cosignature/v1\ntime <seconds>\n` plus the canonical body text. Its
//!   payload is `key_id[4] ‖ timestamp[8] BE ‖ signature[64]`.
//! * An ML-DSA-44 cosignature (type `0x06`) uses its own structure:
//!   `key_id[4] ‖ timestamp[8] BE ‖ signature[2420]`. The 1312-byte public key
//!   is not in the note; the verifier's witness directory supplies it.
//!
//! The key id is `SHA-256(name ‖ 0x0A ‖ type ‖ public_key)[:4]`, where `name`
//! is the origin for the log line and the witness id for a cosignature.
//!
//! # Legacy reader (`nexus-zt.tlog/v1/`)
//!
//! Notes published before D2 use the old origin and `-- ` signature lines with
//! a bare 64-byte Ed25519 cosignature over the body. The parser still accepts
//! them and [`CheckpointNote::is_legacy`] reports the fact. Such a note may
//! carry valid signatures, but it is **not WITNESSED**: a legacy verdict is
//! capped at `COHERENT`, never `ISSUER_TRUSTED`/`WITNESSED`. See
//! [`QuorumFailure::LegacyNotWitnessed`] for the additive check.
//!
//! This module is pure: no clock, no filesystem, no network, no unsafe code.
//! The `time` in a cosignature is a caller-provided value (or a trait), never a
//! clock read inside this crate.

use std::collections::{BTreeMap, BTreeSet};

use nexus_acp::receipt::{
    canonical_strict, compute_kid, decode_hex, encode_hex, sha256_hex, verify_ed25519_signature,
    SignedReceipt, RECEIPT_DOMAIN_V1_2, RECEIPT_VERSION_V1_2,
};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::bundle::Bundle;
use crate::verdict::{CheckResult, Verdict, VerifyCode};

/// Origin prefix of a D2 note: opaque log id, no client name.
pub const LOG_ORIGIN_PREFIX: &str = "nexus-zt.log/";
/// Origin prefix of the pre-D2 legacy note format (reader only).
pub const LEGACY_ORIGIN_PREFIX: &str = "nexus-zt.tlog/v1/";
/// Legacy origin prefix, kept for readers of old notes and old callers.
///
/// New notes must use [`LOG_ORIGIN_PREFIX`]. This alias is the legacy prefix.
pub const ORIGIN_PREFIX: &str = LEGACY_ORIGIN_PREFIX;
/// Domain string prepended to a cosignature message (C2SP `tlog-cosignature`).
pub const COSIGNATURE_DOMAIN: &str = "cosignature/v1";
/// Version of the D2 note format.
pub const NOTE_VERSION: u32 = 2;
/// Default witness quorum required by BLUEPRINT v3.0 §8 (2 of 3).
pub const DEFAULT_QUORUM: usize = 2;
/// Check id of the appended offline witness-quorum check.
pub const CHECK_WITNESS_QUORUM: &str = "witness_quorum";
/// Domain separation salt for [`opaque_log_id`].
const OPAQUE_LOG_ID_SALT: &[u8] = b"nexus-zt.opaque-log-id\0";

/// Signature type carried in a note line (C2SP `tlog-checkpoint` type byte).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum SignatureType {
    /// Log signature over the body text with its trailing newline.
    Log = 0x01,
    /// Ed25519 cosignature over `cosignature/v1\ntime <t>\n` + body.
    Ed25519Cosignature = 0x04,
    /// ML-DSA-44 cosignature (own structure).
    MlDsa44Cosignature = 0x06,
}

impl SignatureType {
    /// The raw type byte.
    #[must_use]
    pub const fn code(self) -> u8 {
        self as u8
    }

    /// Looks a type up by its raw byte.
    #[must_use]
    pub const fn from_code(code: u8) -> Option<Self> {
        match code {
            0x01 => Some(Self::Log),
            0x04 => Some(Self::Ed25519Cosignature),
            0x06 => Some(Self::MlDsa44Cosignature),
            _ => None,
        }
    }

    /// Human-readable algorithm name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Log => "Ed25519-log",
            Self::Ed25519Cosignature => "Ed25519-cosignature",
            Self::MlDsa44Cosignature => "ML-DSA-44-cosignature",
        }
    }
}

/// `SHA-256(name ‖ 0x0A ‖ type ‖ public_key)[:4]`.
///
/// This is the `id_clave` embedded in every note line. The public key is the
/// 32-byte Ed25519 key or the 1312-byte ML-DSA-44 key, matching `type`.
#[must_use]
pub fn key_id(name: &str, signature_type: SignatureType, public_key: &[u8]) -> [u8; 4] {
    let mut hasher = Sha256::new();
    hasher.update(name.as_bytes());
    hasher.update([0x0A]);
    hasher.update([signature_type.code()]);
    hasher.update(public_key);
    let digest = hasher.finalize();
    let mut id = [0u8; 4];
    id.copy_from_slice(&digest[..4]);
    id
}

/// Derives the opaque log id for a public log name: the first 16 bytes of
/// `SHA-256(salt ‖ log_id)`, hex-encoded (32 characters).
///
/// The id is deterministic and stable for a log, and cannot reveal the log
/// name. It is not a secret: it only hides the mapping from the origin.
#[must_use]
pub fn opaque_log_id(log_id: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(OPAQUE_LOG_ID_SALT);
    hasher.update(log_id.as_bytes());
    encode_hex(&hasher.finalize()[..16])
}

/// Validates an opaque log id: lowercase-or-uppercase hex, 16..=64 chars.
///
/// The hex-only alphabet cannot contain a tenant/client name, which is the D2
/// requirement for the origin.
///
/// # Errors
///
/// Returns [`NoteError::Malformed`] when the id is empty, non-hex, or too short
/// or too long.
pub fn validate_opaque_log_id(log_id: &str) -> Result<(), NoteError> {
    if !(16..=64).contains(&log_id.len()) || !log_id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(NoteError::Malformed(
            "opaque log id must be 16..=64 hex characters and not reveal the client name"
                .to_owned(),
        ));
    }
    Ok(())
}

/// Why a note, directory or cosignature set was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuorumFailure {
    /// The note body, a signature line, or a key is malformed.
    Malformed,
    /// Two directory entries share a witness id, operator id or public key.
    DirectoryInvalid,
    /// A signature names a witness not present in the directory (ignored, not a
    /// hard failure; see [`verify_cosignatures`]).
    UnknownWitness,
    /// A signature does not verify over its canonical message, or its embedded
    /// key id does not match the key.
    InvalidSignature,
    /// Fewer than `min_quorum` distinct operators cosigned the same body.
    InsufficientQuorum,
    /// Valid cosignatures disagree on the root for the same origin and size.
    SplitView,
    /// The note's size or root differs from the checkpoint being verified.
    CheckpointMismatch,
    /// The note uses the pre-D2 legacy origin and therefore is not WITNESSED.
    LegacyNotWitnessed,
    /// An ML-DSA-44 cosignature was presented without an ML-DSA-44 verifier or
    /// without the witness's 1312-byte public key in the directory.
    MlDsa44Unavailable,
    /// The log checkpoint signature was required by policy but missing from
    /// the note (G2).
    MissingLogSignature,
}

impl QuorumFailure {
    /// Stable snake_case label.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Malformed => "malformed",
            Self::DirectoryInvalid => "directory_invalid",
            Self::UnknownWitness => "unknown_witness",
            Self::InvalidSignature => "invalid_signature",
            Self::InsufficientQuorum => "insufficient_quorum",
            Self::SplitView => "split_view",
            Self::CheckpointMismatch => "checkpoint_mismatch",
            Self::LegacyNotWitnessed => "legacy_not_witnessed",
            Self::MlDsa44Unavailable => "mldsa44_unavailable",
            Self::MissingLogSignature => "missing_log_signature",
        }
    }
}

/// Why a note or directory could not be parsed or used.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum NoteError {
    /// The note text is not a valid D2 or legacy checkpoint note.
    #[error("checkpoint note is malformed: {0}")]
    Malformed(String),
    /// The witness directory is not valid (duplicate identity or key).
    #[error("witness directory is invalid: {0}")]
    DirectoryInvalid(String),
    /// Hex, base64 or key/signature decoding failed.
    #[error("checkpoint note crypto is invalid: {0}")]
    Crypto(String),
}

/// Strict standard base64 encoding (RFC 4648, with `=` padding), no new deps.
pub fn b64_encode(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = (chunk[0] as u32) << 16
            | (chunk.get(1).copied().unwrap_or(0) as u32) << 8
            | chunk.get(2).copied().unwrap_or(0) as u32;
        out.push(ALPHABET[((n >> 18) & 0x3f) as usize] as char);
        out.push(ALPHABET[((n >> 12) & 0x3f) as usize] as char);
        out.push(if chunk.len() > 1 {
            ALPHABET[((n >> 6) & 0x3f) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            ALPHABET[(n & 0x3f) as usize] as char
        } else {
            '='
        });
    }
    out
}

/// Strict standard base64 decoding: rejects non-canonical padding and bits.
pub fn b64_decode(text: &str) -> Result<Vec<u8>, String> {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let bytes = text.as_bytes();
    if !bytes.len().is_multiple_of(4) || text.is_empty() {
        return Err("length is not a multiple of 4".to_owned());
    }
    let mut out = Vec::with_capacity(bytes.len() / 4 * 3);
    let last = bytes.len() / 4 - 1;
    for (index, chunk) in bytes.as_chunks::<4>().0.iter().enumerate() {
        let mut values = [0u8; 4];
        for (position, byte) in chunk.iter().enumerate() {
            match ALPHABET.iter().position(|candidate| candidate == byte) {
                Some(value) => values[position] = value as u8,
                None if *byte == b'=' && index == last && position >= 2 => values[position] = 0,
                None => return Err(format!("invalid character at offset {}", index * 4)),
            }
        }
        let pad = chunk[2..].iter().filter(|byte| **byte == b'=').count();
        if pad > 0 && index != last {
            return Err("padding before the end".to_owned());
        }
        if chunk[0] == b'=' || chunk[1] == b'=' || pad == 1 && chunk[3] != b'=' {
            return Err("misplaced padding".to_owned());
        }
        let n = (values[0] as u32) << 18
            | (values[1] as u32) << 12
            | (values[2] as u32) << 6
            | values[3] as u32;
        let unused_mask = match pad {
            0 => 0,
            1 => 0x3,
            2 => 0xf,
            _ => return Err("too much padding".to_owned()),
        };
        if n & unused_mask != 0 {
            return Err("non-canonical padding bits".to_owned());
        }
        out.push((n >> 16) as u8);
        if pad < 2 {
            out.push((n >> 8) as u8);
        }
        if pad == 0 {
            out.push(n as u8);
        }
    }
    Ok(out)
}

/// The unsigned canonical body of a checkpoint note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteBody {
    /// `nexus-zt.log/<opaque-id>` for D2, or the legacy `nexus-zt.tlog/v1/...`.
    pub origin: String,
    /// Opaque D2 log id, or the legacy log id.
    pub log_id: String,
    /// Number of leaves in the Merkle tree.
    pub tree_size: u64,
    /// RFC 9162 Merkle root.
    pub root: [u8; 32],
}

impl NoteBody {
    /// Builds a D2 body from an already-opaque log id, rejecting unsafe ids.
    ///
    /// # Errors
    ///
    /// Returns [`NoteError::Malformed`] when `log_id` is not a valid opaque hex
    /// id (see [`validate_opaque_log_id`]).
    pub fn new_opaque(log_id: &str, tree_size: u64, root: [u8; 32]) -> Result<Self, NoteError> {
        validate_opaque_log_id(log_id)?;
        let origin = format!("{LOG_ORIGIN_PREFIX}{log_id}");
        Ok(Self {
            origin,
            log_id: log_id.to_owned(),
            tree_size,
            root,
        })
    }

    /// Builds a D2 body, deriving the opaque log id from `log_id` with
    /// [`opaque_log_id`]. The origin never contains `log_id` itself.
    ///
    /// # Errors
    ///
    /// Returns [`NoteError::Malformed`] only if the derived id is invalid (it
    /// always is valid for non-empty input, but the call is total).
    pub fn new_opaque_from_log(
        log_id: &str,
        tree_size: u64,
        root: [u8; 32],
    ) -> Result<Self, NoteError> {
        if log_id.is_empty() {
            return Err(NoteError::Malformed(
                "log id must be non-empty to derive an opaque origin".to_owned(),
            ));
        }
        Self::new_opaque(&opaque_log_id(log_id), tree_size, root)
    }

    /// Builds a legacy `nexus-zt.tlog/v1/<log_id>` body (reader/compat only).
    ///
    /// # Errors
    ///
    /// Returns [`NoteError::Malformed`] when `log_id` is empty or contains
    /// whitespace or control characters.
    pub fn new_legacy(log_id: &str, tree_size: u64, root: [u8; 32]) -> Result<Self, NoteError> {
        if log_id.is_empty()
            || !log_id
                .bytes()
                .all(|b| b.is_ascii_graphic() && b != b' ' && b != b'\n' && b != b'\r')
        {
            return Err(NoteError::Malformed(
                "legacy log_id must be non-empty ASCII without whitespace or control characters"
                    .to_owned(),
            ));
        }
        let origin = format!("{LEGACY_ORIGIN_PREFIX}{log_id}");
        Ok(Self {
            origin,
            log_id: log_id.to_owned(),
            tree_size,
            root,
        })
    }

    /// True when this body uses the pre-D2 legacy origin.
    #[must_use]
    pub fn is_legacy(&self) -> bool {
        self.origin.starts_with(LEGACY_ORIGIN_PREFIX)
    }

    /// The three canonical lines, each newline-terminated: the exact bytes a
    /// witness signs and the exact bytes an offline verifier recomputes.
    #[must_use]
    pub fn canonical_text(&self) -> String {
        format!(
            "{}\n{}\n{}\n",
            self.origin,
            self.tree_size,
            b64_encode(&self.root)
        )
    }

    /// Parses the canonical body (three lines) of a D2 or legacy note.
    ///
    /// # Errors
    ///
    /// Returns [`NoteError::Malformed`] for a wrong origin, opaque id, size or
    /// root line. Legacy origins are accepted; use [`CheckpointNote::is_legacy`]
    /// to detect them.
    pub fn parse_body(text: &str) -> Result<Self, NoteError> {
        let mut lines = text.split('\n');
        let origin = lines
            .next()
            .ok_or_else(|| NoteError::Malformed("missing origin line".to_owned()))?;
        let size_line = lines
            .next()
            .ok_or_else(|| NoteError::Malformed("missing tree_size line".to_owned()))?;
        let root_line = lines
            .next()
            .ok_or_else(|| NoteError::Malformed("missing root line".to_owned()))?;
        if let Some(log_id) = origin.strip_prefix(LOG_ORIGIN_PREFIX) {
            validate_opaque_log_id(log_id)?;
            let body = Self::new_opaque(log_id, 0, [0; 32])?;
            if origin != body.origin {
                return Err(NoteError::Malformed("origin is not canonical".to_owned()));
            }
            let mut body = body;
            body.tree_size = parse_tree_size(size_line)?;
            body.root = parse_root(root_line)?;
            Ok(body)
        } else if let Some(log_id) = origin.strip_prefix(LEGACY_ORIGIN_PREFIX) {
            let body = Self::new_legacy(log_id, 0, [0; 32])?;
            if origin != body.origin {
                return Err(NoteError::Malformed("origin is not canonical".to_owned()));
            }
            let mut body = body;
            body.tree_size = parse_tree_size(size_line)?;
            body.root = parse_root(root_line)?;
            Ok(body)
        } else if !origin.starts_with(LEGACY_ORIGIN_PREFIX) {
            // Custom origin declared in policy (G3): accepted as-is, no hex
            // validation. Trust is established by the policy's log_for_origin match.
            let mut body = Self {
                origin: origin.to_owned(),
                log_id: origin.to_owned(),
                tree_size: 0,
                root: [0; 32],
            };
            body.tree_size = parse_tree_size(size_line)?;
            body.root = parse_root(root_line)?;
            Ok(body)
        } else {
            Err(NoteError::Malformed(format!(
                "unsupported origin {origin:?} (expected {LOG_ORIGIN_PREFIX}<opaque-id> or the legacy {LEGACY_ORIGIN_PREFIX}<log-id>)"
            )))
        }
    }
}

fn parse_tree_size(line: &str) -> Result<u64, NoteError> {
    if line.is_empty()
        || (line.len() > 1 && line.starts_with('0'))
        || !line.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(NoteError::Malformed(format!(
            "tree_size {line:?} is not a canonical decimal u64"
        )));
    }
    line.parse::<u64>()
        .map_err(|_| NoteError::Malformed("tree_size overflows u64".to_owned()))
}

fn parse_root(line: &str) -> Result<[u8; 32], NoteError> {
    let decoded = b64_decode(line)
        .map_err(|error| NoteError::Malformed(format!("root is not base64: {error}")))?;
    decoded
        .try_into()
        .map_err(|v: Vec<u8>| NoteError::Malformed(format!("root is {} bytes", v.len())))
}

/// The canonical cosignature message: C2SP `cosignature/v1` domain, the
/// caller-provided Unix time in seconds, a newline, then the body text
/// (including its trailing newline).
#[must_use]
pub fn cosignature_message(timestamp: u64, body: &NoteBody) -> String {
    format!(
        "{COSIGNATURE_DOMAIN}\ntime {timestamp}\n{}",
        body.canonical_text()
    )
}

/// 1312-byte ML-DSA-44 public key with hex serde support (serde has no
/// array impls beyond 32 elements).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MlDsa44PublicKey(pub [u8; 1312]);

impl Serialize for MlDsa44PublicKey {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        hex1312::serialize(&self.0, serializer)
    }
}

impl<'de> Deserialize<'de> for MlDsa44PublicKey {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        hex1312::deserialize(deserializer).map(MlDsa44PublicKey)
    }
}

impl MlDsa44PublicKey {
    /// The raw 1312-byte FIPS 204 public key.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8; 1312] {
        &self.0
    }
}

/// ML-DSA-44 cosignature (type `0x06`) payload: the 4-byte key id, the 8-byte
/// big-endian cosignature time, and the 2420-byte FIPS 204 signature.
///
/// The 1312-byte public key is not part of the note; the witness directory
/// supplies it. The pure verifier cannot verify FIPS 204 without `aws-lc-rs`
/// (which is deliberately absent to keep this crate WASM-compilable), so it
/// needs an [`MlDsa44Verifier`]; see [`QuorumFailure::MlDsa44Unavailable`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MlDsa44Cosignature {
    /// `SHA-256(name ‖ 0x0A ‖ 0x06 ‖ public_key)[:4]`.
    #[serde(with = "hex4")]
    pub key_id: [u8; 4],
    /// Cosignature time in Unix seconds (8-byte big-endian in the note).
    pub timestamp: u64,
    /// 2420-byte ML-DSA-44 signature (hex in JSON).
    #[serde(with = "hex2420")]
    pub signature: [u8; 2420],
}

/// A signature attached to a note, with its type-specific structure.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Cosignature {
    /// Ed25519 cosignature (type `0x04`) with its embedded key id and time.
    Ed25519 {
        /// `SHA-256(name ‖ 0x0A ‖ 0x04 ‖ public_key)[:4]`.
        #[serde(with = "hex4")]
        key_id: [u8; 4],
        /// Cosignature time in Unix seconds (8-byte big-endian in the note).
        timestamp: u64,
        /// 64-byte Ed25519 signature (hex in JSON).
        #[serde(with = "hex64")]
        signature: [u8; 64],
    },
    /// ML-DSA-44 cosignature (type `0x06`) with its own structure.
    MlDsa44(MlDsa44Cosignature),
    /// Pre-D2 cosignature: a bare 64-byte Ed25519 signature over the body,
    /// with no key id and no timestamp (legacy `-- ` line).
    LegacyEd25519 {
        /// 64-byte Ed25519 signature (hex in JSON).
        #[serde(with = "hex64")]
        signature: [u8; 64],
    },
}

impl Cosignature {
    /// The signature type of this variant.
    #[must_use]
    pub fn signature_type(&self) -> SignatureType {
        match self {
            Self::Ed25519 { .. } | Self::LegacyEd25519 { .. } => SignatureType::Ed25519Cosignature,
            Self::MlDsa44(_) => SignatureType::MlDsa44Cosignature,
        }
    }

    /// The embedded key id, or all zeros for a legacy signature (which had none).
    #[must_use]
    pub fn key_id(&self) -> [u8; 4] {
        match self {
            Self::Ed25519 { key_id, .. } => *key_id,
            Self::MlDsa44(cosignature) => cosignature.key_id,
            Self::LegacyEd25519 { .. } => [0u8; 4],
        }
    }

    /// The cosignature time, or zero for a legacy signature (which had none).
    #[must_use]
    pub fn timestamp(&self) -> u64 {
        match self {
            Self::Ed25519 { timestamp, .. } => *timestamp,
            Self::MlDsa44(cosignature) => cosignature.timestamp,
            Self::LegacyEd25519 { .. } => 0,
        }
    }
}

/// One witness signature attached to a [`NoteBody`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CosignatureEvidence {
    /// Witness name as carried in the `— <name> <payload>` line.
    pub witness_id: String,
    /// The exact canonical body this witness signed.
    pub body: NoteBody,
    /// The typed signature (key id, time, algorithm-specific bytes).
    pub signature: Cosignature,
}

impl CosignatureEvidence {
    /// Builds an Ed25519 cosignature (type `0x04`) and derives its key id from
    /// `public_key`. The verifier still resolves the key through the witness
    /// directory; this only computes the id embedded in the note line.
    #[must_use]
    pub fn ed25519(
        witness_id: impl Into<String>,
        body: NoteBody,
        public_key: &[u8; 32],
        timestamp: u64,
        signature: [u8; 64],
    ) -> Self {
        let witness_id = witness_id.into();
        let key_id = key_id(&witness_id, SignatureType::Ed25519Cosignature, public_key);
        Self {
            witness_id,
            body,
            signature: Cosignature::Ed25519 {
                key_id,
                timestamp,
                signature,
            },
        }
    }

    /// Builds an ML-DSA-44 cosignature (type `0x06`) and derives its key id
    /// from the 1312-byte public key.
    #[must_use]
    pub fn mldsa44(
        witness_id: impl Into<String>,
        body: NoteBody,
        public_key: &[u8; 1312],
        timestamp: u64,
        signature: [u8; 2420],
    ) -> Self {
        let witness_id = witness_id.into();
        let key_id = key_id(&witness_id, SignatureType::MlDsa44Cosignature, public_key);
        Self {
            witness_id,
            body,
            signature: Cosignature::MlDsa44(MlDsa44Cosignature {
                key_id,
                timestamp,
                signature,
            }),
        }
    }

    /// Builds a pre-D2 cosignature (bare 64-byte Ed25519 over the body) for
    /// the legacy reader. The legacy line carried no key id or timestamp, so
    /// none is stored; the verifier resolves the key through the directory.
    #[must_use]
    pub fn legacy_ed25519(
        witness_id: impl Into<String>,
        body: NoteBody,
        signature: [u8; 64],
    ) -> Self {
        Self {
            witness_id: witness_id.into(),
            body,
            signature: Cosignature::LegacyEd25519 { signature },
        }
    }

    /// True when this is a pre-D2 signature.
    #[must_use]
    pub fn is_legacy(&self) -> bool {
        matches!(self.signature, Cosignature::LegacyEd25519 { .. })
    }
}

/// Trust anchor for one witness: its identity, operator and public key(s).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WitnessKey {
    /// Stable witness id (the name on the signature line).
    pub witness_id: String,
    /// Legal/operating entity behind the witness; quorum requires distinct ones.
    pub operator_id: String,
    /// 32-byte Ed25519 public key, lowercase hex in JSON.
    #[serde(with = "hex32")]
    pub public_key: [u8; 32],
    /// Optional 1312-byte ML-DSA-44 public key for type `0x06` cosignatures.
    /// Absent (or null in JSON) for Ed25519-only witnesses.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ml_dsa44_public_key: Option<MlDsa44PublicKey>,
}

impl WitnessKey {
    /// Builds an Ed25519-only witness key.
    #[must_use]
    pub fn new(
        witness_id: impl Into<String>,
        operator_id: impl Into<String>,
        public_key: [u8; 32],
    ) -> Self {
        Self {
            witness_id: witness_id.into(),
            operator_id: operator_id.into(),
            public_key,
            ml_dsa44_public_key: None,
        }
    }

    /// Builds a witness that also carries an ML-DSA-44 key for type `0x06`.
    #[must_use]
    pub fn with_ml_dsa44(
        witness_id: impl Into<String>,
        operator_id: impl Into<String>,
        public_key: [u8; 32],
        ml_dsa44_public_key: [u8; 1312],
    ) -> Self {
        Self {
            witness_id: witness_id.into(),
            operator_id: operator_id.into(),
            public_key,
            ml_dsa44_public_key: Some(MlDsa44PublicKey(ml_dsa44_public_key)),
        }
    }

    /// The witness's ML-DSA-44 public key, when it carries one.
    #[must_use]
    pub fn ml_dsa44_key(&self) -> Option<&[u8; 1312]> {
        self.ml_dsa44_public_key.as_ref().map(|key| key.as_bytes())
    }
}

/// The verifier's offline directory of trusted witnesses.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WitnessDirectory {
    /// All trusted witnesses (expected: 3 distinct operators).
    #[serde(default)]
    pub witnesses: Vec<WitnessKey>,
}

impl WitnessDirectory {
    /// Rejects duplicate witness ids, duplicate operators and duplicate keys.
    ///
    /// # Errors
    ///
    /// Returns [`NoteError::DirectoryInvalid`] when two entries collide or an
    /// embedded ML-DSA-44 key is all zeros.
    pub fn validate(&self) -> Result<(), NoteError> {
        let mut ids = BTreeSet::new();
        let mut operators = BTreeSet::new();
        let mut ed25519_keys = BTreeSet::new();
        let mut ml_dsa44_keys = BTreeSet::new();
        for key in &self.witnesses {
            if key.witness_id.is_empty() || key.operator_id.is_empty() {
                return Err(NoteError::DirectoryInvalid(
                    "witness_id and operator_id must be non-empty".to_owned(),
                ));
            }
            if key.public_key == [0u8; 32] {
                return Err(NoteError::DirectoryInvalid(
                    "a witness Ed25519 public key is all zeros".to_owned(),
                ));
            }
            if let Some(ml_dsa44) = &key.ml_dsa44_public_key {
                if ml_dsa44.as_bytes() == &[0u8; 1312] {
                    return Err(NoteError::DirectoryInvalid(
                        "a witness ML-DSA-44 public key is all zeros".to_owned(),
                    ));
                }
                if !ml_dsa44_keys.insert(*ml_dsa44.as_bytes()) {
                    return Err(NoteError::DirectoryInvalid(
                        "two witnesses share an ML-DSA-44 public key".to_owned(),
                    ));
                }
            }
            if !ids.insert(key.witness_id.as_str()) {
                return Err(NoteError::DirectoryInvalid(format!(
                    "duplicate witness_id {}",
                    key.witness_id
                )));
            }
            if !operators.insert(key.operator_id.as_str()) {
                return Err(NoteError::DirectoryInvalid(format!(
                    "duplicate operator_id {}",
                    key.operator_id
                )));
            }
            if !ed25519_keys.insert(key.public_key) {
                return Err(NoteError::DirectoryInvalid(
                    "two witnesses share an Ed25519 public key".to_owned(),
                ));
            }
        }
        Ok(())
    }

    /// Looks up a witness by id.
    #[must_use]
    pub fn get(&self, witness_id: &str) -> Option<&WitnessKey> {
        self.witnesses
            .iter()
            .find(|entry| entry.witness_id == witness_id)
    }

    /// The ML-DSA-44 public key for a witness, when it carries one.
    #[must_use]
    pub fn ml_dsa44_key(&self, witness_id: &str) -> Option<&[u8; 1312]> {
        self.get(witness_id)?.ml_dsa44_key()
    }
}

/// A log's checkpoint signing key, published alongside its notes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogVkey {
    /// The origin the log key signs (`nexus-zt.log/<opaque-id>`).
    pub origin: String,
    /// `SHA-256(name ‖ 0x0A ‖ 0x01 ‖ public_key)[:4]`.
    #[serde(with = "hex4")]
    pub key_id: [u8; 4],
    /// 32-byte Ed25519 log checkpoint public key, hex in JSON.
    #[serde(with = "hex32")]
    pub public_key: [u8; 32],
}

impl LogVkey {
    /// Builds a log vkey for an exact origin.
    #[must_use]
    pub fn new(origin: impl Into<String>, public_key: [u8; 32]) -> Self {
        let origin = origin.into();
        let key_id = key_id(&origin, SignatureType::Log, &public_key);
        Self {
            origin,
            key_id,
            public_key,
        }
    }

    /// Builds the vkey for a public log name, deriving the opaque origin.
    #[must_use]
    pub fn for_log(log_id: &str, public_key: [u8; 32]) -> Self {
        Self::new(
            format!("{LOG_ORIGIN_PREFIX}{}", opaque_log_id(log_id)),
            public_key,
        )
    }

    /// Verifies [`LogSignature::signature`] over `body` with this key.
    ///
    /// # Errors
    ///
    /// Returns [`NoteError::Malformed`] when the origin differs or the key id
    /// does not match, and [`NoteError::Crypto`] when the signature is invalid.
    pub fn verify_log_signature(
        &self,
        body: &NoteBody,
        signature: &[u8; 64],
    ) -> Result<(), NoteError> {
        if body.origin != self.origin {
            return Err(NoteError::Malformed(format!(
                "the log signature origin {} is not the vkey origin {}",
                body.origin, self.origin
            )));
        }
        let expected = key_id(&self.origin, SignatureType::Log, &self.public_key);
        if self.key_id != expected {
            return Err(NoteError::Malformed(
                "the log vkey key id does not match its public key".to_owned(),
            ));
        }
        verify_ed25519_signature(
            &self.public_key,
            body.canonical_text().as_bytes(),
            signature,
        )
        .map_err(|_| NoteError::Crypto("the log checkpoint signature is invalid".to_owned()))
    }

    /// Verifies the log signature carried by `note` over its body.
    ///
    /// # Errors
    ///
    /// Returns [`NoteError::Malformed`] when the note has no log signature or
    /// the origin differs, and [`NoteError::Crypto`] when the signature is
    /// invalid.
    pub fn verify_note(&self, note: &CheckpointNote) -> Result<(), NoteError> {
        let signature = note
            .log_signature
            .as_ref()
            .ok_or_else(|| NoteError::Malformed("the note carries no log signature".to_owned()))?;
        if signature.origin != self.origin {
            return Err(NoteError::Malformed(format!(
                "the log signature origin {} is not the vkey origin {}",
                signature.origin, self.origin
            )));
        }
        self.verify_log_signature(&note.body, &signature.signature)
    }
}

/// The log's checkpoint signature over the body text with its trailing newline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogSignature {
    /// The origin this signature commits to.
    pub origin: String,
    /// `SHA-256(origin ‖ 0x0A ‖ 0x01 ‖ public_key)[:4]`.
    #[serde(with = "hex4")]
    pub key_id: [u8; 4],
    /// 64-byte Ed25519 log signature (hex in JSON).
    #[serde(with = "hex64")]
    pub signature: [u8; 64],
}

impl LogSignature {
    /// Builds a log signature from its parts (the caller must sign the body
    /// text with the matching log key).
    #[must_use]
    pub fn new(origin: impl Into<String>, key_id: [u8; 4], signature: [u8; 64]) -> Self {
        Self {
            origin: origin.into(),
            key_id,
            signature,
        }
    }

    /// Verifies this signature over `body` with `public_key`.
    ///
    /// # Errors
    ///
    /// Returns [`NoteError::Malformed`] when the origin differs or the key id
    /// does not match, and [`NoteError::Crypto`] when the signature is invalid.
    pub fn verify(&self, body: &NoteBody, public_key: &[u8; 32]) -> Result<(), NoteError> {
        if body.origin != self.origin {
            return Err(NoteError::Malformed(format!(
                "the signature origin {} is not the body origin {}",
                self.origin, body.origin
            )));
        }
        let expected = key_id(&self.origin, SignatureType::Log, public_key);
        if self.key_id != expected {
            return Err(NoteError::Malformed(
                "the embedded log key id does not match the log public key".to_owned(),
            ));
        }
        verify_ed25519_signature(
            public_key,
            body.canonical_text().as_bytes(),
            &self.signature,
        )
        .map_err(|_| NoteError::Crypto("the log checkpoint signature is invalid".to_owned()))
    }
}

/// A signed note: canonical body, optional log signature, and witness
/// cosignatures.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckpointNote {
    /// Version of the note format (2 for D2, 1 for legacy).
    pub version: u32,
    /// The canonical note body.
    pub body: NoteBody,
    /// The log's checkpoint signature (type `0x01`), when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub log_signature: Option<LogSignature>,
    /// Witness cosignatures attached to this note.
    #[serde(default)]
    pub cosignatures: Vec<CosignatureEvidence>,
}

impl CheckpointNote {
    /// Builds an unsigned D2 note over `body` with no signatures yet.
    #[must_use]
    pub fn unsigned(body: NoteBody) -> Self {
        Self {
            version: NOTE_VERSION,
            body,
            log_signature: None,
            cosignatures: Vec::new(),
        }
    }

    /// True when this note uses the pre-D2 legacy origin and/or bare `-- `
    /// signatures.
    #[must_use]
    pub fn is_legacy(&self) -> bool {
        self.body.is_legacy() || self.cosignatures.iter().any(CosignatureEvidence::is_legacy)
    }

    /// The D2 note text: body, a blank line, then the log signature (if any)
    /// and one `— <name> <payload>` line per witness cosignature.
    #[must_use]
    pub fn to_note_text(&self) -> String {
        let mut text = self.body.canonical_text();
        if self.log_signature.is_none() && self.cosignatures.is_empty() {
            return text;
        }
        text.push('\n');
        if let Some(log) = &self.log_signature {
            let mut payload = Vec::with_capacity(4 + 64);
            payload.extend_from_slice(&log.key_id);
            payload.extend_from_slice(&log.signature);
            text.push_str(&format!("— {} {}\n", log.origin, b64_encode(&payload)));
        }
        for cosignature in &self.cosignatures {
            let payload = match &cosignature.signature {
                Cosignature::Ed25519 {
                    key_id,
                    timestamp,
                    signature,
                } => {
                    let mut bytes = Vec::with_capacity(4 + 8 + 64);
                    bytes.extend_from_slice(key_id);
                    bytes.extend_from_slice(&timestamp.to_be_bytes());
                    bytes.extend_from_slice(signature);
                    bytes
                }
                Cosignature::MlDsa44(cosignature) => {
                    let mut bytes = Vec::with_capacity(4 + 8 + 2420);
                    bytes.extend_from_slice(&cosignature.key_id);
                    bytes.extend_from_slice(&cosignature.timestamp.to_be_bytes());
                    bytes.extend_from_slice(&cosignature.signature);
                    bytes
                }
                Cosignature::LegacyEd25519 { signature } => {
                    // Legacy notes are serialized with the `-- ` prefix by
                    // `to_legacy_note_text`; this branch is unreachable for a
                    // well-formed new note.
                    let mut bytes = Vec::with_capacity(64);
                    bytes.extend_from_slice(signature);
                    bytes
                }
            };
            text.push_str(&format!(
                "— {} {}\n",
                cosignature.witness_id,
                b64_encode(&payload)
            ));
        }
        text
    }

    /// The legacy note text: body, then `-- <name> <base64(64)>` lines with no
    /// blank line and no log signature.
    #[must_use]
    pub fn to_legacy_note_text(&self) -> String {
        let mut text = self.body.canonical_text();
        for cosignature in &self.cosignatures {
            let Cosignature::LegacyEd25519 { signature } = &cosignature.signature else {
                // A new-style signature cannot be rendered in the legacy line
                // format; callers should build a legacy note explicitly.
                continue;
            };
            text.push_str(&format!(
                "-- {} {}\n",
                cosignature.witness_id,
                b64_encode(signature)
            ));
        }
        text
    }

    /// Parses a signed note text (D2 or legacy).
    ///
    /// D2 notes require the blank line and U+2014 em-dash signature lines; the
    /// log line, when present, must name the note origin. Legacy notes use
    /// `-- ` lines and a bare 64-byte signature. Parsing does not verify
    /// signatures against keys; use [`verify_cosignatures`] /
    /// [`verify_note_quorum`] for that.
    ///
    /// # Errors
    ///
    /// Returns [`NoteError::Malformed`] for a bad body, a missing separator, an
    /// unexpected line prefix or an undecodable signature payload.
    pub fn from_note_text(text: &str) -> Result<Self, NoteError> {
        let mut lines: Vec<&str> = text.split('\n').collect();
        if lines.last() == Some(&"") {
            lines.pop();
        }
        if lines.len() < 3 {
            return Err(NoteError::Malformed("truncated note body".to_owned()));
        }
        let body_text = lines[..3].join("\n") + "\n";
        let body = NoteBody::parse_body(&body_text)?;
        let rest = &lines[3..];
        let new_format = !body.is_legacy();

        // Locate the first signature line. D2 notes require a blank separator
        // whenever at least one signature line follows.
        let first_signature = rest.iter().position(|line| !line.is_empty());
        let signature_start = match first_signature {
            None => {
                // Unsigned note: no separator and no lines.
                return Ok(Self {
                    version: NOTE_VERSION,
                    body,
                    log_signature: None,
                    cosignatures: Vec::new(),
                });
            }
            Some(index) => index,
        };
        if new_format {
            if signature_start == 0 || !rest[signature_start - 1].is_empty() {
                return Err(NoteError::Malformed(
                    "a D2 note requires a blank line before the signature lines".to_owned(),
                ));
            }
        } else if signature_start > 0 && rest[signature_start - 1].is_empty() {
            return Err(NoteError::Malformed(
                "a legacy note must not contain a blank separator line".to_owned(),
            ));
        }

        let mut log_signature = None;
        let mut cosignatures = Vec::new();
        for line in rest[signature_start..].iter() {
            if line.is_empty() {
                return Err(NoteError::Malformed(
                    "unexpected blank line in the signature section".to_owned(),
                ));
            }
            let payload_part = if new_format {
                let stripped = line.strip_prefix('\u{2014}').ok_or_else(|| {
                    NoteError::Malformed(format!("invalid D2 signature line {line:?}"))
                })?;
                stripped.strip_prefix(' ').ok_or_else(|| {
                    NoteError::Malformed("D2 signature line lacks a space".to_owned())
                })?
            } else {
                line.strip_prefix("-- ").ok_or_else(|| {
                    NoteError::Malformed(format!("invalid legacy signature line {line:?}"))
                })?
            };
            let (witness_id, payload) = payload_part.split_once(' ').ok_or_else(|| {
                NoteError::Malformed("signature line lacks a name or payload".to_owned())
            })?;
            if witness_id.is_empty() || witness_id.chars().any(char::is_whitespace) {
                return Err(NoteError::Malformed("invalid witness name".to_owned()));
            }
            let payload = b64_decode(payload).map_err(|error| {
                NoteError::Malformed(format!("signature payload is not base64: {error}"))
            })?;

            if new_format {
                if payload.len() == 68 {
                    // Log signature: key_id[4] ‖ signature[64].
                    if witness_id != body.origin {
                        return Err(NoteError::Malformed(
                            "the log signature line must name the note origin".to_owned(),
                        ));
                    }
                    let mut key_id = [0u8; 4];
                    key_id.copy_from_slice(&payload[..4]);
                    let mut signature = [0u8; 64];
                    signature.copy_from_slice(&payload[4..]);
                    log_signature = Some(LogSignature::new(body.origin.clone(), key_id, signature));
                    continue;
                }
                if payload.len() == 76 {
                    // Ed25519 cosignature: key_id[4] ‖ time[8] BE ‖ signature[64].
                    let mut key_id = [0u8; 4];
                    key_id.copy_from_slice(&payload[..4]);
                    let timestamp = u64::from_be_bytes(payload[4..12].try_into().expect("8 bytes"));
                    let mut signature = [0u8; 64];
                    signature.copy_from_slice(&payload[12..]);
                    cosignatures.push(CosignatureEvidence {
                        witness_id: witness_id.to_owned(),
                        body: body.clone(),
                        signature: Cosignature::Ed25519 {
                            key_id,
                            timestamp,
                            signature,
                        },
                    });
                    continue;
                }
                if payload.len() == 2432 {
                    // ML-DSA-44 cosignature: key_id[4] ‖ time[8] BE ‖ signature[2420].
                    let mut key_id = [0u8; 4];
                    key_id.copy_from_slice(&payload[..4]);
                    let timestamp = u64::from_be_bytes(payload[4..12].try_into().expect("8 bytes"));
                    let mut signature = [0u8; 2420];
                    signature.copy_from_slice(&payload[12..]);
                    cosignatures.push(CosignatureEvidence {
                        witness_id: witness_id.to_owned(),
                        body: body.clone(),
                        signature: Cosignature::MlDsa44(MlDsa44Cosignature {
                            key_id,
                            timestamp,
                            signature,
                        }),
                    });
                    continue;
                }
                return Err(NoteError::Malformed(format!(
                    "signature payload for {witness_id:?} is {} bytes, expected 68, 76 or 2432",
                    payload.len()
                )));
            }

            // Legacy: bare 64-byte Ed25519 signature over the body.
            if payload.len() != 64 {
                return Err(NoteError::Malformed(format!(
                    "legacy signature payload for {witness_id:?} is {} bytes, expected 64",
                    payload.len()
                )));
            }
            let mut signature = [0u8; 64];
            signature.copy_from_slice(&payload);
            cosignatures.push(CosignatureEvidence {
                witness_id: witness_id.to_owned(),
                body: body.clone(),
                signature: Cosignature::LegacyEd25519 { signature },
            });
        }

        Ok(Self {
            version: NOTE_VERSION,
            body,
            log_signature,
            cosignatures,
        })
    }
}

/// Result of offline witness-quorum verification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuorumVerdict {
    /// Whether the quorum conditions all hold (signatures verified and enough
    /// distinct operators; a legacy note can still have valid signatures).
    pub ok: bool,
    /// Why it failed, or `None` on success.
    pub failure: Option<QuorumFailure>,
    /// Distinct operators whose cosignature verified on the accepted body.
    pub operators: Vec<String>,
    /// Distinct witnesses whose cosignature verified on the accepted body.
    pub witnesses: Vec<String>,
    /// True when every cosigned body is a pre-D2 legacy note.
    pub legacy: bool,
    /// False for a legacy note: it is never WITNESSED (max COHERENT).
    pub witnessed: bool,
    /// Human-readable explanation, never a silent pass.
    pub detail: String,
}

type RootSigners = BTreeMap<[u8; 32], BTreeMap<String, String>>;

/// Verifies a set of cosignature evidence offline against `directory`.
///
/// Rules, in order:
/// 1. `directory` must have distinct witness ids, operators and keys.
/// 2. A witness not in the directory is **ignored** (not counted), per the D2
///    test vector; a witness in the directory whose signature or embedded key
///    id is wrong is a hard failure.
/// 3. Any two validly signed bodies with the same `(origin, tree_size)` but
///    different roots are a **split view**: fail closed, even if one root has a
///    quorum.
/// 4. On the single surviving body, at least `min_quorum` distinct operators
///    (and distinct witnesses/keys) must have signed. Duplicate cosignatures
///    from the same witness count once; two witnesses of the same operator
///    count once.
/// 5. ML-DSA-44 signatures require an [`MlDsa44Verifier`]; without one the
///    verdict is [`QuorumFailure::MlDsa44Unavailable`].
#[must_use]
pub fn verify_cosignatures(
    evidence: &[CosignatureEvidence],
    directory: &WitnessDirectory,
    min_quorum: usize,
) -> QuorumVerdict {
    verify_cosignatures_with_mldsa(evidence, directory, min_quorum, None)
}

/// Like [`verify_cosignatures`], with an optional ML-DSA-44 verifier (the
/// native gateway supplies one backed by `aws-lc-rs`; the pure WASM verifier
/// passes `None`).
#[must_use]
pub fn verify_cosignatures_with_mldsa(
    evidence: &[CosignatureEvidence],
    directory: &WitnessDirectory,
    min_quorum: usize,
    mldsa: Option<&dyn MlDsa44Verifier>,
) -> QuorumVerdict {
    let fail = |failure: QuorumFailure, detail: String| QuorumVerdict {
        ok: false,
        failure: Some(failure),
        operators: Vec::new(),
        witnesses: Vec::new(),
        legacy: false,
        witnessed: false,
        detail,
    };
    if let Err(error) = directory.validate() {
        return fail(QuorumFailure::DirectoryInvalid, error.to_string());
    }
    if min_quorum == 0 {
        return fail(
            QuorumFailure::Malformed,
            "a positive quorum is required".to_owned(),
        );
    }

    // Group validly signed evidence by (origin, tree_size) -> root ->
    // (witness_id -> operator_id). Unknown witnesses are ignored.
    let mut by_size: BTreeMap<(String, u64), RootSigners> = BTreeMap::new();
    let mut ignored_unknown = 0usize;
    for item in evidence {
        let Some(key) = directory.get(&item.witness_id) else {
            ignored_unknown += 1;
            continue;
        };
        let verified = match &item.signature {
            Cosignature::Ed25519 {
                key_id: embedded_key_id,
                timestamp,
                signature,
            } => {
                let expected = key_id(
                    &item.witness_id,
                    SignatureType::Ed25519Cosignature,
                    &key.public_key,
                );
                if *embedded_key_id != expected {
                    return fail(
                        QuorumFailure::InvalidSignature,
                        format!(
                            "witness {} embeds key id {}, expected {}",
                            item.witness_id,
                            encode_hex(embedded_key_id),
                            encode_hex(&expected)
                        ),
                    );
                }
                let message = cosignature_message(*timestamp, &item.body);
                verify_ed25519_signature(&key.public_key, message.as_bytes(), signature).is_ok()
            }
            Cosignature::MlDsa44(cosignature) => {
                let Some(public_key) = key.ml_dsa44_key() else {
                    return fail(
                        QuorumFailure::MlDsa44Unavailable,
                        format!(
                            "witness {} has no ML-DSA-44 public key in the directory",
                            item.witness_id
                        ),
                    );
                };
                let expected = key_id(
                    &item.witness_id,
                    SignatureType::MlDsa44Cosignature,
                    public_key,
                );
                if cosignature.key_id != expected {
                    return fail(
                        QuorumFailure::InvalidSignature,
                        format!(
                            "witness {} embeds ML-DSA-44 key id {}, expected {}",
                            item.witness_id,
                            encode_hex(&cosignature.key_id),
                            encode_hex(&expected)
                        ),
                    );
                }
                let Some(verifier) = mldsa else {
                    return fail(
                        QuorumFailure::MlDsa44Unavailable,
                        format!(
                            "witness {} cosigned with ML-DSA-44 but no ML-DSA-44 verifier was supplied",
                            item.witness_id
                        ),
                    );
                };
                verifier.verify(
                    &item.witness_id,
                    &item.body,
                    cosignature.timestamp,
                    public_key,
                    &cosignature.signature,
                )
            }
            Cosignature::LegacyEd25519 { signature } => {
                // The legacy line carried no key id or time; the message is the
                // bare body text and the key id is not checked.
                verify_ed25519_signature(
                    &key.public_key,
                    item.body.canonical_text().as_bytes(),
                    signature,
                )
                .is_ok()
            }
        };
        if !verified {
            return fail(
                QuorumFailure::InvalidSignature,
                format!(
                    "witness {} did not validly sign the checkpoint note",
                    item.witness_id
                ),
            );
        }
        by_size
            .entry((item.body.origin.clone(), item.body.tree_size))
            .or_default()
            .entry(item.body.root)
            .or_default()
            .entry(item.witness_id.clone())
            .or_insert_with(|| key.operator_id.clone());
    }

    for ((origin, size), roots) in &by_size {
        if roots.len() > 1 {
            return fail(
                QuorumFailure::SplitView,
                format!(
                    "split view: witnesses signed {} different roots for {origin} at tree_size {size}",
                    roots.len()
                ),
            );
        }
    }

    for ((origin, size), roots) in &by_size {
        for (root, witnesses) in roots {
            let mut operators = BTreeSet::new();
            let mut witness_ids = Vec::new();
            for (witness, operator) in witnesses {
                witness_ids.push(witness.clone());
                operators.insert(operator.clone());
            }
            if operators.len() >= min_quorum {
                let operators: Vec<String> = operators.into_iter().collect();
                let legacy = evidence.iter().all(CosignatureEvidence::is_legacy);
                let operator_count = operators.len();
                let detail = if legacy {
                    format!(
                        "{operator_count} distinct operators ({}) cosigned the legacy note {origin} at tree_size {size}; legacy notes are not WITNESSED (max COHERENT)",
                        operators.join(", ")
                    )
                } else if ignored_unknown > 0 {
                    format!(
                        "{} distinct operators ({}) cosigned {origin} at tree_size {size}, root {} ({} unknown witness signature(s) ignored)",
                        operators.len(),
                        operators.join(", "),
                        encode_hex(root),
                        ignored_unknown
                    )
                } else {
                    format!(
                        "{} distinct operators ({}) cosigned {origin} at tree_size {size}, root {}",
                        operators.len(),
                        operators.join(", "),
                        encode_hex(root)
                    )
                };
                return QuorumVerdict {
                    ok: true,
                    failure: None,
                    operators,
                    witnesses: witness_ids,
                    legacy,
                    witnessed: !legacy,
                    detail,
                };
            }
        }
    }
    fail(
        QuorumFailure::InsufficientQuorum,
        format!(
            "fewer than {min_quorum} distinct operators cosigned one checkpoint note{}",
            if ignored_unknown > 0 {
                format!(
                    " ({} unknown witness signature(s) ignored)",
                    ignored_unknown
                )
            } else {
                String::new()
            }
        ),
    )
}

/// Verifies a signed [`CheckpointNote`] offline, optionally binding it to the
/// `(log_id, tree_size, root)` of a bundle's checkpoint and optionally checking
/// the log signature with a [`LogVkey`].
///
/// A legacy note may have valid signatures, but the verdict reports
/// `witnessed: false`; the additive check treats it as
/// [`QuorumFailure::LegacyNotWitnessed`].
#[must_use]
pub fn verify_note_quorum(
    note: &CheckpointNote,
    directory: &WitnessDirectory,
    expected: Option<(&str, u64, &[u8; 32])>,
    min_quorum: usize,
) -> QuorumVerdict {
    verify_note_quorum_full(note, directory, expected, min_quorum, None, None)
}

/// Like [`verify_note_quorum`], with an optional ML-DSA-44 verifier.
#[must_use]
pub fn verify_note_quorum_with_mldsa(
    note: &CheckpointNote,
    directory: &WitnessDirectory,
    expected: Option<(&str, u64, &[u8; 32])>,
    min_quorum: usize,
    mldsa: Option<&dyn MlDsa44Verifier>,
) -> QuorumVerdict {
    verify_note_quorum_full(note, directory, expected, min_quorum, None, mldsa)
}

/// Full verification: witness quorum, optional log signature (`log_vkey`) and
/// optional ML-DSA-44 verifier.
#[must_use]
pub fn verify_note_quorum_full(
    note: &CheckpointNote,
    directory: &WitnessDirectory,
    expected: Option<(&str, u64, &[u8; 32])>,
    min_quorum: usize,
    log_vkey: Option<&LogVkey>,
    mldsa: Option<&dyn MlDsa44Verifier>,
) -> QuorumVerdict {
    if note.version != NOTE_VERSION {
        let verdict = QuorumVerdict {
            ok: false,
            failure: Some(QuorumFailure::Malformed),
            operators: Vec::new(),
            witnesses: Vec::new(),
            legacy: false,
            witnessed: false,
            detail: format!("unsupported checkpoint note version {}", note.version),
        };
        return verdict;
    }
    let mut verdict =
        verify_cosignatures_with_mldsa(&note.cosignatures, directory, min_quorum, mldsa);
    if !verdict.ok {
        return verdict;
    }
    verdict.legacy = note.is_legacy();
    verdict.witnessed = !verdict.legacy;
    if let Some((log_id, tree_size, root)) = expected {
        if note.body.log_id != log_id || note.body.tree_size != tree_size || &note.body.root != root
        {
            verdict.ok = false;
            verdict.failure = Some(QuorumFailure::CheckpointMismatch);
            verdict.detail = format!(
                "the note commits to {} / {} / {}, the bundle declares {log_id} / {tree_size} / {}",
                note.body.log_id,
                note.body.tree_size,
                encode_hex(&note.body.root),
                encode_hex(root)
            );
            verdict.operators.clear();
            verdict.witnesses.clear();
            verdict.witnessed = false;
            return verdict;
        }
    }
    if let Some(vkey) = log_vkey {
        let Some(signature) = &note.log_signature else {
            verdict.ok = false;
            verdict.failure = Some(QuorumFailure::MissingLogSignature);
            verdict.detail = "the log checkpoint signature is required but missing".to_owned();
            verdict.operators.clear();
            verdict.witnesses.clear();
            verdict.witnessed = false;
            return verdict;
        };
        if let Err(error) = vkey.verify_log_signature(&note.body, &signature.signature) {
            verdict.ok = false;
            verdict.failure = Some(QuorumFailure::InvalidSignature);
            verdict.detail = format!("the log checkpoint signature is invalid: {error}");
            verdict.operators.clear();
            verdict.witnesses.clear();
            verdict.witnessed = false;
            return verdict;
        }
    }
    if verdict.legacy {
        verdict.detail = format!(
            "LEGACY note: the {} signature(s) verify, but a pre-D2 note is not WITNESSED (max COHERENT). {}",
            verdict.witnesses.len(),
            verdict.detail
        );
    }
    verdict
}

/// Adds an eighth, additive `witness_quorum` check to the standard seven-check
/// [`crate::verify_bundle`] verdict, using cosignature evidence supplied with
/// the bundle. Never alters the standard verdict so existing conformance
/// vectors stay byte-identical.
///
/// A legacy note satisfies signature checks but fails this check with
/// [`QuorumFailure::LegacyNotWitnessed`], so a legacy note is never reported
/// as witnessed.
#[must_use]
pub fn verify_bundle_with_quorum(
    bundle: &Bundle,
    directory: &WitnessDirectory,
    evidence: &[CosignatureEvidence],
    min_quorum: usize,
) -> Verdict {
    verify_bundle_with_quorum_and_mldsa(bundle, directory, evidence, min_quorum, None, None, None)
}

/// Like [`verify_bundle_with_quorum`], with an optional ML-DSA-44 verifier
/// and optional log vkey for log signature verification (G2).
#[must_use]
pub fn verify_bundle_with_quorum_and_mldsa(
    bundle: &Bundle,
    directory: &WitnessDirectory,
    evidence: &[CosignatureEvidence],
    min_quorum: usize,
    mldsa: Option<&dyn MlDsa44Verifier>,
    log_vkey: Option<&LogVkey>,
    log_signature: Option<&LogSignature>,
) -> Verdict {
    let mut verdict = crate::verify_bundle(bundle);
    let root = decode_hex(&bundle.root)
        .ok()
        .and_then(|bytes| <[u8; 32]>::try_from(bytes).ok());
    let mut quorum = match root {
        Some(root) => {
            let checked = verify_cosignatures_with_mldsa(evidence, directory, min_quorum, mldsa);
            if checked.ok && checked.legacy {
                let mut checked = checked;
                checked.ok = false;
                checked.failure = Some(QuorumFailure::LegacyNotWitnessed);
                checked.witnessed = false;
                checked.operators.clear();
                checked.witnesses.clear();
                checked.detail = format!(
                    "legacy checkpoint note: {} signature(s) verify, but a pre-D2 note is not WITNESSED (max COHERENT)",
                    checked.witnesses.len()
                );
                checked
            } else if checked.ok {
                // The cosigned body must be the very checkpoint this bundle
                // proves (same tree size, root and origin family), not another
                // checkpoint.
                let matches_bundle =
                    evidence.iter().any(|item| {
                        item.body.tree_size == bundle.tree_size
                            && item.body.root == root
                            && !item.body.is_legacy()
                    }) && by_size_agrees_with_bundle(evidence, bundle.tree_size, root);
                if !matches_bundle {
                    let mut checked = checked;
                    checked.ok = false;
                    checked.failure = Some(QuorumFailure::CheckpointMismatch);
                    checked.witnessed = false;
                    checked.operators.clear();
                    checked.witnesses.clear();
                    checked.detail = format!(
                        "the cosigned note does not commit to this bundle's tree_size {} and root {}",
                        bundle.tree_size,
                        encode_hex(&root)
                    );
                    checked
                } else {
                    checked
                }
            } else {
                checked
            }
        }
        None => QuorumVerdict {
            ok: false,
            failure: Some(QuorumFailure::CheckpointMismatch),
            operators: Vec::new(),
            witnesses: Vec::new(),
            legacy: false,
            witnessed: false,
            detail: "the bundle checkpoint root is not readable".to_owned(),
        },
    };

    if quorum.ok {
        if let Some(vkey) = log_vkey {
            if log_signature.is_none() {
                quorum.ok = false;
                quorum.failure = Some(QuorumFailure::MissingLogSignature);
                quorum.detail = "the log checkpoint signature is required but missing".to_owned();
                quorum.operators.clear();
                quorum.witnesses.clear();
                quorum.witnessed = false;
            } else if let Some(signature) = log_signature {
                if let Some(body) = evidence.first().map(|e| &e.body) {
                    if let Err(error) = vkey.verify_log_signature(body, &signature.signature) {
                        quorum.ok = false;
                        quorum.failure = Some(QuorumFailure::InvalidSignature);
                        quorum.detail = format!("the log checkpoint signature is invalid: {error}");
                        quorum.operators.clear();
                        quorum.witnesses.clear();
                        quorum.witnessed = false;
                    }
                }
            }
        }
    }

    let check = if quorum.ok {
        CheckResult::ok(CHECK_WITNESS_QUORUM, quorum.detail.clone())
    } else {
        CheckResult::failed(
            CHECK_WITNESS_QUORUM,
            VerifyCode::WitnessQuorumInvalid,
            quorum.detail.clone(),
        )
    };
    verdict.checks.push(check);
    verdict.valid &= quorum.ok;
    if quorum.ok {
        verdict.proves.push(format!(
            "At least {min_quorum} distinct witness operators cosigned the D2 checkpoint note offline."
        ));
    } else {
        verdict.does_not_prove.push(format!(
            "A distinct-operator witness quorum: {}.",
            quorum
                .failure
                .map_or_else(|| "no quorum".to_owned(), |code| code.as_str().to_owned())
        ));
    }
    verdict
}

/// Ensures no cosigned body at this bundle's tree size disagrees with its root.
fn by_size_agrees_with_bundle(
    evidence: &[CosignatureEvidence],
    tree_size: u64,
    root: [u8; 32],
) -> bool {
    evidence
        .iter()
        .filter(|item| item.body.tree_size == tree_size)
        .all(|item| item.body.root == root)
}

/// Verifies an ML-DSA-44 cosignature (type `0x06`).
///
/// The native gateway implements this with `aws-lc-rs` `ML_DSA_44`; the pure
/// WASM-compatible verifier cannot (FIPS 204 needs `aws-lc-rs`), which is why
/// the pure functions take an optional verifier and report
/// [`QuorumFailure::MlDsa44Unavailable`] when one is required but absent.
pub trait MlDsa44Verifier: Send + Sync {
    /// Returns true when `signature` over `cosignature_message(timestamp, body)`
    /// is valid for the witness's 1312-byte `public_key`.
    fn verify(
        &self,
        witness_id: &str,
        body: &NoteBody,
        timestamp: u64,
        public_key: &[u8; 1312],
        signature: &[u8; 2420],
    ) -> bool;
}

// ---------------------------------------------------------------------------
// Receipt-driven self-audit (Fase 4, F4-1)
// ---------------------------------------------------------------------------

/// Evidence-Plane receipt kind codes (`8..=13`) an agent may seal per tool
/// call. Codes are never renumbered, so this set is stable: `8`
/// `InventoryEntry`, `9` `ProtocolEvent`, `10` `HumanOversight`, `11`
/// `TestReport`, `12` `ChangeEnvelope`, `13` `RetentionSeal`.
pub const AGENT_EVIDENCE_KINDS: [u32; 6] = [8, 9, 10, 11, 12, 13];

/// Maps an Evidence-Plane v1.2 `kind` string to its stable wire code
/// (`8..=13`). Pre-Evidence-Plane kinds and unknown strings are `None`,
/// never a guess.
#[must_use]
pub fn agent_evidence_kind_code(kind: &str) -> Option<u32> {
    match kind {
        "inventory_entry" => Some(8),
        "protocol_event" => Some(9),
        "human_oversight" => Some(10),
        "test_report" => Some(11),
        "change_envelope" => Some(12),
        "retention_seal" => Some(13),
        _ => None,
    }
}

/// Receipt-side failure classification of a self-audit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SelfAuditFailure {
    /// The envelope is not a well-formed `SignedReceipt` JSON document, or its
    /// `kind` string and `finalOutcome.kindCode` disagree.
    MalformedReceipt,
    /// The envelope's Ed25519 signature, `kid`, algorithm, or `payload_sha256`
    /// does not verify.
    InvalidSignature,
    /// The receipt kind is not an Evidence-Plane kind (`8..=13`): agent tool
    /// calls must never masquerade as pre-Evidence-Plane kinds.
    KindNotAllowed,
    /// A `RetentionSeal` (kind `13`) receipt lacks a well-formed retention
    /// commitment (`HMAC-SHA-256` over a 64-hex commitment).
    RetentionSealInvalid,
    /// The root the receipt's chain was anchored to does not match the root the
    /// checkpoint note commits to: a valid note about a different log never
    /// witnesses this receipt.
    RootMismatch,
}

impl SelfAuditFailure {
    /// Stable snake_case label.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MalformedReceipt => "malformed_receipt",
            Self::InvalidSignature => "invalid_signature",
            Self::KindNotAllowed => "kind_not_allowed",
            Self::RetentionSealInvalid => "retention_seal_invalid",
            Self::RootMismatch => "root_mismatch",
        }
    }
}

/// Input of the offline receipt-driven self-audit.
///
/// An agent audits a receipt it caused to be sealed by verifying two
/// independent facts offline: the receipt envelope is strictly valid (signature,
/// `kid`, payload hash, Evidence-Plane kind), and the D2 checkpoint note that
/// witnesses the log holding the receipt has a distinct-operator quorum and
/// commits to the root the agent's chain was anchored to.
pub struct SelfAuditInput<'a> {
    /// The sealed receipt envelope: a `SignedReceipt` JSON document.
    pub receipt: &'a Value,
    /// The D2 checkpoint note that witnesses the log holding the receipt.
    pub note: &'a CheckpointNote,
    /// The witness directory supplying the cosigners' public keys.
    pub directory: &'a WitnessDirectory,
    /// Minimum distinct-operator quorum (normally [`DEFAULT_QUORUM`]).
    pub min_quorum: usize,
    /// Optional log vkey for the type `0x01` log signature (68-byte payload).
    pub log_vkey: Option<&'a LogVkey>,
    /// Optional ML-DSA-44 verifier for the type `0x06` cosignature (2432-byte
    /// payload). Without one, an ML-DSA-44 cosignature fails the quorum
    /// ([`QuorumFailure::MlDsa44Unavailable`]).
    pub mldsa: Option<&'a dyn MlDsa44Verifier>,
    /// The root the agent's chain was anchored to, as obtained from the
    /// anchoring service. When `Some`, the note must commit to the same root:
    /// this is the receipt-to-checkpoint binding. `None` skips the binding.
    pub anchored_root: Option<[u8; 32]>,
}

/// Verdict of the receipt-driven self-audit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SelfAuditVerdict {
    /// True only when every applied check passed. Never a silent pass.
    pub ok: bool,
    /// The receipt envelope's signature, `kid`, and payload hash verified.
    pub receipt_valid: bool,
    /// The receipt kind code, when the envelope carried a readable one.
    pub receipt_kind: Option<u32>,
    /// The D2 checkpoint quorum verdict, including the root binding when
    /// [`SelfAuditInput::anchored_root`] was supplied.
    pub quorum: QuorumVerdict,
    /// The receipt-side failure, or `None` when the envelope passed.
    pub failure: Option<SelfAuditFailure>,
    /// Human-readable explanation of the verdict.
    pub detail: String,
}

/// Verifies one Evidence-Plane receipt envelope strictly, without a checkpoint
/// note: the entry point for an agent that self-audits the signatures of its
/// own receipts offline (F4-4). [`verify_receipt_self_audit`] adds the D2
/// checkpoint quorum and the anchored-root binding on top.
///
/// # Errors
///
/// Returns the first [`SelfAuditFailure`] that fails closed.
pub fn audit_agent_receipt_envelope(receipt: &Value) -> Result<u32, SelfAuditFailure> {
    audit_receipt_envelope(receipt)
}

/// Verifies one Evidence-Plane receipt envelope strictly.
///
/// Applies the same zero-float canonicalization, `payload_sha256`, `kid`, and
/// Ed25519-over-domain-bytes checks as `nexus_acp`'s strict verification,
/// restricted to the Evidence-Plane kinds `8..=13` (an agent receipt is never
/// a pre-Evidence-Plane kind). A `RetentionSeal` (kind `13`) must also carry a
/// well-formed retention commitment in `finalOutcome`.
///
/// # Errors
///
/// Returns the first [`SelfAuditFailure`] that fails closed.
fn audit_receipt_envelope(receipt: &Value) -> Result<u32, SelfAuditFailure> {
    let signed: SignedReceipt =
        serde_json::from_value(receipt.clone()).map_err(|_| SelfAuditFailure::MalformedReceipt)?;
    if signed.receipt["v"].as_str() != Some(RECEIPT_VERSION_V1_2) {
        return Err(SelfAuditFailure::MalformedReceipt);
    }
    if signed.alg != "Ed25519" || signed.receipt["alg"].as_str() != Some("Ed25519") {
        return Err(SelfAuditFailure::InvalidSignature);
    }

    // Kind: prefer `finalOutcome.kindCode` (what the seal path records),
    // cross-checked against the `kind` string; a disagreement is malformed.
    let from_outcome = signed.receipt["finalOutcome"]["kindCode"].as_u64();
    let from_name = signed.receipt["kind"]
        .as_str()
        .and_then(agent_evidence_kind_code);
    let code = match (from_outcome, from_name) {
        (Some(outcome), Some(name)) if outcome == u64::from(name) => outcome as u32,
        (Some(outcome), None) => outcome as u32,
        (None, Some(name)) => name,
        _ => return Err(SelfAuditFailure::MalformedReceipt),
    };
    if !AGENT_EVIDENCE_KINDS.contains(&code) {
        return Err(SelfAuditFailure::KindNotAllowed);
    }
    if code == 13 {
        // RetentionSeal: the retention commitment is the sealed fact's
        // integrity anchor; the raw retention fields live in the encrypted
        // sidecar (hash-only redaction), so the envelope commitment is what an
        // offline self-audit can check.
        let alg = signed.receipt["finalOutcome"]["commitmentAlg"].as_str();
        let commitment = signed.receipt["finalOutcome"]["attestationCommitment"].as_str();
        let commitment_ok = commitment
            .is_some_and(|value| value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit()));
        if alg != Some("HMAC-SHA-256") || !commitment_ok {
            return Err(SelfAuditFailure::RetentionSealInvalid);
        }
    }

    let canon =
        canonical_strict(&signed.receipt).map_err(|_| SelfAuditFailure::InvalidSignature)?;
    if sha256_hex(&canon) != signed.payload_sha256 {
        return Err(SelfAuditFailure::InvalidSignature);
    }
    let pk_bytes =
        decode_hex(&signed.public_key_hex).map_err(|_| SelfAuditFailure::InvalidSignature)?;
    let pk: [u8; 32] = pk_bytes
        .try_into()
        .map_err(|_| SelfAuditFailure::InvalidSignature)?;
    let expected_kid = compute_kid(&pk);
    if signed.kid != expected_kid || signed.receipt["kid"].as_str() != Some(expected_kid.as_str()) {
        return Err(SelfAuditFailure::InvalidSignature);
    }
    let sig_bytes =
        decode_hex(&signed.signature_hex).map_err(|_| SelfAuditFailure::InvalidSignature)?;
    let sig: [u8; 64] = sig_bytes
        .try_into()
        .map_err(|_| SelfAuditFailure::InvalidSignature)?;
    let mut domain_bytes = Vec::with_capacity(RECEIPT_DOMAIN_V1_2.len() + canon.len());
    domain_bytes.extend_from_slice(RECEIPT_DOMAIN_V1_2);
    domain_bytes.extend_from_slice(&canon);
    verify_ed25519_signature(&pk, &domain_bytes, &sig)
        .map_err(|_| SelfAuditFailure::InvalidSignature)?;
    Ok(code)
}

/// Runs the offline receipt-driven self-audit (F4-1).
///
/// Checks, in order, failing closed at the first violation while still
/// reporting the independent quorum result:
///
/// 1. The receipt envelope is a strictly valid Evidence-Plane receipt
///    (kinds `8..=13`; a `RetentionSeal` carries a well-formed commitment).
/// 2. The D2 checkpoint note has a witness quorum: at least `min_quorum`
///    distinct operators cosigned the same body, deduplicated per operator
///    (two witnesses of one operator count once), with split-view detection
///    and the log signature (`0x01`, 68-byte payload) verified when a
///    [`LogVkey`] is supplied. ML-DSA-44 cosignatures (`0x06`, 2432-byte
///    payload) require an [`MlDsa44Verifier`].
/// 3. When `anchored_root` is supplied, the note commits to that exact root.
#[must_use]
pub fn verify_receipt_self_audit(input: &SelfAuditInput<'_>) -> SelfAuditVerdict {
    let (receipt_valid, receipt_kind, mut failure) = match audit_receipt_envelope(input.receipt) {
        Ok(code) => (true, Some(code), None),
        Err(error) => (false, None, Some(error)),
    };
    // The receipt-side kind is still worth reporting when the envelope failed a
    // later check: re-extract it leniently for the verdict.
    let receipt_kind = receipt_kind.or_else(|| {
        input.receipt["finalOutcome"]["kindCode"]
            .as_u64()
            .map(|code| code as u32)
    });

    let mut quorum = verify_note_quorum_full(
        input.note,
        input.directory,
        None,
        input.min_quorum,
        input.log_vkey,
        input.mldsa,
    );
    let mut root_mismatch = false;
    if quorum.ok {
        if let Some(root) = input.anchored_root {
            if input.note.body.root != root {
                root_mismatch = true;
                quorum.ok = false;
                quorum.failure = Some(QuorumFailure::CheckpointMismatch);
                quorum.detail = format!(
                    "the note commits to root {}, the agent's chain was anchored to {}",
                    encode_hex(&input.note.body.root),
                    encode_hex(&root)
                );
                quorum.operators.clear();
                quorum.witnesses.clear();
                quorum.witnessed = false;
            }
        }
    }

    // A root mismatch on an otherwise valid receipt is reported as the failure
    // code; a receipt-side failure keeps its own (earlier) code.
    if root_mismatch && failure.is_none() {
        failure = Some(SelfAuditFailure::RootMismatch);
    }
    let ok = receipt_valid && quorum.ok && failure.is_none();
    let mut parts = Vec::new();
    match &failure {
        None => parts.push(format!(
            "receipt envelope valid (kind {})",
            receipt_kind.map_or_else(|| "?".to_owned(), |code| code.to_string())
        )),
        Some(error) => parts.push(format!("receipt rejected: {}", error.as_str())),
    }
    parts.push(format!("checkpoint quorum: {}", quorum.detail));
    if root_mismatch {
        parts.push(
            "root mismatch: the note does not witness this receipt's anchored log".to_owned(),
        );
    }
    SelfAuditVerdict {
        ok,
        receipt_valid,
        receipt_kind,
        quorum,
        failure,
        detail: parts.join("; "),
    }
}

macro_rules! hex_bytes {
    ($module:ident, $len:literal, $ty:ty) => {
        mod $module {
            use serde::{de::Error as _, Deserialize, Deserializer, Serializer};

            pub fn serialize<S: Serializer>(value: &$ty, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(&nexus_acp::encode_hex(value))
            }

            pub fn deserialize<'de, D: Deserializer<'de>>(
                deserializer: D,
            ) -> Result<$ty, D::Error> {
                let text = String::deserialize(deserializer)?;
                let bytes = nexus_acp::receipt::decode_hex(&text).map_err(D::Error::custom)?;
                <$ty>::try_from(bytes)
                    .map_err(|_| D::Error::custom(concat!("expected ", $len, " bytes")))
            }
        }
    };
}

hex_bytes!(hex32, 32, [u8; 32]);
hex_bytes!(hex4, 4, [u8; 4]);
hex_bytes!(hex64, 64, [u8; 64]);
hex_bytes!(hex2420, 2420, [u8; 2420]);
hex_bytes!(hex1312, 1312, [u8; 1312]);

#[cfg(test)]
mod tests {
    use ed25519_dalek::{Signer as _, SigningKey};

    use super::*;

    fn seed(byte: u8) -> [u8; 32] {
        [byte; 32]
    }

    fn directory() -> (WitnessDirectory, Vec<SigningKey>) {
        let keys: Vec<SigningKey> = (1..=3u8)
            .map(|byte| SigningKey::from_bytes(&seed(byte)))
            .collect();
        let witnesses = keys
            .iter()
            .enumerate()
            .map(|(index, key)| {
                WitnessKey::new(
                    format!("w{}", index + 1),
                    format!("operator-{}", index + 1),
                    key.verifying_key().to_bytes(),
                )
            })
            .collect();
        (WitnessDirectory { witnesses }, keys)
    }

    fn signed_evidence(
        witness: usize,
        key: &SigningKey,
        body: &NoteBody,
        timestamp: u64,
    ) -> CosignatureEvidence {
        CosignatureEvidence::ed25519(
            format!("w{witness}"),
            body.clone(),
            &key.verifying_key().to_bytes(),
            timestamp,
            key.sign(cosignature_message(timestamp, body).as_bytes())
                .to_bytes(),
        )
    }

    fn d2_body(log_id: &str, tree_size: u64, root: [u8; 32]) -> NoteBody {
        NoteBody::new_opaque_from_log(log_id, tree_size, root).expect("d2 body")
    }

    #[test]
    fn a_d2_note_body_is_canonical_opaque_and_round_trips() {
        let body = d2_body("tenant-abc", 42, [0xab; 32]);
        assert_eq!(
            body.origin,
            format!("{LOG_ORIGIN_PREFIX}{}", opaque_log_id("tenant-abc"))
        );
        assert!(!body.origin.contains("tenant-abc"));
        assert_eq!(
            body.canonical_text(),
            format!("{}\n42\n{}\n", body.origin, b64_encode(&[0xab; 32]))
        );
        assert_eq!(
            NoteBody::parse_body(&body.canonical_text()).expect("parse"),
            body
        );
        assert!(!body.is_legacy());
        assert!(NoteBody::new_opaque("short", 1, [0; 32]).is_err());
        assert!(NoteBody::new_opaque("zzzz", 1, [0; 32]).is_err());
        assert_eq!(opaque_log_id("tenant-abc"), opaque_log_id("tenant-abc"));
        assert_ne!(opaque_log_id("tenant-abc"), opaque_log_id("tenant-xyz"));
        assert!(NoteBody::new_legacy("tenant-a", 1, [0; 32])
            .expect("legacy")
            .is_legacy());
    }

    #[test]
    fn two_distinct_operators_verify_offline_from_a_d2_note() {
        let (directory, keys) = directory();
        let body = d2_body("tenant-a", 7, [0x42; 32]);
        let mut note = CheckpointNote::unsigned(body.clone());
        for (index, key) in keys.iter().take(2).enumerate() {
            let evidence = signed_evidence(index + 1, key, &body, 1_700_000_000 + index as u64);
            note.cosignatures.push(evidence);
        }
        let text = note.to_note_text();
        assert!(
            text.contains("\n\n— w1 "),
            "missing em-dash separator:\n{text}"
        );
        assert!(!text.contains("\n-- "), "legacy prefix leaked");
        let parsed = CheckpointNote::from_note_text(&text).expect("parse signed note");
        assert_eq!(parsed, note);
        assert!(!parsed.is_legacy());
        let verdict = verify_note_quorum(
            &parsed,
            &directory,
            Some((body.log_id.as_str(), 7, &[0x42; 32])),
            DEFAULT_QUORUM,
        );
        assert!(verdict.ok, "{verdict:?}");
        assert!(verdict.witnessed);
        assert_eq!(verdict.operators.len(), 2);
        assert_eq!(verdict.operators, vec!["operator-1", "operator-2"]);
    }

    #[test]
    fn a_cosignature_covers_the_domain_and_timestamp() {
        let (directory, keys) = directory();
        let body = d2_body("tenant-a", 3, [0x42; 32]);
        let mut note = CheckpointNote::unsigned(body.clone());
        note.cosignatures
            .push(signed_evidence(1, &keys[0], &body, 1_700_000_123));
        note.cosignatures
            .push(signed_evidence(2, &keys[1], &body, 1_700_000_124));
        assert!(verify_note_quorum(&note, &directory, None, DEFAULT_QUORUM).ok);

        // Re-signing the bare body instead of the cosignature message must fail.
        let wrong = CosignatureEvidence::ed25519(
            "w1",
            body.clone(),
            &keys[0].verifying_key().to_bytes(),
            1_700_000_123,
            keys[0].sign(body.canonical_text().as_bytes()).to_bytes(),
        );
        note.cosignatures[0] = wrong;
        let verdict = verify_note_quorum(&note, &directory, None, DEFAULT_QUORUM);
        assert!(!verdict.ok);
        assert_eq!(verdict.failure, Some(QuorumFailure::InvalidSignature));

        // Changing the embedded timestamp without re-signing must fail too.
        note.cosignatures[0] = signed_evidence(1, &keys[0], &body, 1_700_000_123);
        if let Cosignature::Ed25519 { timestamp, .. } = &mut note.cosignatures[0].signature {
            *timestamp = 1_700_000_125;
        }
        let verdict = verify_note_quorum(&note, &directory, None, DEFAULT_QUORUM);
        assert!(!verdict.ok);
        assert_eq!(verdict.failure, Some(QuorumFailure::InvalidSignature));
    }

    #[test]
    fn the_key_id_is_sha256_name_0a_type_pubkey_prefix4() {
        let (directory, keys) = directory();
        let body = d2_body("tenant-a", 1, [1; 32]);
        let evidence1 = signed_evidence(1, &keys[0], &body, 7);
        let evidence2 = signed_evidence(2, &keys[1], &body, 8);
        let expected1 = key_id(
            "w1",
            SignatureType::Ed25519Cosignature,
            &keys[0].verifying_key().to_bytes(),
        );
        let expected2 = key_id(
            "w2",
            SignatureType::Ed25519Cosignature,
            &keys[1].verifying_key().to_bytes(),
        );
        let mut hasher = Sha256::new();
        hasher.update(b"w1");
        hasher.update([0x0A]);
        hasher.update([0x04]);
        hasher.update(keys[0].verifying_key().to_bytes());
        let digest = hasher.finalize();
        let mut manual = [0u8; 4];
        manual.copy_from_slice(&digest[..4]);
        assert_eq!(expected1, manual);
        assert_eq!(evidence1.signature.key_id(), expected1);
        assert_eq!(evidence2.signature.key_id(), expected2);
        let note = CheckpointNote {
            version: NOTE_VERSION,
            body: body.clone(),
            log_signature: None,
            cosignatures: vec![evidence1, evidence2],
        };
        let text = note.to_note_text();
        let parsed = CheckpointNote::from_note_text(&text).expect("parse");
        assert_eq!(parsed.cosignatures[0].signature.key_id(), expected1);
        assert_eq!(parsed.cosignatures[1].signature.key_id(), expected2);
        let verdict = verify_note_quorum(&parsed, &directory, None, DEFAULT_QUORUM);
        assert!(verdict.ok, "{verdict:?}");
    }

    #[test]
    fn a_tampered_known_signature_rejects_the_whole_note() {
        let (directory, keys) = directory();
        let body = d2_body("tenant-a", 7, [0x42; 32]);
        let mut note = CheckpointNote::unsigned(body.clone());
        note.cosignatures
            .push(signed_evidence(1, &keys[0], &body, 100));
        note.cosignatures
            .push(signed_evidence(2, &keys[1], &body, 101));
        let mut text = note.to_note_text();
        // Alter one known witness's base64 payload byte.
        let lines: Vec<String> = text.lines().map(str::to_owned).collect();
        let mut tampered = lines.clone();
        let line = &tampered[4];
        let payload = line
            .strip_prefix("— ")
            .expect("em dash")
            .split_once(' ')
            .expect("name payload")
            .1
            .to_owned();
        let mut bytes = b64_decode(&payload).expect("payload");
        bytes[20] ^= 0x01;
        let name = line
            .strip_prefix("— ")
            .expect("em dash")
            .split_once(' ')
            .expect("name")
            .0;
        tampered[4] = format!("— {name} {}", b64_encode(&bytes));
        text = tampered.join("\n") + "\n";
        let parsed = CheckpointNote::from_note_text(&text).expect("parse");
        let verdict = verify_note_quorum(&parsed, &directory, None, DEFAULT_QUORUM);
        assert!(!verdict.ok);
        assert_eq!(verdict.failure, Some(QuorumFailure::InvalidSignature));
    }

    #[test]
    fn an_unknown_witness_is_ignored_not_counted() {
        let (directory, keys) = directory();
        let body = d2_body("tenant-a", 7, [0x42; 32]);
        let mut note = CheckpointNote::unsigned(body.clone());
        note.cosignatures
            .push(signed_evidence(1, &keys[0], &body, 100));
        note.cosignatures
            .push(signed_evidence(2, &keys[1], &body, 101));
        let rogue = CosignatureEvidence::ed25519(
            "rogue",
            body.clone(),
            &[0x55; 32],
            102,
            keys[2]
                .sign(cosignature_message(102, &body).as_bytes())
                .to_bytes(),
        );
        note.cosignatures.push(rogue);
        let text = note.to_note_text();
        let parsed = CheckpointNote::from_note_text(&text).expect("parse");
        let verdict = verify_note_quorum(&parsed, &directory, None, DEFAULT_QUORUM);
        assert!(verdict.ok, "{verdict:?}");
        assert_eq!(verdict.operators.len(), 2);
        assert!(verdict.detail.contains("ignored"));
    }

    #[test]
    fn a_tampered_key_id_is_rejected() {
        let (directory, keys) = directory();
        let body = d2_body("tenant-a", 7, [0x42; 32]);
        let mut note = CheckpointNote::unsigned(body.clone());
        note.cosignatures
            .push(signed_evidence(1, &keys[0], &body, 100));
        note.cosignatures
            .push(signed_evidence(2, &keys[1], &body, 101));
        let mut text = note.to_note_text();
        let lines: Vec<String> = text.lines().map(str::to_owned).collect();
        let mut tampered = lines.clone();
        let line = &tampered[4];
        let (name, payload) = line
            .strip_prefix("— ")
            .expect("em dash")
            .split_once(' ')
            .expect("name payload");
        let mut bytes = b64_decode(payload).expect("payload");
        bytes[0] ^= 0x01;
        tampered[4] = format!("— {name} {}", b64_encode(&bytes));
        text = tampered.join("\n") + "\n";
        let parsed = CheckpointNote::from_note_text(&text).expect("parse");
        let verdict = verify_note_quorum(&parsed, &directory, None, DEFAULT_QUORUM);
        assert!(!verdict.ok);
        assert_eq!(verdict.failure, Some(QuorumFailure::InvalidSignature));
    }

    #[test]
    fn a_split_view_is_detected_and_rejected() {
        let (directory, keys) = directory();
        let body_a = d2_body("tenant-a", 7, [0x42; 32]);
        let body_b = d2_body("tenant-a", 7, [0x99; 32]);
        let mut first = signed_evidence(1, &keys[0], &body_a, 100);
        first.witness_id = "w1".to_owned();
        let mut second = signed_evidence(2, &keys[1], &body_b, 101);
        second.witness_id = "w2".to_owned();
        let third = signed_evidence(3, &keys[2], &body_a, 102);
        let verdict = verify_cosignatures(&[first, second, third], &directory, DEFAULT_QUORUM);
        assert!(!verdict.ok);
        assert_eq!(verdict.failure, Some(QuorumFailure::SplitView));
    }

    #[test]
    fn a_legacy_note_parses_but_is_not_witnessed() {
        let (directory, keys) = directory();
        let body = NoteBody::new_legacy("tenant-a", 7, [0x42; 32]).expect("legacy body");
        let mut note = CheckpointNote::unsigned(body.clone());
        for (index, key) in keys.iter().take(2).enumerate() {
            let mut evidence = CosignatureEvidence::legacy_ed25519(
                format!("w{}", index + 1),
                body.clone(),
                key.sign(body.canonical_text().as_bytes()).to_bytes(),
            );
            evidence.witness_id = format!("w{}", index + 1);
            note.cosignatures.push(evidence);
        }
        let text = note.to_legacy_note_text();
        assert!(!text.contains("\n\n— "));
        assert!(text.contains("\n-- w1 "));
        let parsed = CheckpointNote::from_note_text(&text).expect("parse legacy");
        assert!(parsed.is_legacy());
        let verdict = verify_note_quorum(&parsed, &directory, None, DEFAULT_QUORUM);
        assert!(verdict.ok, "legacy signatures can verify: {verdict:?}");
        assert!(!verdict.witnessed, "a legacy note must not be WITNESSED");
        assert!(verdict.legacy);

        // The additive quorum check refuses to call a legacy note witnessed.
        let corpus: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string("tests/vectors/conformance.json").expect("corpus"),
        )
        .expect("corpus JSON");
        let vector = corpus["vectors"]
            .as_array()
            .expect("vectors")
            .iter()
            .find(|entry| entry["name"] == "valid_basic")
            .expect("valid_basic");
        let bundle: Bundle = serde_json::from_value(vector["bundle"].clone()).expect("bundle");
        let root: [u8; 32] = nexus_acp::receipt::decode_hex(&bundle.root)
            .expect("root hex")
            .try_into()
            .expect("root bytes");
        let legacy_body =
            NoteBody::new_legacy("tenant-a", bundle.tree_size, root).expect("legacy body");
        let legacy_evidence: Vec<CosignatureEvidence> = keys
            .iter()
            .take(2)
            .enumerate()
            .map(|(index, key)| {
                CosignatureEvidence::legacy_ed25519(
                    format!("w{}", index + 1),
                    legacy_body.clone(),
                    key.sign(legacy_body.canonical_text().as_bytes()).to_bytes(),
                )
            })
            .collect();
        let verdict =
            verify_bundle_with_quorum(&bundle, &directory, &legacy_evidence, DEFAULT_QUORUM);
        assert!(!verdict.valid);
        let check = verdict
            .checks
            .iter()
            .find(|check| check.id == CHECK_WITNESS_QUORUM)
            .expect("quorum check");
        assert_eq!(check.status, crate::verdict::CheckStatus::Failed);
        assert!(check.detail.contains("not WITNESSED"), "{check:?}");
    }

    #[test]
    fn a_d2_note_requires_the_blank_separator_and_em_dash() {
        let (_, keys) = directory();
        let body = d2_body("tenant-a", 1, [0x42; 32]);
        let note = CheckpointNote {
            version: NOTE_VERSION,
            body: body.clone(),
            log_signature: None,
            cosignatures: vec![signed_evidence(1, &keys[0], &body, 1)],
        };
        let text = note.to_note_text();
        let no_blank = text.replacen("\n\n— ", "\n— ", 1);
        assert!(CheckpointNote::from_note_text(&no_blank).is_err());
        let dash_prefix = text.replacen("\n— ", "\n-- ", 1);
        assert!(CheckpointNote::from_note_text(&dash_prefix).is_err());
        // Legacy parser must not accept an em-dash line as a legacy note.
        let legacy_body = NoteBody::new_legacy("tenant-a", 1, [0x42; 32]).expect("legacy body");
        let legacy_text = CheckpointNote::unsigned(legacy_body.clone()).to_legacy_note_text();
        assert!(CheckpointNote::from_note_text(&legacy_text).is_ok());
        assert!(CheckpointNote::from_note_text(&legacy_text)
            .expect("legacy")
            .is_legacy());
    }

    #[test]
    fn the_log_signature_is_verified_with_the_log_vkey() {
        let log_key = SigningKey::from_bytes(&seed(42));
        let log_public = log_key.verifying_key().to_bytes();
        let body = d2_body("tenant-a", 5, [0x42; 32]);
        let log_signature = LogSignature::new(
            body.origin.clone(),
            key_id(&body.origin, SignatureType::Log, &log_public),
            log_key.sign(body.canonical_text().as_bytes()).to_bytes(),
        );
        let vkey = LogVkey::new(body.origin.clone(), log_public);
        let mut note = CheckpointNote::unsigned(body.clone());
        note.log_signature = Some(log_signature);
        let text = note.to_note_text();
        assert!(text.contains(&format!("— {} ", body.origin)));
        let parsed = CheckpointNote::from_note_text(&text).expect("parse with log sig");
        assert!(parsed.log_signature.is_some());
        vkey.verify_note(&parsed).expect("log signature verifies");
        assert!(LogVkey::for_log("tenant-a", log_public)
            .verify_note(&parsed)
            .is_ok());

        // Tampering with the log signature rejects the note.
        let original = parsed.log_signature.clone().expect("log");
        let mut signature = original.signature;
        signature[0] ^= 0x01;
        let mut tampered = parsed.clone();
        tampered.log_signature = Some(LogSignature {
            origin: parsed.body.origin.clone(),
            key_id: original.key_id,
            signature,
        });
        assert!(vkey.verify_note(&tampered).is_err());
    }

    #[test]
    fn ml_dsa44_cosignatures_need_a_verifier_and_a_directory_key() {
        struct AcceptAll;
        impl MlDsa44Verifier for AcceptAll {
            fn verify(
                &self,
                _witness_id: &str,
                _body: &NoteBody,
                _timestamp: u64,
                _public_key: &[u8; 1312],
                _signature: &[u8; 2420],
            ) -> bool {
                true
            }
        }

        struct RejectAll;
        impl MlDsa44Verifier for RejectAll {
            fn verify(
                &self,
                _witness_id: &str,
                _body: &NoteBody,
                _timestamp: u64,
                _public_key: &[u8; 1312],
                _signature: &[u8; 2420],
            ) -> bool {
                false
            }
        }

        let (ed_directory, ed_keys) = directory();
        let ml_dsa_key = [0x66u8; 1312];
        let body = d2_body("tenant-a", 5, [0x42; 32]);
        let witness = WitnessKey::with_ml_dsa44(
            "w-mldsa",
            "operator-mldsa",
            ed_keys[2].verifying_key().to_bytes(),
            ml_dsa_key,
        );
        let directory = WitnessDirectory {
            witnesses: vec![
                ed_directory.witnesses[0].clone(),
                ed_directory.witnesses[1].clone(),
                witness,
            ],
        };
        let evidence = CosignatureEvidence::mldsa44(
            "w-mldsa",
            body.clone(),
            &ml_dsa_key,
            1_700_000_000,
            [0x11u8; 2420],
        );
        let note = CheckpointNote {
            version: NOTE_VERSION,
            body: body.clone(),
            log_signature: None,
            cosignatures: vec![
                signed_evidence(1, &ed_keys[0], &body, 1_700_000_001),
                signed_evidence(2, &ed_keys[1], &body, 1_700_000_002),
                evidence,
            ],
        };
        let text = note.to_note_text();
        let parsed = CheckpointNote::from_note_text(&text).expect("parse mldsa line");
        assert!(matches!(
            parsed.cosignatures[2].signature,
            Cosignature::MlDsa44(_)
        ));

        // Without a verifier: explicitly unavailable, not a silent pass.
        let verdict = verify_note_quorum(&parsed, &directory, None, DEFAULT_QUORUM);
        assert!(!verdict.ok);
        assert_eq!(verdict.failure, Some(QuorumFailure::MlDsa44Unavailable));

        // With a verifier that accepts: quorum is satisfied.
        let verdict = verify_note_quorum_with_mldsa(
            &parsed,
            &directory,
            None,
            DEFAULT_QUORUM,
            Some(&AcceptAll),
        );
        assert!(verdict.ok, "{verdict:?}");

        // With a verifier that rejects: invalid signature.
        let verdict = verify_note_quorum_with_mldsa(
            &parsed,
            &directory,
            None,
            DEFAULT_QUORUM,
            Some(&RejectAll),
        );
        assert!(!verdict.ok);
        assert_eq!(verdict.failure, Some(QuorumFailure::InvalidSignature));
    }

    #[test]
    fn a_directory_with_duplicate_operators_is_rejected() {
        let (mut directory, _) = directory();
        directory.witnesses[1].operator_id = directory.witnesses[0].operator_id.clone();
        assert_eq!(
            directory.validate().expect_err("duplicate operator"),
            NoteError::DirectoryInvalid("duplicate operator_id operator-1".to_owned())
        );
    }

    #[test]
    fn a_note_for_a_different_checkpoint_is_rejected() {
        let (directory, keys) = directory();
        let body = d2_body("tenant-a", 7, [0x42; 32]);
        let mut note = CheckpointNote::unsigned(body.clone());
        note.cosignatures
            .push(signed_evidence(1, &keys[0], &body, 100));
        note.cosignatures
            .push(signed_evidence(2, &keys[1], &body, 101));
        let verdict = verify_note_quorum(
            &note,
            &directory,
            Some(("tenant-a", 8, &[0x42; 32])),
            DEFAULT_QUORUM,
        );
        assert!(!verdict.ok);
        assert_eq!(verdict.failure, Some(QuorumFailure::CheckpointMismatch));
    }

    #[test]
    fn g2_missing_log_signature_is_rejected_when_policy_requires_it() {
        let (directory, keys) = directory();
        let body = d2_body("tenant-a", 7, [0x42; 32]);
        let mut note = CheckpointNote::unsigned(body.clone());
        note.cosignatures
            .push(signed_evidence(1, &keys[0], &body, 100));
        note.cosignatures
            .push(signed_evidence(2, &keys[1], &body, 101));

        let log_public = keys[2].verifying_key().to_bytes();
        let log_vkey = LogVkey::new("tenant-a".to_owned(), log_public);

        let verdict = verify_note_quorum_full(
            &note,
            &directory,
            None,
            DEFAULT_QUORUM,
            Some(&log_vkey),
            None,
        );
        assert!(!verdict.ok, "{verdict:?}");
        assert_eq!(verdict.failure, Some(QuorumFailure::MissingLogSignature));
        assert!(!verdict.witnessed);
    }

    #[test]
    fn g2_invalid_log_signature_is_rejected() {
        let (directory, keys) = directory();
        let body = d2_body("tenant-a", 7, [0x42; 32]);
        let mut note = CheckpointNote::unsigned(body.clone());
        note.cosignatures
            .push(signed_evidence(1, &keys[0], &body, 100));
        note.cosignatures
            .push(signed_evidence(2, &keys[1], &body, 101));

        let log_public = keys[2].verifying_key().to_bytes();
        let log_vkey = LogVkey::new("tenant-a".to_owned(), log_public);

        let log_signature = LogSignature::new("tenant-a".to_owned(), [0; 4], [0x11u8; 64]);
        note.log_signature = Some(log_signature);

        let verdict = verify_note_quorum_full(
            &note,
            &directory,
            None,
            DEFAULT_QUORUM,
            Some(&log_vkey),
            None,
        );
        assert!(!verdict.ok, "{verdict:?}");
        assert_eq!(verdict.failure, Some(QuorumFailure::InvalidSignature));
        assert!(!verdict.witnessed);
    }

    #[test]
    fn g2_valid_log_signature_reaches_witnessed() {
        let (directory, keys) = directory();
        let body = d2_body("tenant-a", 7, [0x42; 32]);
        let mut note = CheckpointNote::unsigned(body.clone());
        note.cosignatures
            .push(signed_evidence(1, &keys[0], &body, 100));
        note.cosignatures
            .push(signed_evidence(2, &keys[1], &body, 101));

        let log_public = keys[2].verifying_key().to_bytes();
        let log_vkey = LogVkey::new(note.body.origin.clone(), log_public);

        let log_key = SigningKey::from_bytes(&seed(3));
        let sig_bytes = log_key.sign(body.canonical_text().as_bytes()).to_bytes();
        let log_signature = LogSignature::new(note.body.origin.clone(), log_vkey.key_id, sig_bytes);
        note.log_signature = Some(log_signature);

        let verdict = verify_note_quorum_full(
            &note,
            &directory,
            None,
            DEFAULT_QUORUM,
            Some(&log_vkey),
            None,
        );
        assert!(verdict.ok, "{verdict:?}");
        assert!(verdict.witnessed);
    }

    #[test]
    fn g3_custom_origin_is_accepted_in_parse_body() {
        let body = NoteBody {
            origin: "custom-org/log-1".to_owned(),
            log_id: "custom-org/log-1".to_owned(),
            tree_size: 42,
            root: [0xab; 32],
        };
        let text = body.canonical_text();
        let parsed = NoteBody::parse_body(&text).expect("parse custom origin");
        assert_eq!(parsed.origin, "custom-org/log-1");
        assert!(!parsed.is_legacy());
        assert_eq!(parsed.tree_size, 42);
        assert_eq!(parsed.root, [0xab; 32]);
    }

    #[test]
    fn g3_custom_origin_with_log_signature_is_witnessed() {
        let (directory, keys) = directory();
        let body = NoteBody {
            origin: "custom-org/log-1".to_owned(),
            log_id: "custom-org/log-1".to_owned(),
            tree_size: 7,
            root: [0x42; 32],
        };
        let mut note = CheckpointNote::unsigned(body.clone());
        note.cosignatures
            .push(signed_evidence(1, &keys[0], &body, 100));
        note.cosignatures
            .push(signed_evidence(2, &keys[1], &body, 101));

        let log_public = keys[2].verifying_key().to_bytes();
        let log_vkey = LogVkey::new("custom-org/log-1".to_owned(), log_public);

        let log_key = SigningKey::from_bytes(&seed(3));
        let sig_bytes = log_key.sign(body.canonical_text().as_bytes()).to_bytes();
        let log_signature =
            LogSignature::new("custom-org/log-1".to_owned(), log_vkey.key_id, sig_bytes);
        note.log_signature = Some(log_signature);

        let verdict = verify_note_quorum_full(
            &note,
            &directory,
            None,
            DEFAULT_QUORUM,
            Some(&log_vkey),
            None,
        );
        assert!(verdict.ok, "{verdict:?}");
        assert!(verdict.witnessed);
    }

    // -----------------------------------------------------------------------
    // F4-1: receipt-driven self-audit
    // -----------------------------------------------------------------------

    use nexus_acp::spi::ReceiptSigner;

    struct SelfAuditSigner(ed25519_dalek::SigningKey);

    impl ReceiptSigner for SelfAuditSigner {
        fn kid(&self) -> String {
            nexus_acp::receipt::compute_kid(&self.0.verifying_key().to_bytes())
        }
        fn public_key_bytes(&self) -> [u8; 32] {
            self.0.verifying_key().to_bytes()
        }
        fn sign(&self, payload: &[u8]) -> Result<Vec<u8>, nexus_acp::spi::SignError> {
            Ok(self.0.sign(payload).to_bytes().to_vec())
        }
    }

    /// Builds and signs a v1.2 Evidence-Plane receipt envelope, exactly like
    /// the gateway seal path does for agent tool calls.
    fn agent_receipt_json(kind: nexus_acp::receipt::ReceiptKind) -> Value {
        let signer = SelfAuditSigner(ed25519_dalek::SigningKey::from_bytes(&seed(0x42)));
        let receipt = nexus_acp::receipt::build_v1_2(&nexus_acp::receipt::ReceiptV12BuildInput {
            base: nexus_acp::receipt::ReceiptBuildInput {
                params: &serde_json::json!({
                    "sessionId": "agent-session-1",
                    "toolCall": { "toolCallId": "call-1", "kind": "tool" },
                }),
                verdict: &nexus_acp::policy::Verdict {
                    decision: nexus_acp::policy::Decision::Allow,
                    option_id: None,
                    rule_id: "V0.agent_tool_call",
                },
                policy_hash: &"a".repeat(64),
                counters: &nexus_acp::spi::TurnCounters::default(),
                ts: "2026-12-28T00:00:00Z",
                kid: &signer.kid(),
                seq: 0,
                prev_hash: nexus_acp::receipt::GENESIS_PREV_HASH,
                decided_by: nexus_acp::receipt::DecidedBy::Agent,
                final_outcome: serde_json::json!({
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
        let signed =
            nexus_acp::receipt::sign_with_spi(&signer, receipt).expect("test receipt signs");
        serde_json::to_value(signed).expect("test receipt serializes")
    }

    /// A D2 note cosigned by the first `cosigns` witnesses of `directory()`.
    fn witnessed_note(
        log: &str,
        tree_size: u64,
        root: [u8; 32],
        cosigns: usize,
    ) -> (CheckpointNote, WitnessDirectory) {
        let (directory, keys) = directory();
        let body = d2_body(log, tree_size, root);
        let mut note = CheckpointNote::unsigned(body.clone());
        for (index, key) in keys.iter().enumerate().take(cosigns) {
            note.cosignatures.push(signed_evidence(
                index + 1,
                key,
                &body,
                1_700_000_000 + index as u64,
            ));
        }
        (note, directory)
    }

    #[test]
    fn self_audit_passes_for_a_valid_agent_receipt_and_witnessed_note() {
        use nexus_acp::receipt::ReceiptKind;
        let receipt = agent_receipt_json(ReceiptKind::ProtocolEvent);
        let (mut note, _ignored) = witnessed_note("tenant-a", 7, [0x42; 32], 2);

        // Add a log signature (type 0x01) and verify it through the vkey.
        // The keys are deterministic seeds, so this directory holds the same
        // witness keys the note's cosignatures were made with.
        let (directory, keys) = directory();
        let log_public = keys[2].verifying_key().to_bytes();
        let log_vkey = LogVkey::for_log("tenant-a", log_public);
        let log_key = SigningKey::from_bytes(&seed(3));
        note.log_signature = Some(LogSignature::new(
            note.body.origin.clone(),
            log_vkey.key_id,
            log_key
                .sign(note.body.canonical_text().as_bytes())
                .to_bytes(),
        ));

        let verdict = verify_receipt_self_audit(&SelfAuditInput {
            receipt: &receipt,
            note: &note,
            directory: &directory,
            min_quorum: DEFAULT_QUORUM,
            log_vkey: Some(&log_vkey),
            mldsa: None,
            anchored_root: Some(note.body.root),
        });
        assert!(verdict.ok, "{:?}", verdict.detail);
        assert!(verdict.receipt_valid);
        assert_eq!(verdict.receipt_kind, Some(9));
        assert!(verdict.quorum.ok);
        assert!(verdict.quorum.witnessed);
        assert_eq!(verdict.quorum.operators.len(), 2);
        assert_eq!(verdict.failure, None);
    }

    #[test]
    fn self_audit_checks_the_retention_seal_commitment() {
        use nexus_acp::receipt::ReceiptKind;
        let (note, directory) = witnessed_note("tenant-a", 3, [0x11; 32], 2);
        let receipt = agent_receipt_json(ReceiptKind::RetentionSeal);
        let verdict = verify_receipt_self_audit(&SelfAuditInput {
            receipt: &receipt,
            note: &note,
            directory: &directory,
            min_quorum: DEFAULT_QUORUM,
            log_vkey: None,
            mldsa: None,
            anchored_root: None,
        });
        assert!(verdict.ok, "{:?}", verdict.detail);
        assert_eq!(verdict.receipt_kind, Some(13));

        // A RetentionSeal whose commitment algorithm is not HMAC-SHA-256 fails.
        // `finalOutcome` lives inside the envelope's `receipt` payload.
        let mut broken = receipt.clone();
        broken["receipt"]["finalOutcome"]["commitmentAlg"] = serde_json::json!("SHA-1");
        let verdict = verify_receipt_self_audit(&SelfAuditInput {
            receipt: &broken,
            note: &note,
            directory: &directory,
            min_quorum: DEFAULT_QUORUM,
            log_vkey: None,
            mldsa: None,
            anchored_root: None,
        });
        assert!(!verdict.ok);
        assert_eq!(
            verdict.failure,
            Some(SelfAuditFailure::RetentionSealInvalid)
        );
    }

    #[test]
    fn self_audit_rejects_a_kind_outside_the_evidence_plane() {
        use nexus_acp::receipt::ReceiptKind;
        let receipt = agent_receipt_json(ReceiptKind::Decision);
        let (note, directory) = witnessed_note("tenant-a", 1, [0x22; 32], 2);
        let verdict = verify_receipt_self_audit(&SelfAuditInput {
            receipt: &receipt,
            note: &note,
            directory: &directory,
            min_quorum: DEFAULT_QUORUM,
            log_vkey: None,
            mldsa: None,
            anchored_root: None,
        });
        assert!(!verdict.ok);
        assert!(!verdict.receipt_valid);
        assert_eq!(verdict.failure, Some(SelfAuditFailure::KindNotAllowed));
    }

    #[test]
    fn self_audit_rejects_a_tampered_receipt_signature() {
        use nexus_acp::receipt::ReceiptKind;
        let mut receipt = agent_receipt_json(ReceiptKind::ProtocolEvent);
        let signature = receipt["signatureHex"]
            .as_str()
            .expect("signature")
            .to_owned();
        let mut chars: Vec<char> = signature.chars().collect();
        let last = chars.len() - 1;
        chars[last] = if chars[last] == '0' { '1' } else { '0' };
        receipt["signatureHex"] = serde_json::json!(chars.into_iter().collect::<String>());

        let (note, directory) = witnessed_note("tenant-a", 1, [0x33; 32], 2);
        let verdict = verify_receipt_self_audit(&SelfAuditInput {
            receipt: &receipt,
            note: &note,
            directory: &directory,
            min_quorum: DEFAULT_QUORUM,
            log_vkey: None,
            mldsa: None,
            anchored_root: None,
        });
        assert!(!verdict.ok);
        assert_eq!(verdict.failure, Some(SelfAuditFailure::InvalidSignature));
    }

    #[test]
    fn self_audit_rejects_a_root_mismatch_against_the_anchored_log() {
        use nexus_acp::receipt::ReceiptKind;
        let receipt = agent_receipt_json(ReceiptKind::ProtocolEvent);
        let (note, directory) = witnessed_note("tenant-a", 7, [0x42; 32], 2);
        let verdict = verify_receipt_self_audit(&SelfAuditInput {
            receipt: &receipt,
            note: &note,
            directory: &directory,
            min_quorum: DEFAULT_QUORUM,
            log_vkey: None,
            mldsa: None,
            anchored_root: Some([0x99; 32]),
        });
        assert!(!verdict.ok);
        assert!(verdict.receipt_valid, "the receipt itself is still valid");
        assert_eq!(verdict.failure, Some(SelfAuditFailure::RootMismatch));
        assert_eq!(
            verdict.quorum.failure,
            Some(QuorumFailure::CheckpointMismatch)
        );
        assert!(!verdict.quorum.witnessed);
    }

    #[test]
    fn self_audit_fails_closed_on_insufficient_quorum() {
        use nexus_acp::receipt::ReceiptKind;
        let receipt = agent_receipt_json(ReceiptKind::ProtocolEvent);
        let (note, directory) = witnessed_note("tenant-a", 7, [0x42; 32], 1);
        let verdict = verify_receipt_self_audit(&SelfAuditInput {
            receipt: &receipt,
            note: &note,
            directory: &directory,
            min_quorum: DEFAULT_QUORUM,
            log_vkey: None,
            mldsa: None,
            anchored_root: None,
        });
        assert!(!verdict.ok);
        assert!(verdict.receipt_valid);
        assert_eq!(
            verdict.quorum.failure,
            Some(QuorumFailure::InsufficientQuorum)
        );
    }

    #[test]
    fn self_audit_deduplicates_duplicate_cosignatures_from_one_witness() {
        use nexus_acp::receipt::ReceiptKind;
        let receipt = agent_receipt_json(ReceiptKind::ProtocolEvent);
        let (directory, keys) = directory();
        let body = d2_body("tenant-a", 7, [0x42; 32]);
        let mut note = CheckpointNote::unsigned(body.clone());
        // The same witness signs twice: one operator, never a quorum of two.
        note.cosignatures
            .push(signed_evidence(1, &keys[0], &body, 1_700_000_001));
        note.cosignatures
            .push(signed_evidence(1, &keys[0], &body, 1_700_000_002));
        let verdict = verify_receipt_self_audit(&SelfAuditInput {
            receipt: &receipt,
            note: &note,
            directory: &directory,
            min_quorum: DEFAULT_QUORUM,
            log_vkey: None,
            mldsa: None,
            anchored_root: None,
        });
        assert!(!verdict.ok);
        assert_eq!(
            verdict.quorum.failure,
            Some(QuorumFailure::InsufficientQuorum)
        );
        assert_eq!(verdict.quorum.operators.len(), 0);
    }

    #[test]
    fn self_audit_requires_an_mldsa_verifier_for_mldsa_cosignatures() {
        use nexus_acp::receipt::ReceiptKind;
        let receipt = agent_receipt_json(ReceiptKind::ProtocolEvent);
        let (ed_directory, ed_keys) = directory();
        let ml_dsa_key = [0x66u8; 1312];
        let body = d2_body("tenant-a", 5, [0x42; 32]);
        let witness = WitnessKey::with_ml_dsa44(
            "w-mldsa",
            "operator-mldsa",
            ed_keys[2].verifying_key().to_bytes(),
            ml_dsa_key,
        );
        let directory = WitnessDirectory {
            witnesses: vec![
                ed_directory.witnesses[0].clone(),
                ed_directory.witnesses[1].clone(),
                witness,
            ],
        };
        let note = CheckpointNote {
            version: NOTE_VERSION,
            body: body.clone(),
            log_signature: None,
            cosignatures: vec![
                signed_evidence(1, &ed_keys[0], &body, 1_700_000_001),
                signed_evidence(2, &ed_keys[1], &body, 1_700_000_002),
                CosignatureEvidence::mldsa44(
                    "w-mldsa",
                    body.clone(),
                    &ml_dsa_key,
                    1_700_000_003,
                    [0x11u8; 2420],
                ),
            ],
        };
        let verdict = verify_receipt_self_audit(&SelfAuditInput {
            receipt: &receipt,
            note: &note,
            directory: &directory,
            min_quorum: DEFAULT_QUORUM,
            log_vkey: None,
            mldsa: None,
            anchored_root: None,
        });
        assert!(!verdict.ok);
        assert_eq!(
            verdict.quorum.failure,
            Some(QuorumFailure::MlDsa44Unavailable)
        );
    }
}
