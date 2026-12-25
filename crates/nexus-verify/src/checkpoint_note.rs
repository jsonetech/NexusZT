//! Offline C2SP-style checkpoint note and witness quorum verification (F5).
//!
//! BLUEPRINT v3.0 §2 replaces a custom witness protocol with C2SP
//! `tlog-checkpoint` / `tlog-cosignature`, and §8 requires a 2-of-3 witness
//! quorum verifiable offline (no witness call, no operator state).
//!
//! # Note format (`nexus-zt.tlog/v1`)
//!
//! The canonical note body is three newline-terminated lines:
//!
//! ```text
//! nexus-zt.tlog/v1/<log_id>\n
//! <tree_size>\n
//! <base64(32-byte root)>\n
//! ```
//!
//! `origin` is `nexus-zt.tlog/v1/` followed by `log_id` (ASCII letters,
//! digits, `-`, `_`, `.`, `/`, no whitespace or control characters). The
//! version is carried in the origin so a future format change is explicit.
//! `tree_size` is a decimal `u64` without leading zeros. The root is standard
//! base64 of exactly 32 bytes (44 characters with `=` padding).
//!
//! A witness cosignature is Ed25519 over the exact UTF-8 bytes of that body
//! (C2SP `tlog-cosignature`: signing the canonical note ties `tree_size`,
//! `root` and `origin` together and closes the H11 unsigned-size gap).
//! A signed note appends one line per witness:
//!
//! ```text
//! -- <witness_id> <base64(64-byte Ed25519 signature)>\n
//! ```
//!
//! The signature line carries the witness name, not its public key; the
//! verifier supplies a [`WitnessDirectory`] that maps each `witness_id` to its
//! public key and operator identity. Distinct-operator quorum means **2 valid
//! cosignatures from distinct `operator_id`s AND distinct `witness_id`s AND
//! distinct public keys** over the same body. Conflicting valid cosignatures
//! for the same `(origin, tree_size)` are a split view and are rejected even
//! when a quorum exists on one side.
//!
//! This module is pure: no clock, no filesystem, no network, no unsafe code.

use std::collections::{BTreeMap, BTreeSet};

use nexus_acp::receipt::{decode_hex, encode_hex, verify_ed25519_signature};
use serde::{Deserialize, Serialize};

use crate::bundle::Bundle;
use crate::verdict::{CheckResult, Verdict, VerifyCode};

/// Version prefix of the checkpoint note's origin line.
pub const ORIGIN_PREFIX: &str = "nexus-zt.tlog/v1/";
/// Version of the note format.
pub const NOTE_VERSION: u32 = 1;
/// Default witness quorum required by BLUEPRINT v3.0 §8 (2 of 3).
pub const DEFAULT_QUORUM: usize = 2;
/// Check id of the appended offline witness-quorum check.
pub const CHECK_WITNESS_QUORUM: &str = "witness_quorum";

/// Why a note, directory or cosignature set was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuorumFailure {
    /// The note body, a signature line, or a key is malformed.
    Malformed,
    /// Two directory entries share a witness id, operator id or public key.
    DirectoryInvalid,
    /// A signature names a witness not present in the directory.
    UnknownWitness,
    /// A signature does not verify over the canonical note body.
    InvalidSignature,
    /// Fewer than `min_quorum` distinct operators cosigned the same body.
    InsufficientQuorum,
    /// Valid cosignatures disagree on the root for the same origin and size.
    SplitView,
    /// The note's size or root differs from the checkpoint being verified.
    CheckpointMismatch,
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
        }
    }
}

/// Why a note or directory could not be parsed or used.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum NoteError {
    /// The note text is not a valid `nexus-zt.tlog/v1` note.
    #[error("checkpoint note is malformed: {0}")]
    Malformed(String),
    /// The witness directory is not valid (duplicate identity or key).
    #[error("witness directory is invalid: {0}")]
    DirectoryInvalid(String),
    /// Hex, base64 or Ed25519 key/signature decoding failed.
    #[error("checkpoint note crypto is invalid: {0}")]
    Crypto(String),
}

/// Strict standard base64 encoding (RFC 4648, with `=` padding), no new deps.
fn b64_encode(bytes: &[u8]) -> String {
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
fn b64_decode(text: &str) -> Result<Vec<u8>, String> {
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
        out.push((n >> 16) as u8);
        let unused_mask = match pad {
            0 => 0,
            1 => 0x3,
            2 => 0xf,
            _ => return Err("too much padding".to_owned()),
        };
        if n & unused_mask != 0 {
            return Err("non-canonical padding bits".to_owned());
        }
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
    /// `nexus-zt.tlog/v1/<log_id>`.
    pub origin: String,
    /// Identifier of the log the checkpoint commits to.
    pub log_id: String,
    /// Number of leaves in the Merkle tree.
    pub tree_size: u64,
    /// RFC 9162 Merkle root.
    pub root: [u8; 32],
}

impl NoteBody {
    /// Builds a versioned body for `log_id`, rejecting unsafe origin characters.
    ///
    /// # Errors
    ///
    /// Returns [`NoteError::Malformed`] when `log_id` is empty or contains
    /// whitespace, control characters, or a newline.
    pub fn new(log_id: &str, tree_size: u64, root: [u8; 32]) -> Result<Self, NoteError> {
        if log_id.is_empty()
            || !log_id
                .bytes()
                .all(|b| b.is_ascii_graphic() && b != b' ' && b != b'\n' && b != b'\r')
        {
            return Err(NoteError::Malformed(
                "log_id must be non-empty ASCII without whitespace or control characters"
                    .to_owned(),
            ));
        }
        let origin = format!("{ORIGIN_PREFIX}{log_id}");
        Ok(Self {
            origin,
            log_id: log_id.to_owned(),
            tree_size,
            root,
        })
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

    /// Parses the canonical body (three lines) of a note.
    ///
    /// # Errors
    ///
    /// Returns [`NoteError::Malformed`] for a wrong origin, size or root line.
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
        let log_id = origin
            .strip_prefix(ORIGIN_PREFIX)
            .ok_or_else(|| NoteError::Malformed(format!("unsupported origin {origin:?}")))?;
        let body = Self::new(log_id, 0, [0; 32])?;
        if origin != body.origin {
            return Err(NoteError::Malformed("origin is not canonical".to_owned()));
        }
        if size_line.is_empty()
            || size_line.len() > 1 && size_line.starts_with('0')
            || !size_line.bytes().all(|b| b.is_ascii_digit())
        {
            return Err(NoteError::Malformed(format!(
                "tree_size {size_line:?} is not a canonical decimal u64"
            )));
        }
        let tree_size = size_line
            .parse::<u64>()
            .map_err(|_| NoteError::Malformed("tree_size overflows u64".to_owned()))?;
        let decoded = b64_decode(root_line)
            .map_err(|error| NoteError::Malformed(format!("root is not base64: {error}")))?;
        let root: [u8; 32] = decoded
            .try_into()
            .map_err(|v: Vec<u8>| NoteError::Malformed(format!("root is {} bytes", v.len())))?;
        Ok(Self {
            origin: origin.to_owned(),
            log_id: log_id.to_owned(),
            tree_size,
            root,
        })
    }
}

/// One witness cosignature over a [`NoteBody`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CosignatureEvidence {
    /// Witness name as carried in the `-- <name> <base64>` line.
    pub witness_id: String,
    /// The exact canonical body this witness signed.
    pub body: NoteBody,
    /// 64-byte Ed25519 signature over `body.canonical_text()` (hex in JSON).
    #[serde(with = "hex64")]
    pub signature: [u8; 64],
}

/// Trust anchor for one witness: its identity, operator and public key.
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
    /// Returns [`NoteError::DirectoryInvalid`] when two entries collide.
    pub fn validate(&self) -> Result<(), NoteError> {
        let mut ids = BTreeSet::new();
        let mut operators = BTreeSet::new();
        let mut keys = BTreeSet::new();
        for key in &self.witnesses {
            if key.witness_id.is_empty() || key.operator_id.is_empty() {
                return Err(NoteError::DirectoryInvalid(
                    "witness_id and operator_id must be non-empty".to_owned(),
                ));
            }
            if key.public_key == [0u8; 32] {
                return Err(NoteError::DirectoryInvalid(
                    "a witness public key is all zeros".to_owned(),
                ));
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
            if !keys.insert(key.public_key) {
                return Err(NoteError::DirectoryInvalid(
                    "two witnesses share a public key".to_owned(),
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
}

/// A signed note: canonical body plus one cosignature line per witness.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckpointNote {
    /// Version of the note format.
    pub version: u32,
    /// The canonical note body.
    pub body: NoteBody,
    /// Cosignatures attached to this note.
    #[serde(default)]
    pub cosignatures: Vec<CosignatureEvidence>,
}

impl CheckpointNote {
    /// Builds a note over `body` with no cosignatures yet.
    #[must_use]
    pub fn unsigned(body: NoteBody) -> Self {
        Self {
            version: NOTE_VERSION,
            body,
            cosignatures: Vec::new(),
        }
    }

    /// The C2SP-style note text (body lines followed by `-- <name> <base64>`).
    #[must_use]
    pub fn to_note_text(&self) -> String {
        let mut text = self.body.canonical_text();
        for cosignature in &self.cosignatures {
            text.push_str(&format!(
                "-- {} {}\n",
                cosignature.witness_id,
                b64_encode(&cosignature.signature)
            ));
        }
        text
    }

    /// Parses a signed note text. Signatures are checked against `directory`
    /// by [`verify_cosignatures`], not here (this only decodes the shape).
    ///
    /// # Errors
    ///
    /// Returns [`NoteError::Malformed`] for a bad body, signature line or
    /// base64 signature.
    pub fn from_note_text(text: &str) -> Result<Self, NoteError> {
        let mut lines = text.split('\n');
        let mut body_text = String::new();
        for _ in 0..3 {
            body_text.push_str(
                lines
                    .next()
                    .ok_or_else(|| NoteError::Malformed("truncated note body".to_owned()))?,
            );
            body_text.push('\n');
        }
        let body = NoteBody::parse_body(&body_text)?;
        let mut cosignatures = Vec::new();
        for line in lines {
            if line.is_empty() {
                continue;
            }
            let rest = line
                .strip_prefix("-- ")
                .ok_or_else(|| NoteError::Malformed(format!("unexpected note line {line:?}")))?;
            let (witness_id, encoded) = rest
                .split_once(' ')
                .ok_or_else(|| NoteError::Malformed("signature line lacks a space".to_owned()))?;
            if witness_id.is_empty() || witness_id.contains(char::is_whitespace) {
                return Err(NoteError::Malformed("invalid witness name".to_owned()));
            }
            let bytes = b64_decode(encoded).map_err(|error| {
                NoteError::Malformed(format!("witness signature is not base64: {error}"))
            })?;
            let signature: [u8; 64] = bytes.try_into().map_err(|v: Vec<u8>| {
                NoteError::Malformed(format!("witness signature is {} bytes", v.len()))
            })?;
            cosignatures.push(CosignatureEvidence {
                witness_id: witness_id.to_owned(),
                body: body.clone(),
                signature,
            });
        }
        Ok(Self {
            version: NOTE_VERSION,
            body,
            cosignatures,
        })
    }
}

/// Result of offline witness-quorum verification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuorumVerdict {
    /// Whether the quorum conditions all hold.
    pub ok: bool,
    /// Why it failed, or [`QuorumFailure::InsufficientQuorum`} when empty on success.
    pub failure: Option<QuorumFailure>,
    /// Distinct operators whose cosignature verified on the accepted body.
    pub operators: Vec<String>,
    /// Distinct witnesses whose cosignature verified on the accepted body.
    pub witnesses: Vec<String>,
    /// Human-readable explanation, never a silent pass.
    pub detail: String,
}

type RootSigners = BTreeMap<[u8; 32], BTreeMap<String, String>>;

/// Verifies a set of cosignature evidence offline against `directory`.
///
/// Rules, in order:
/// 1. `directory` must have distinct witness ids, operators and keys.
/// 2. Every evidence signature must name a known witness and verify strictly
///    (Ed25519 `verify_strict`) over its own `body.canonical_text()`.
/// 3. Any two validly signed bodies with the same `(origin, tree_size)` but
///    different roots are a **split view**: fail closed, even if one root has a
///    quorum.
/// 4. On the single surviving body, at least `min_quorum` distinct operators
///    (and distinct witnesses/keys) must have signed. Duplicate cosignatures
///    from the same witness count once; two witnesses of the same operator
///    count once.
#[must_use]
pub fn verify_cosignatures(
    evidence: &[CosignatureEvidence],
    directory: &WitnessDirectory,
    min_quorum: usize,
) -> QuorumVerdict {
    let fail = |failure: QuorumFailure, detail: String| QuorumVerdict {
        ok: false,
        failure: Some(failure),
        operators: Vec::new(),
        witnesses: Vec::new(),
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
    // (witness_id -> operator_id).
    let mut by_size: BTreeMap<(String, u64), RootSigners> = BTreeMap::new();
    for item in evidence {
        let Some(key) = directory.get(&item.witness_id) else {
            return fail(
                QuorumFailure::UnknownWitness,
                format!("unknown witness {}", item.witness_id),
            );
        };
        let message = item.body.canonical_text();
        if verify_ed25519_signature(&key.public_key, message.as_bytes(), &item.signature).is_err() {
            return fail(
                QuorumFailure::InvalidSignature,
                format!(
                    "witness {} did not sign the canonical note for tree_size {}",
                    item.witness_id, item.body.tree_size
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

    // All sizes have a single root; find one with a distinct-operator quorum.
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
                return QuorumVerdict {
                    ok: true,
                    failure: None,
                    operators: operators.clone(),
                    witnesses: witness_ids,
                    detail: format!(
                        "{} distinct operators ({}) cosigned {origin} at tree_size {size}, root {}",
                        operators.len(),
                        operators.join(", "),
                        encode_hex(root)
                    ),
                };
            }
        }
    }
    fail(
        QuorumFailure::InsufficientQuorum,
        format!("fewer than {min_quorum} distinct operators cosigned one checkpoint note"),
    )
}

/// Verifies a signed [`CheckpointNote`] offline, optionally binding it to the
/// `(log_id, tree_size, root)` of a bundle's checkpoint.
#[must_use]
pub fn verify_note_quorum(
    note: &CheckpointNote,
    directory: &WitnessDirectory,
    expected: Option<(&str, u64, &[u8; 32])>,
    min_quorum: usize,
) -> QuorumVerdict {
    if note.version != NOTE_VERSION {
        return QuorumVerdict {
            ok: false,
            failure: Some(QuorumFailure::Malformed),
            operators: Vec::new(),
            witnesses: Vec::new(),
            detail: format!("unsupported checkpoint note version {}", note.version),
        };
    }
    let mut verdict = verify_cosignatures(&note.cosignatures, directory, min_quorum);
    if !verdict.ok {
        return verdict;
    }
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
        }
    }
    verdict
}

/// Adds an eighth, additive `witness_quorum` check to the standard seven-check
/// [`crate::verify_bundle`] verdict, using cosignature evidence supplied with
/// the bundle. Never alters the standard verdict so existing conformance
/// vectors stay byte-identical.
#[must_use]
pub fn verify_bundle_with_quorum(
    bundle: &Bundle,
    directory: &WitnessDirectory,
    evidence: &[CosignatureEvidence],
    min_quorum: usize,
) -> Verdict {
    let mut verdict = crate::verify_bundle(bundle);
    let root = decode_hex(&bundle.root)
        .ok()
        .and_then(|bytes| <[u8; 32]>::try_from(bytes).ok());
    let mut quorum = match root {
        Some(root) => {
            let mut checked = verify_cosignatures(evidence, directory, min_quorum);
            if checked.ok {
                // The cosigned body must be the very checkpoint this bundle
                // proves (same tree size and root), not another checkpoint.
                let matches_bundle = evidence
                    .iter()
                    .any(|item| item.body.tree_size == bundle.tree_size && item.body.root == root)
                    && by_size_agrees_with_bundle(evidence, bundle.tree_size, root);
                if !matches_bundle {
                    checked.ok = false;
                    checked.failure = Some(QuorumFailure::CheckpointMismatch);
                    checked.operators.clear();
                    checked.witnesses.clear();
                    checked.detail = format!(
                        "the cosigned note does not commit to this bundle's tree_size {} and root {}",
                        bundle.tree_size,
                        encode_hex(&root)
                    );
                }
            }
            checked
        }
        None => QuorumVerdict {
            ok: false,
            failure: Some(QuorumFailure::CheckpointMismatch),
            operators: Vec::new(),
            witnesses: Vec::new(),
            detail: "the bundle checkpoint root is not readable".to_owned(),
        },
    };
    let _ = &mut quorum;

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
            "At least {min_quorum} distinct witness operators cosigned the checkpoint note offline."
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

mod hex32 {
    use serde::{de::Error as _, Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(value: &[u8; 32], serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&nexus_acp::encode_hex(value))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<[u8; 32], D::Error> {
        let text = String::deserialize(deserializer)?;
        let bytes = nexus_acp::receipt::decode_hex(&text).map_err(D::Error::custom)?;
        bytes
            .try_into()
            .map_err(|_| D::Error::custom("expected 32 bytes"))
    }
}

mod hex64 {
    use serde::{de::Error as _, Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(value: &[u8; 64], serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&nexus_acp::encode_hex(value))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<[u8; 64], D::Error> {
        let text = String::deserialize(deserializer)?;
        let bytes = nexus_acp::receipt::decode_hex(&text).map_err(D::Error::custom)?;
        bytes
            .try_into()
            .map_err(|_| D::Error::custom("expected 64 bytes"))
    }
}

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
            .map(|(index, key)| WitnessKey {
                witness_id: format!("w{}", index + 1),
                operator_id: format!("operator-{}", index + 1),
                public_key: key.verifying_key().to_bytes(),
            })
            .collect();
        (WitnessDirectory { witnesses }, keys)
    }

    fn sign(key: &SigningKey, body: &NoteBody) -> CosignatureEvidence {
        CosignatureEvidence {
            witness_id: String::new(),
            body: body.clone(),
            signature: key.sign(body.canonical_text().as_bytes()).to_bytes(),
        }
    }

    #[test]
    fn a_note_body_is_canonical_and_round_trips() {
        let body = NoteBody::new("tenant-abc", 42, [0xab; 32]).expect("body");
        let text = body.canonical_text();
        assert_eq!(
            text,
            format!(
                "nexus-zt.tlog/v1/tenant-abc\n42\n{}\n",
                b64_encode(&[0xab; 32])
            )
        );
        assert_eq!(
            b64_decode(&b64_encode(&[0xab; 32])).expect("b64 round trip"),
            [0xab; 32]
        );
        assert_eq!(NoteBody::parse_body(&text).expect("parse"), body);
        assert!(NoteBody::new("bad id", 1, [0; 32]).is_err());
        assert!(NoteBody::parse_body("other/v1/a\n1\nAAAA\n").is_err());
        assert!(NoteBody::parse_body("nexus-zt.tlog/v1/a\n01\nAAAA\n").is_err());
    }

    #[test]
    fn two_distinct_operators_verify_offline_from_note_text() {
        let (directory, keys) = directory();
        let body = NoteBody::new("tenant-a", 7, [0x42; 32]).expect("body");
        let mut note = CheckpointNote::unsigned(body.clone());
        for (index, key) in keys.iter().take(2).enumerate() {
            let mut evidence = sign(key, &body);
            evidence.witness_id = format!("w{}", index + 1);
            note.cosignatures.push(evidence);
        }
        let text = note.to_note_text();
        let parsed = CheckpointNote::from_note_text(&text).expect("parse signed note");
        assert_eq!(parsed, note);
        let verdict = verify_note_quorum(
            &parsed,
            &directory,
            Some(("tenant-a", 7, &[0x42; 32])),
            DEFAULT_QUORUM,
        );
        assert!(verdict.ok, "{verdict:?}");
        assert_eq!(verdict.operators.len(), 2);
        assert_eq!(verdict.operators, vec!["operator-1", "operator-2"]);
    }

    #[test]
    fn one_witness_or_one_operator_cannot_form_a_quorum() {
        let (directory, keys) = directory();
        let body = NoteBody::new("tenant-a", 7, [0x42; 32]).expect("body");
        let mut first = sign(&keys[0], &body);
        first.witness_id = "w1".to_owned();
        let verdict = verify_cosignatures(&[first.clone()], &directory, DEFAULT_QUORUM);
        assert!(!verdict.ok);
        assert_eq!(verdict.failure, Some(QuorumFailure::InsufficientQuorum));

        // A valid directory forbids two witnesses sharing an operator, so a
        // two-witness same-operator claim fails at the directory boundary.
        let mut dir = directory.clone();
        dir.witnesses[1].operator_id = dir.witnesses[0].operator_id.clone();
        let mut second = sign(&keys[1], &body);
        second.witness_id = "w2".to_owned();
        let verdict = verify_cosignatures(&[first, second], &dir, DEFAULT_QUORUM);
        assert!(!verdict.ok);
        assert_eq!(verdict.failure, Some(QuorumFailure::DirectoryInvalid));
    }

    #[test]
    fn split_view_is_detected_and_rejected() {
        let (directory, keys) = directory();
        let body_a = NoteBody::new("tenant-a", 7, [0x42; 32]).expect("body");
        let body_b = NoteBody::new("tenant-a", 7, [0x99; 32]).expect("body");
        let mut first = sign(&keys[0], &body_a);
        first.witness_id = "w1".to_owned();
        let mut second = sign(&keys[1], &body_b);
        second.witness_id = "w2".to_owned();
        let mut third = sign(&keys[2], &body_a);
        third.witness_id = "w3".to_owned();
        // Even with a valid 2-of-3 quorum on root A, root B at the same size
        // means the log presented two histories: fail closed.
        let verdict = verify_cosignatures(&[first, second, third], &directory, DEFAULT_QUORUM);
        assert!(!verdict.ok);
        assert_eq!(verdict.failure, Some(QuorumFailure::SplitView));
    }

    #[test]
    fn tampered_signature_and_unknown_witness_are_rejected() {
        let (directory, keys) = directory();
        let body = NoteBody::new("tenant-a", 3, [1; 32]).expect("body");
        let mut first = sign(&keys[0], &body);
        first.witness_id = "w1".to_owned();
        let mut second = sign(&keys[1], &body);
        second.witness_id = "w2".to_owned();
        second.signature[0] ^= 0x01;
        let verdict = verify_cosignatures(&[first.clone(), second], &directory, DEFAULT_QUORUM);
        assert!(!verdict.ok);
        assert_eq!(verdict.failure, Some(QuorumFailure::InvalidSignature));

        let mut unknown = first.clone();
        unknown.witness_id = "rogue".to_owned();
        let verdict = verify_cosignatures(&[first, unknown], &directory, DEFAULT_QUORUM);
        assert_eq!(verdict.failure, Some(QuorumFailure::UnknownWitness));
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
        let body = NoteBody::new("tenant-a", 7, [0x42; 32]).expect("body");
        let mut note = CheckpointNote::unsigned(body.clone());
        for (index, key) in keys.iter().take(2).enumerate() {
            let mut evidence = sign(key, &body);
            evidence.witness_id = format!("w{}", index + 1);
            note.cosignatures.push(evidence);
        }
        let verdict = verify_note_quorum(
            &note,
            &directory,
            Some(("tenant-a", 8, &[0x42; 32])),
            DEFAULT_QUORUM,
        );
        assert!(!verdict.ok);
        assert_eq!(verdict.failure, Some(QuorumFailure::CheckpointMismatch));
    }
}
