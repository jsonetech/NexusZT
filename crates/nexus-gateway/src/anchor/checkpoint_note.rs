//! C2SP `tlog-checkpoint` note publisher with a 2-of-3 distinct-operator
//! witness cosignature quorum (F5, BLUEPRINT v3.0 §2 and §8).
//!
//! A witness is only independent when it belongs to a distinct operator with
//! its own key pair. This module enforces that at construction time (duplicate
//! `witness_id`, `operator_id` or public key is rejected) and at publication
//! time (at least `min_quorum` valid Ed25519 cosignatures from distinct
//! operators over the *exact* canonical note body are required before a
//! checkpoint is accepted). Nothing is published on a short quorum, and a
//! split view — two witnesses signing different roots for the same origin and
//! tree size — fails closed.
//!
//! # Note format (`nexus-zt.tlog/v1`)
//!
//! ```text
//! nexus-zt.tlog/v1/<log_id>\n
//! <tree_size>\n
//! <base64(32-byte root)>\n
//! -- <witness_id> <base64(64-byte Ed25519 cosignature)>\n
//! ...
//! ```
//!
//! The first three lines are the canonical note body signed by each witness.
//! The JSON form consumed by `nexus-verify` carries the same body and the
//! cosignatures (hex-encoded). Endpoints are configuration strings for the
//! external `tlog-witness` exchange; no network call is made by this module.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use nexus_acp::encode_hex;
use nexus_acp::spi::{AnchorReceipt, Checkpoint};
use nexus_crypto::{verify_ed25519_receipt, Ed25519ReceiptSigner};
use serde::{Deserialize, Serialize};

use crate::bundle::CheckpointPublisher;

/// Version prefix of the checkpoint note's origin line.
pub const ORIGIN_PREFIX: &str = "nexus-zt.tlog/v1/";
/// Version of the note format.
pub const NOTE_VERSION: u32 = 1;
/// F5's required quorum: 2 of 3 distinct operators.
pub const DEFAULT_QUORUM: usize = 2;

/// Witness ids grouped by the root they signed for one `(origin, tree_size)`.
type WitnessesByRoot<'a> = BTreeMap<[u8; 32], Vec<&'a str>>;
/// Cosignatures grouped by `(origin, tree_size)` and then by root.
type CosignaturesBySize<'a> = BTreeMap<(String, u64), WitnessesByRoot<'a>>;

/// Why a checkpoint note could not be accepted.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum QuorumError {
    /// A witness id, operator or key was duplicated in the configuration.
    #[error("witness configuration is invalid: {0}")]
    Config(String),
    /// The log id cannot be used in a canonical origin line.
    #[error("invalid log id in checkpoint note: {0}")]
    InvalidLogId(String),
    /// Fewer than the required number of distinct operators cosigned.
    #[error("witness quorum not met: {0} distinct operators, need {need}", got)]
    InsufficientQuorum {
        /// Number of distinct operators that cosigned the body.
        got: usize,
        /// Required quorum.
        need: usize,
    },
    /// Valid cosignatures for the same origin and tree_size disagree on root.
    #[error("split view detected for {log_id} at tree_size {tree_size}: {detail}")]
    SplitView {
        /// The log whose witnesses disagreed.
        log_id: String,
        /// The tree size with conflicting roots.
        tree_size: u64,
        /// Human-readable detail.
        detail: String,
    },
    /// A witness cosignature did not verify strictly.
    #[error("witness {witness_id} produced an invalid cosignature")]
    InvalidSignature {
        /// The witness whose signature failed.
        witness_id: String,
    },
}

/// Canonical three-line note body signed by witnesses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteBody {
    /// `nexus-zt.tlog/v1/<log_id>`.
    pub origin: String,
    /// Log identifier.
    pub log_id: String,
    /// Number of leaves committed by the checkpoint.
    pub tree_size: u64,
    /// RFC 9162 root.
    pub root: [u8; 32],
}

impl NoteBody {
    /// Builds a canonical body for `log_id`, rejecting unsafe origin characters.
    ///
    /// # Errors
    ///
    /// Returns [`QuorumError::InvalidLogId`] when `log_id` is empty or holds
    /// whitespace or control characters.
    pub fn new(log_id: &str, tree_size: u64, root: [u8; 32]) -> Result<Self, QuorumError> {
        if log_id.is_empty()
            || !log_id
                .bytes()
                .all(|b| b.is_ascii_graphic() && b != b' ' && b != b'\n' && b != b'\r')
        {
            return Err(QuorumError::InvalidLogId(log_id.to_owned()));
        }
        Ok(Self {
            origin: format!("{ORIGIN_PREFIX}{log_id}"),
            log_id: log_id.to_owned(),
            tree_size,
            root,
        })
    }

    /// The exact UTF-8 bytes every witness signs.
    #[must_use]
    pub fn canonical_text(&self) -> String {
        format!(
            "{}\n{}\n{}\n",
            self.origin,
            self.tree_size,
            b64_encode(&self.root)
        )
    }
}

/// One witness cosignature attached to a [`NoteBody`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Cosignature {
    /// Witness name on the `-- <name> <sig>` line.
    pub witness_id: String,
    /// Operator identity that controls this witness.
    pub operator_id: String,
    /// 32-byte Ed25519 public key (hex in JSON).
    #[serde(with = "hex32")]
    pub public_key: [u8; 32],
    /// 64-byte Ed25519 cosignature over `body.canonical_text()` (hex in JSON).
    #[serde(with = "hex64")]
    pub signature: [u8; 64],
}

/// A signed checkpoint note in C2SP text form plus its structured evidence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublishedNote {
    /// Version of the note format.
    pub version: u32,
    /// The canonical body.
    pub body: NoteBody,
    /// Verified cosignatures (at least `min_quorum` distinct operators).
    pub cosignatures: Vec<Cosignature>,
}

impl PublishedNote {
    /// C2SP `tlog-checkpoint` text form (body + `-- <name> <base64>` lines).
    #[must_use]
    pub fn to_note_text(&self) -> String {
        let mut text = self.body.canonical_text();
        for signature in &self.cosignatures {
            text.push_str(&format!(
                "-- {} {}\n",
                signature.witness_id,
                b64_encode(&signature.signature)
            ));
        }
        text
    }

    /// The JSON form consumed by `nexus-verify` for offline quorum checking.
    #[must_use]
    pub fn to_verifier_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".to_owned())
    }

    /// Parses a C2SP signed note text and verifies every cosignature offline
    /// against `witnesses`, requiring `min_quorum` distinct operators.
    ///
    /// # Errors
    ///
    /// Returns [`QuorumError`] for a malformed body/signature line, an unknown
    /// witness, an invalid signature or an unmet quorum.
    pub fn parse_note_text(
        text: &str,
        witnesses: &[Arc<dyn WitnessCosigner>],
        min_quorum: usize,
    ) -> Result<Self, QuorumError> {
        let mut lines = text.lines();
        let origin = lines
            .next()
            .ok_or_else(|| QuorumError::Config("missing origin line".to_owned()))?;
        let size_line = lines
            .next()
            .ok_or_else(|| QuorumError::Config("missing tree_size line".to_owned()))?;
        let root_line = lines
            .next()
            .ok_or_else(|| QuorumError::Config("missing root line".to_owned()))?;
        let log_id = origin.strip_prefix(ORIGIN_PREFIX).ok_or_else(|| {
            QuorumError::Config(format!("unsupported checkpoint origin {origin:?}"))
        })?;
        let tree_size = size_line
            .parse::<u64>()
            .map_err(|error| QuorumError::Config(format!("bad tree_size: {error}")))?;
        let root_bytes = b64_decode(root_line)
            .map_err(|error| QuorumError::Config(format!("bad root base64: {error}")))?;
        let root: [u8; 32] = root_bytes.try_into().map_err(|v: Vec<u8>| {
            QuorumError::Config(format!("root is {} bytes, expected 32", v.len()))
        })?;
        let body = NoteBody::new(log_id, tree_size, root)?;
        let mut cosignatures = Vec::new();
        let mut operators = BTreeSet::new();
        for line in lines {
            if line.is_empty() {
                continue;
            }
            let rest = line.strip_prefix("-- ").ok_or_else(|| {
                QuorumError::Config(format!("unexpected cosignature line {line:?}"))
            })?;
            let (witness_id, encoded) = rest
                .split_once(' ')
                .ok_or_else(|| QuorumError::Config("signature line lacks space".to_owned()))?;
            let witness = witnesses
                .iter()
                .find(|witness| witness.witness_id() == witness_id)
                .ok_or_else(|| QuorumError::Config(format!("unknown witness {witness_id}")))?;
            let bytes = b64_decode(encoded)
                .map_err(|error| QuorumError::Config(format!("bad signature base64: {error}")))?;
            let signature: [u8; 64] = bytes.try_into().map_err(|v: Vec<u8>| {
                QuorumError::Config(format!("signature is {} bytes, expected 64", v.len()))
            })?;
            verify_ed25519_receipt(
                &witness.public_key(),
                body.canonical_text().as_bytes(),
                &signature,
            )
            .map_err(|_| QuorumError::InvalidSignature {
                witness_id: witness_id.to_owned(),
            })?;
            operators.insert(witness.operator_id().to_owned());
            cosignatures.push(Cosignature {
                witness_id: witness_id.to_owned(),
                operator_id: witness.operator_id().to_owned(),
                public_key: witness.public_key(),
                signature,
            });
        }
        if operators.len() < min_quorum {
            return Err(QuorumError::InsufficientQuorum {
                got: operators.len(),
                need: min_quorum,
            });
        }
        Ok(Self {
            version: NOTE_VERSION,
            body,
            cosignatures,
        })
    }
}

/// A witness cosigner: signs the canonical note body with its own Ed25519 key.
///
/// `endpoint` names the configured `tlog-witness` endpoint (a URL or a local
/// label). The publisher never contacts it: the local implementation signs
/// directly, and a remote `tlog-witness` adapter implements this port.
pub trait WitnessCosigner: Send + Sync {
    /// Stable witness id.
    fn witness_id(&self) -> &str;
    /// Operator identity controlling this witness.
    fn operator_id(&self) -> &str;
    /// 32-byte Ed25519 public key.
    fn public_key(&self) -> [u8; 32];
    /// Configured witness endpoint (for documentation and external exchange).
    fn endpoint(&self) -> &str;
    /// Produces a 64-byte Ed25519 cosignature over the exact note body bytes.
    ///
    /// # Errors
    ///
    /// Returns a human-readable reason when the witness cannot sign.
    fn cosign(&self, note_body: &str) -> Result<[u8; 64], String>;
}

/// A local-file witness cosigner using a distinct Ed25519 key pair.
#[derive(Debug)]
pub struct LocalWitnessCosigner {
    witness_id: String,
    operator_id: String,
    endpoint: String,
    signer: Ed25519ReceiptSigner,
}

impl LocalWitnessCosigner {
    /// Creates a cosigner from a 32-byte Ed25519 seed.
    #[must_use]
    pub fn new(
        witness_id: impl Into<String>,
        operator_id: impl Into<String>,
        endpoint: impl Into<String>,
        seed: &[u8; 32],
    ) -> Self {
        Self {
            witness_id: witness_id.into(),
            operator_id: operator_id.into(),
            endpoint: endpoint.into(),
            signer: Ed25519ReceiptSigner::from_bytes(seed),
        }
    }
}

impl WitnessCosigner for LocalWitnessCosigner {
    fn witness_id(&self) -> &str {
        &self.witness_id
    }

    fn operator_id(&self) -> &str {
        &self.operator_id
    }

    fn public_key(&self) -> [u8; 32] {
        self.signer.public_key_bytes()
    }

    fn endpoint(&self) -> &str {
        &self.endpoint
    }

    fn cosign(&self, note_body: &str) -> Result<[u8; 64], String> {
        Ok(self.signer.sign(note_body.as_bytes()))
    }
}

/// Publisher requiring a distinct-operator cosignature quorum before accepting
/// a checkpoint note, with split-view detection across publications.
pub struct QuorumCheckpointPublisher {
    witnesses: Vec<Arc<dyn WitnessCosigner>>,
    min_quorum: usize,
    /// `(origin, tree_size) -> root` seen so far, for split-view detection.
    seen: BTreeMap<(String, u64), [u8; 32]>,
    /// Accepted notes, keyed by `(origin, tree_size, root)`.
    published: BTreeMap<(String, u64, [u8; 32]), PublishedNote>,
    /// Note produced by the latest successful publication, for bundle export.
    last_note: Option<String>,
}

impl QuorumCheckpointPublisher {
    /// Builds a publisher over `witnesses`, rejecting duplicate identities or
    /// keys and requiring at least `min_quorum` witnesses.
    ///
    /// # Errors
    ///
    /// Returns [`QuorumError::Config`] if fewer than `min_quorum` witnesses are
    /// configured or any `witness_id`, `operator_id` or public key repeats.
    pub fn new(
        witnesses: Vec<Arc<dyn WitnessCosigner>>,
        min_quorum: usize,
    ) -> Result<Self, QuorumError> {
        if min_quorum < 2 {
            return Err(QuorumError::Config(
                "a distinct-operator quorum needs at least 2 witnesses".to_owned(),
            ));
        }
        if witnesses.len() < min_quorum {
            return Err(QuorumError::Config(format!(
                "{} witnesses configured, quorum requires {min_quorum}",
                witnesses.len()
            )));
        }
        let mut ids = BTreeSet::new();
        let mut operators = BTreeSet::new();
        let mut keys = BTreeSet::new();
        for witness in &witnesses {
            if witness.witness_id().is_empty()
                || witness.operator_id().is_empty()
                || witness.endpoint().is_empty()
            {
                return Err(QuorumError::Config(
                    "witness id, operator id and endpoint must be non-empty".to_owned(),
                ));
            }
            if !ids.insert(witness.witness_id().to_owned()) {
                return Err(QuorumError::Config(format!(
                    "duplicate witness_id {}",
                    witness.witness_id()
                )));
            }
            if !operators.insert(witness.operator_id().to_owned()) {
                return Err(QuorumError::Config(format!(
                    "duplicate operator_id {}",
                    witness.operator_id()
                )));
            }
            if !keys.insert(witness.public_key()) {
                return Err(QuorumError::Config(
                    "two witnesses share an Ed25519 key".to_owned(),
                ));
            }
        }
        Ok(Self {
            witnesses,
            min_quorum,
            seen: BTreeMap::new(),
            published: BTreeMap::new(),
            last_note: None,
        })
    }

    /// Standard 2-of-3 configuration constructor.
    ///
    /// # Errors
    ///
    /// Same as [`Self::new`].
    pub fn three_witnesses(witnesses: [Arc<dyn WitnessCosigner>; 3]) -> Result<Self, QuorumError> {
        Self::new(witnesses.to_vec(), DEFAULT_QUORUM)
    }

    /// Collects a verified cosignature from one witness for `body`.
    fn collect(&self, witness: &dyn WitnessCosigner, body: &NoteBody) -> Option<Cosignature> {
        let signature = witness.cosign(&body.canonical_text()).ok()?;
        verify_ed25519_receipt(
            &witness.public_key(),
            body.canonical_text().as_bytes(),
            &signature,
        )
        .ok()?;
        Some(Cosignature {
            witness_id: witness.witness_id().to_owned(),
            operator_id: witness.operator_id().to_owned(),
            public_key: witness.public_key(),
            signature,
        })
    }

    /// Publishes `checkpoint` for `log_id`, accepting the note only after
    /// `min_quorum` distinct operators have cosigned the exact canonical body.
    ///
    /// # Errors
    ///
    /// Returns [`QuorumError::SplitView`] if a different root was previously
    /// seen for the same `(log_id, tree_size)`, [`QuorumError::InsufficientQuorum`]
    /// when fewer than `min_quorum` distinct operators signed, or
    /// [`QuorumError::InvalidLogId`] on an unsafe log id.
    pub fn publish(
        &mut self,
        log_id: &str,
        checkpoint: &Checkpoint,
    ) -> Result<PublishedNote, QuorumError> {
        let body = NoteBody::new(log_id, checkpoint.tree_size, checkpoint.root)?;
        let seen_key = (body.origin.clone(), body.tree_size);
        if let Some(&previous) = self.seen.get(&seen_key) {
            if previous != body.root {
                return Err(QuorumError::SplitView {
                    log_id: log_id.to_owned(),
                    tree_size: body.tree_size,
                    detail: format!(
                        "root {} already witnessed, now {}",
                        encode_hex(&previous),
                        encode_hex(&body.root)
                    ),
                });
            }
        }
        let note_key = (body.origin.clone(), body.tree_size, body.root);
        if let Some(note) = self.published.get(&note_key) {
            self.last_note = Some(note.to_note_text());
            return Ok(note.clone());
        }

        let mut cosignatures = Vec::new();
        let mut operators = BTreeSet::new();
        for witness in &self.witnesses {
            if let Some(signature) = self.collect(witness.as_ref(), &body) {
                if operators.insert(signature.operator_id.clone()) {
                    cosignatures.push(signature);
                }
            }
        }
        if operators.len() < self.min_quorum {
            return Err(QuorumError::InsufficientQuorum {
                got: operators.len(),
                need: self.min_quorum,
            });
        }
        let note = PublishedNote {
            version: NOTE_VERSION,
            body,
            cosignatures,
        };
        self.seen.insert(seen_key, checkpoint.root);
        self.published.insert(note_key, note.clone());
        self.last_note = Some(note.to_note_text());
        Ok(note)
    }

    /// Reports a conflicting cosignature set as a split view.
    ///
    /// # Errors
    ///
    /// Returns [`QuorumError::SplitView`] when two cosignatures for the same
    /// `(origin, tree_size)` bind different roots.
    pub fn check_split_view(cosignatures: &[(String, NoteBody)]) -> Result<(), QuorumError> {
        let mut by_size: CosignaturesBySize<'_> = BTreeMap::new();
        for (witness_id, body) in cosignatures {
            by_size
                .entry((body.origin.clone(), body.tree_size))
                .or_default()
                .entry(body.root)
                .or_default()
                .push(witness_id.as_str());
        }
        for ((origin, size), roots) in by_size {
            if roots.len() > 1 {
                let detail = roots
                    .iter()
                    .map(|(root, witnesses)| {
                        format!("{}: {}", encode_hex(root), witnesses.join(", "))
                    })
                    .collect::<Vec<_>>()
                    .join(" | ");
                return Err(QuorumError::SplitView {
                    log_id: origin.trim_start_matches(ORIGIN_PREFIX).to_owned(),
                    tree_size: size,
                    detail,
                });
            }
        }
        Ok(())
    }

    /// The configured witness descriptions (ids, operators, endpoints).
    #[must_use]
    pub fn witness_endpoints(&self) -> Vec<(String, String, String)> {
        self.witnesses
            .iter()
            .map(|witness| {
                (
                    witness.witness_id().to_owned(),
                    witness.operator_id().to_owned(),
                    witness.endpoint().to_owned(),
                )
            })
            .collect()
    }
}

impl CheckpointPublisher for QuorumCheckpointPublisher {
    fn anchor_checkpoint(
        &mut self,
        log_id: &str,
        checkpoint: &Checkpoint,
    ) -> Result<AnchorReceipt, String> {
        let note = self
            .publish(log_id, checkpoint)
            .map_err(|error| error.to_string())?;
        Ok(AnchorReceipt {
            checkpoint: *checkpoint,
            token: note.to_note_text().into_bytes(),
        })
    }

    fn checkpoint_note(&self) -> Option<String> {
        self.last_note.clone()
    }
}

/// Strict standard base64 encoding (RFC 4648, `=` padding), no new deps.
#[must_use]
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

/// Strict standard base64 decoding.
///
/// # Errors
///
/// Returns a reason when `text` is not canonical padded standard base64.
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
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    fn cosigner(id: u8, operator: &str) -> Arc<dyn WitnessCosigner> {
        Arc::new(LocalWitnessCosigner::new(
            format!("w{id}"),
            operator.to_owned(),
            format!("https://witness-{id}.example.invalid/tlog-witness"),
            &[id; 32],
        ))
    }

    fn publisher() -> QuorumCheckpointPublisher {
        QuorumCheckpointPublisher::three_witnesses([
            cosigner(1, "operator-a"),
            cosigner(2, "operator-b"),
            cosigner(3, "operator-c"),
        ])
        .expect("3 distinct operators")
    }

    #[test]
    fn three_distinct_operators_publish_a_verifiable_note() {
        let mut publisher = publisher();
        let note = publisher
            .publish(
                "tenant-1",
                &Checkpoint {
                    tree_size: 5,
                    root: [0xaa; 32],
                },
            )
            .expect("quorum");
        assert_eq!(note.version, NOTE_VERSION);
        assert_eq!(note.cosignatures.len(), 3);
        let operators: BTreeSet<&str> = note
            .cosignatures
            .iter()
            .map(|signature| signature.operator_id.as_str())
            .collect();
        assert_eq!(operators.len(), 3);
        let text = note.to_note_text();
        assert_eq!(text.lines().count(), 6, "3 body lines + 3 signature lines");
        assert_eq!(
            b64_decode(text.lines().nth(2).expect("root line")).expect("root"),
            [0xaa; 32]
        );
        assert_eq!(publisher.witness_endpoints().len(), 3);
        let parsed = PublishedNote::parse_note_text(&text, &publisher.witnesses, DEFAULT_QUORUM)
            .expect("offline parse verifies every cosignature");
        assert_eq!(parsed, note);
    }

    #[test]
    fn two_of_three_is_enough_and_one_signature_failure_still_reaches_quorum() {
        struct FailingWitness(Arc<dyn WitnessCosigner>, AtomicUsize);
        impl WitnessCosigner for FailingWitness {
            fn witness_id(&self) -> &str {
                self.0.witness_id()
            }
            fn operator_id(&self) -> &str {
                self.0.operator_id()
            }
            fn public_key(&self) -> [u8; 32] {
                self.0.public_key()
            }
            fn endpoint(&self) -> &str {
                self.0.endpoint()
            }
            fn cosign(&self, note_body: &str) -> Result<[u8; 64], String> {
                self.1.fetch_add(1, Ordering::Relaxed);
                if self.0.witness_id() == "w3" {
                    return Err("witness offline".to_owned());
                }
                self.0.cosign(note_body)
            }
        }
        let witnesses: Vec<Arc<dyn WitnessCosigner>> = vec![
            cosigner(1, "operator-a"),
            cosigner(2, "operator-b"),
            Arc::new(FailingWitness(
                cosigner(3, "operator-c"),
                AtomicUsize::new(0),
            )),
        ];
        let mut publisher = QuorumCheckpointPublisher::new(witnesses, DEFAULT_QUORUM).expect("new");
        let note = publisher
            .publish(
                "tenant-1",
                &Checkpoint {
                    tree_size: 1,
                    root: [0x01; 32],
                },
            )
            .expect("2 of 3");
        assert_eq!(note.cosignatures.len(), 2);
    }

    #[test]
    fn a_single_witness_cannot_publish() {
        let publisher = QuorumCheckpointPublisher::new(vec![cosigner(1, "operator-a")], 2);
        assert!(publisher.is_err());
        let mut publisher = QuorumCheckpointPublisher::three_witnesses([
            cosigner(1, "operator-a"),
            cosigner(2, "operator-b"),
            cosigner(3, "operator-c"),
        ])
        .expect("config");
        // Two cosigners fail: only one operator signs, so publication fails closed.
        struct Offline(Arc<dyn WitnessCosigner>);
        impl WitnessCosigner for Offline {
            fn witness_id(&self) -> &str {
                self.0.witness_id()
            }
            fn operator_id(&self) -> &str {
                self.0.operator_id()
            }
            fn public_key(&self) -> [u8; 32] {
                self.0.public_key()
            }
            fn endpoint(&self) -> &str {
                self.0.endpoint()
            }
            fn cosign(&self, _: &str) -> Result<[u8; 64], String> {
                Err("offline".to_owned())
            }
        }
        publisher.witnesses = vec![
            cosigner(1, "operator-a"),
            Arc::new(Offline(cosigner(2, "operator-b"))),
            Arc::new(Offline(cosigner(3, "operator-c"))),
        ];
        let error = publisher
            .publish(
                "tenant-1",
                &Checkpoint {
                    tree_size: 1,
                    root: [0x02; 32],
                },
            )
            .expect_err("no quorum");
        assert_eq!(error, QuorumError::InsufficientQuorum { got: 1, need: 2 });
    }

    #[test]
    fn duplicate_operators_or_keys_are_refused_at_configuration() {
        assert!(QuorumCheckpointPublisher::three_witnesses([
            cosigner(1, "operator-a"),
            cosigner(2, "operator-a"),
            cosigner(3, "operator-c"),
        ])
        .is_err());
        assert!(QuorumCheckpointPublisher::three_witnesses([
            cosigner(1, "operator-a"),
            cosigner(1, "operator-b"),
            cosigner(3, "operator-c"),
        ])
        .is_err());
    }

    #[test]
    fn a_split_view_at_the_same_tree_size_is_detected_and_rejected() {
        let mut publisher = publisher();
        let first = Checkpoint {
            tree_size: 7,
            root: [0x42; 32],
        };
        publisher.publish("tenant-1", &first).expect("quorum");
        let forked = Checkpoint {
            tree_size: 7,
            root: [0x99; 32],
        };
        let error = publisher
            .publish("tenant-1", &forked)
            .expect_err("split view");
        assert!(matches!(error, QuorumError::SplitView { tree_size: 7, .. }));

        // Directly observed conflicting witness cosignatures are detected too.
        let body_a = NoteBody::new("tenant-1", 7, [0x42; 32]).expect("body a");
        let body_b = NoteBody::new("tenant-1", 7, [0x99; 32]).expect("body b");
        let conflicting = vec![("w1".to_owned(), body_a), ("w2".to_owned(), body_b)];
        assert!(matches!(
            QuorumCheckpointPublisher::check_split_view(&conflicting),
            Err(QuorumError::SplitView { .. })
        ));
    }

    #[test]
    fn a_retry_of_the_same_checkpoint_is_idempotent() {
        let mut publisher = publisher();
        let checkpoint = Checkpoint {
            tree_size: 4,
            root: [0x55; 32],
        };
        let first = publisher.publish("tenant-1", &checkpoint).expect("first");
        let second = publisher.publish("tenant-1", &checkpoint).expect("retry");
        assert_eq!(first, second);
    }
}
