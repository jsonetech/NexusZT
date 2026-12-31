//! Export of a self-contained anchor evidence bundle from a REAL receipt log.
//!
//! A bundle proves one receipt of a tenant's log without the log, the tenant
//! key or any installation state:
//!
//! 1. the receipt is signed: Ed25519 over `nexus-acp/receipt/v1.2\0 || canonical
//!    receipt`, checked against the public key the receipt carries;
//! 2. the receipt's canonical signed form is a leaf of the log's RFC 9162
//!    Merkle tree, walked to the checkpoint root with an inclusion proof;
//! 3. optionally, an RFC 3161 timestamp token covers the checkpoint root.
//!
//! # Files
//!
//! [`BundleExport::write`] writes the directory form:
//!
//! ```text
//! checkpoint.json            {"tree_size":N,"root":"<hex>","leaf_index":N}
//! receipt.canonical.json     canonical_strict(receipt), the bytes the signature covers
//! receipt.envelope.json      the signed envelope's fields (alg, kid, payloadSha256, publicKeyHex, signatureHex)
//! receipt.leaf.canonical.json canonical_strict(SignedReceipt), the Merkle leaf bytes
//! inclusion-proof.txt        RFC 9162 inclusion proof, one hex hash per line, bottom-up
//! root.bin                   the checkpoint root bytes (what the TSA stamps)
//! token-1.tsr                the RFC 3161 TimeStampResp, when the checkpoint was anchored
//! checkpoint.note            C2SP tlog-checkpoint note with witness cosignatures (F5)
//! ```
//!
//! `scripts/anchor/verify-bundle.sh` rebuilds `receipt.leaf.canonical.json`
//! from the envelope and the canonical receipt instead of trusting it: every
//! envelope field is either checked (kid against the key, payloadSha256 against
//! the receipt) or part of the verified signature, so the rebuilt leaf is
//! exactly the leaf the proof commits to.
//!
//! # Anchoring
//!
//! When an anchor is given, the checkpoint is published through it (the
//! production path composes [`AnchorAggregator`] with a TSA anchor) before the
//! bundle is written. A failed publication is not hidden: the bundle is
//! written unanchored, the error is reported, and `anchor_pending_total` is
//! incremented exactly once here (the TSA anchor of this path is built with
//! [`crate::anchor::TsaAnchor::without_pending_counter`] so the failure is not
//! counted twice).

use std::io::{BufRead, BufReader};
use std::path::Path;

use nexus_acp::merkle::{inclusion_proof, merkle_root};
use nexus_acp::receipt::RECEIPT_VERSION_V1_2;
use nexus_acp::receipt::{canonical_strict, verify_receipt_strict, SignedReceipt};
use nexus_acp::spi::{Anchor, AnchorReceipt, Checkpoint};
use serde_json::Value;

use crate::anchor::aggregator::{AnchorAggregator, MonotonicClock, Witness};

/// What the caller chose to prove.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReceiptSelection {
    /// The newest receipt of the log.
    Last,
    /// The receipt at this zero-based line index.
    Index(u64),
    /// The receipt whose `payload_sha256` (receipt id) is this.
    ReceiptId(String),
}

/// Why a bundle could not be exported.
#[derive(Debug, thiserror::Error)]
pub enum BundleError {
    /// The log could not be read.
    #[error("receipt log I/O: {0}")]
    Io(#[from] std::io::Error),
    /// A non-blank line of the log is not a signed receipt: the leaf sequence
    /// would be ambiguous, so nothing is exported.
    #[error("receipt log line {line} is not a signed receipt: {detail}")]
    InvalidLine {
        /// 1-based line number.
        line: usize,
        /// What the parser said.
        detail: String,
    },
    /// The log holds no receipts.
    #[error("the receipt log is empty")]
    EmptyLog,
    /// The selected index is outside the log.
    #[error("leaf index {index} is out of range for a log of {size} receipts")]
    IndexOutOfRange {
        /// Requested index.
        index: u64,
        /// Number of receipts.
        size: u64,
    },
    /// The selected receipt id is not in the log.
    #[error("no receipt with id {0} in the log")]
    UnknownReceiptId(String),
    /// The selected receipt does not verify, or is not a v1.2 receipt.
    #[error("the receipt at index {index} does not verify: {detail}")]
    ReceiptInvalid {
        /// Index of the receipt.
        index: u64,
        /// The verifier's reason.
        detail: String,
    },
    /// The log's chains do not recover (a fork, a truncation or a torn line).
    #[error("the receipt chain does not recover: {0}")]
    Chain(String),
    /// A leaf could not be computed.
    #[error("cannot compute a Merkle leaf: {0}")]
    Leaf(String),
    /// Required TSA anchoring failed closed.
    #[error("TSA checkpoint anchoring failed closed: {0}")]
    AnchorFailed(String),
}

/// One exported bundle: the receipt and the facts a verifier can decide from
/// it alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundleExport {
    /// The receipt the bundle proves.
    pub receipt: SignedReceipt,
    /// `canonical_strict(receipt)`: the bytes the Ed25519 signature covers
    /// (after the domain prefix).
    pub receipt_canonical: Vec<u8>,
    /// `canonical_strict(SignedReceipt)`: the Merkle leaf bytes.
    pub leaf_canonical: Vec<u8>,
    /// Zero-based leaf index of the receipt in the log.
    pub leaf_index: u64,
    /// Leaves in the tree (the whole log).
    pub tree_size: u64,
    /// RFC 9162 Merkle root at `tree_size`.
    pub root: [u8; 32],
    /// RFC 9162 inclusion proof for `leaf_index`.
    pub inclusion_proof: Vec<[u8; 32]>,
    /// The checkpoint the root belongs to.
    pub checkpoint: Checkpoint,
    /// The anchor token over the checkpoint, when anchoring succeeded.
    pub tsa_token: Option<Vec<u8>>,
    /// C2SP `tlog-checkpoint` note text with witness cosignatures, when the
    /// publisher produced a quorum-signed note (F5).
    pub checkpoint_note: Option<String>,
    /// Why anchoring failed, when it was requested and failed. The bundle is
    /// still written (unanchored) and `anchor_pending_total` was incremented.
    pub anchor_error: Option<String>,
}

/// Something that publishes a checkpoint externally and returns its token.
///
/// Implemented for [`AnchorAggregator`]; a test can implement it to count
/// publications or fail on purpose.
pub trait CheckpointPublisher {
    /// Publishes `checkpoint` for `log_id`, or explains why not.
    ///
    /// # Errors
    ///
    /// Returns a human-readable reason when no external publication happened.
    fn anchor_checkpoint(
        &mut self,
        log_id: &str,
        checkpoint: &Checkpoint,
    ) -> Result<AnchorReceipt, String>;

    /// The C2SP checkpoint note with witness cosignatures produced by the last
    /// successful publication, when this publisher uses a witness quorum.
    fn checkpoint_note(&self) -> Option<String> {
        None
    }
}

impl<A, W, C> CheckpointPublisher for AnchorAggregator<A, W, C>
where
    A: Anchor,
    W: Witness,
    C: MonotonicClock,
{
    fn anchor_checkpoint(
        &mut self,
        log_id: &str,
        checkpoint: &Checkpoint,
    ) -> Result<AnchorReceipt, String> {
        AnchorAggregator::publish(self, log_id, checkpoint).map_err(|error| error.to_string())
    }
}

impl ReceiptSelection {
    /// The index this selection names in `receipts`.
    fn resolve(&self, receipts: &[SignedReceipt]) -> Result<usize, BundleError> {
        let size = receipts.len() as u64;
        match self {
            Self::Last => Ok(receipts.len().saturating_sub(1)),
            Self::Index(index) => usize::try_from(*index)
                .ok()
                .filter(|index| *index < receipts.len())
                .ok_or(BundleError::IndexOutOfRange {
                    index: *index,
                    size,
                }),
            Self::ReceiptId(id) => receipts
                .iter()
                .position(|receipt| receipt.payload_sha256 == *id)
                .ok_or_else(|| BundleError::UnknownReceiptId(id.clone())),
        }
    }
}

/// Every receipt of `log_path`, in log order.
///
/// A non-blank line that is not a signed receipt is an error, never skipped:
/// the Merkle tree commits to every leaf, so an unreadable line makes the
/// leaf sequence ambiguous (the same refusal [`nexus_acp::ReceiptStore::recover_chains_anchored`]
/// makes for torn lines).
pub(crate) fn read_receipts(log_path: &Path) -> Result<Vec<SignedReceipt>, BundleError> {
    let file = std::fs::File::open(log_path)?;
    let mut receipts = Vec::new();
    let mut reader = BufReader::new(file);
    let mut raw = Vec::new();
    let mut number = 0;
    loop {
        raw.clear();
        // Bytes, not `String`: a cut can split a UTF-8 character.
        if reader.read_until(b'\n', &mut raw)? == 0 || nexus_acp::receipt::is_torn_tail(&raw) {
            break;
        }
        number += 1;
        let line = String::from_utf8_lossy(&raw);
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let signed: SignedReceipt =
            serde_json::from_str(line).map_err(|error| BundleError::InvalidLine {
                line: number,
                detail: error.to_string(),
            })?;
        receipts.push(signed);
    }
    Ok(receipts)
}

/// The canonical Merkle leaf of `signed`.
pub(crate) fn leaf_canonical(signed: &SignedReceipt) -> Result<Vec<u8>, BundleError> {
    let record =
        serde_json::to_value(signed).map_err(|error| BundleError::Leaf(error.to_string()))?;
    canonical_strict(&record).map_err(|error| BundleError::Leaf(error.to_string()))
}

/// Exports the bundle of one receipt of `log_path`.
///
/// The selected receipt is verified (strict self-consistency) and the whole
/// log's chains must recover; the Merkle tree is over every receipt of the log,
/// exactly as the gateway's own anchored recovery builds it.
///
/// `anchor` publishes the checkpoint when given. A publication failure does
/// not fail the export: [`BundleExport::anchor_error`] carries the reason and
/// `anchor_pending_total` is incremented once.
///
/// # Errors
///
/// Returns [`BundleError`] for an unreadable log, an unreadable line, an
/// invalid selection, a selected receipt that does not verify, or a log whose
/// chains do not recover.
pub fn export_bundle(
    log_path: &Path,
    log_id: &str,
    selection: &ReceiptSelection,
    anchor: Option<&mut dyn CheckpointPublisher>,
) -> Result<BundleExport, BundleError> {
    let receipts = read_receipts(log_path)?;
    if receipts.is_empty() {
        return Err(BundleError::EmptyLog);
    }
    let index = selection.resolve(&receipts)?;
    let signed = &receipts[index];
    let index_u64 = index as u64;
    if signed.receipt["v"].as_str() != Some(RECEIPT_VERSION_V1_2) {
        return Err(BundleError::ReceiptInvalid {
            index: index_u64,
            detail: format!(
                "the bundle format is v1.2 only, got {:?}",
                signed.receipt["v"]
            ),
        });
    }
    verify_receipt_strict(signed, None).map_err(|error| BundleError::ReceiptInvalid {
        index: index_u64,
        detail: error.to_string(),
    })?;
    // The tree commits to the log as a chain: refuse a log that does not
    // recover (a fork or a truncation) instead of proving a leaf of it.
    nexus_acp::ReceiptStore::new(log_path)
        .recover_chains()
        .map_err(|error| BundleError::Chain(error.to_string()))?;

    let leaves = receipts
        .iter()
        .map(|receipt| {
            let canonical = leaf_canonical(receipt)?;
            Ok(nexus_acp::merkle::leaf_hash_bytes(&canonical))
        })
        .collect::<Result<Vec<[u8; 32]>, BundleError>>()?;
    let tree_size = leaves.len() as u64;
    let root = merkle_root(&leaves);
    let proof = inclusion_proof(&leaves, index_u64).ok_or(BundleError::IndexOutOfRange {
        index: index_u64,
        size: tree_size,
    })?;
    let checkpoint = Checkpoint { tree_size, root };

    let mut tsa_token = None;
    let mut checkpoint_note = None;
    let mut anchor_error = None;
    if let Some(publisher) = anchor {
        match publisher.anchor_checkpoint(log_id, &checkpoint) {
            Ok(receipt) if receipt.checkpoint == checkpoint => {
                tsa_token = Some(receipt.token);
                checkpoint_note = publisher.checkpoint_note();
            }
            Ok(receipt) => {
                crate::anchor::record_anchor_pending();
                anchor_error = Some(format!(
                    "the anchor answered a different checkpoint ({} leaves, root {})",
                    receipt.checkpoint.tree_size,
                    nexus_acp::encode_hex(&receipt.checkpoint.root)
                ));
            }
            Err(detail) => {
                crate::anchor::record_anchor_pending();
                anchor_error = Some(detail);
            }
        }
    }

    let receipt_canonical =
        canonical_strict(&signed.receipt).map_err(|error| BundleError::Leaf(error.to_string()))?;
    let leaf_canonical = leaf_canonical(signed)?;
    Ok(BundleExport {
        receipt: signed.clone(),
        receipt_canonical,
        leaf_canonical,
        leaf_index: index_u64,
        tree_size,
        root,
        inclusion_proof: proof,
        checkpoint,
        tsa_token,
        checkpoint_note,
        anchor_error,
    })
}

/// Exports a bundle and fails closed if `tsa_anchor` is supplied and cannot
/// produce a verified anchor receipt matching the computed checkpoint.
///
/// # Errors
///
/// Returns [`BundleError`] on any export error, or [`BundleError::AnchorFailed`]
/// when `tsa_anchor` fails or answers a different checkpoint.
pub fn export_bundle_with_tsa(
    log_path: &Path,
    log_id: &str,
    selection: &ReceiptSelection,
    anchor: Option<&mut dyn CheckpointPublisher>,
    tsa_anchor: Option<&dyn nexus_acp::spi::Anchor>,
) -> Result<BundleExport, BundleError> {
    let mut export = export_bundle(log_path, log_id, selection, anchor)?;
    if let Some(tsa) = tsa_anchor {
        match tsa.publish(&export.checkpoint) {
            Ok(receipt) if receipt.checkpoint == export.checkpoint => {
                export.tsa_token = Some(receipt.token);
                export.anchor_error = None;
            }
            Ok(receipt) => {
                crate::anchor::record_anchor_pending();
                return Err(BundleError::AnchorFailed(format!(
                    "the TSA answered a different checkpoint ({} leaves, root {})",
                    receipt.checkpoint.tree_size,
                    nexus_acp::encode_hex(&receipt.checkpoint.root)
                )));
            }
            Err(err) => {
                crate::anchor::record_anchor_pending();
                return Err(BundleError::AnchorFailed(err.to_string()));
            }
        }
    }
    Ok(export)
}

impl BundleExport {
    /// Writes the bundle directory form (see the module docs) into `dir`,
    /// creating it when missing.
    ///
    /// # Errors
    ///
    /// Returns [`BundleError::Io`] if the directory or a file cannot be
    /// written.
    pub fn write(&self, dir: &Path) -> Result<(), BundleError> {
        std::fs::create_dir_all(dir)?;
        let checkpoint = format!(
            "{{\"tree_size\":{},\"root\":\"{}\",\"leaf_index\":{}}}\n",
            self.tree_size,
            nexus_acp::encode_hex(&self.root),
            self.leaf_index
        );
        std::fs::write(dir.join("checkpoint.json"), checkpoint)?;
        // The canonical files carry no trailing newline: their bytes are hashed
        // and signed exactly as written.
        std::fs::write(dir.join("receipt.canonical.json"), &self.receipt_canonical)?;
        std::fs::write(
            dir.join("receipt.leaf.canonical.json"),
            &self.leaf_canonical,
        )?;
        let envelope = format!(
            "{{\"alg\":\"{}\",\"kid\":\"{}\",\"payloadSha256\":\"{}\",\"publicKeyHex\":\"{}\",\"signatureHex\":\"{}\"}}\n",
            self.receipt.alg,
            self.receipt.kid,
            self.receipt.payload_sha256,
            self.receipt.public_key_hex,
            self.receipt.signature_hex
        );
        std::fs::write(dir.join("receipt.envelope.json"), envelope)?;
        let proof = self
            .inclusion_proof
            .iter()
            .map(|hash| format!("{}\n", nexus_acp::encode_hex(hash)))
            .collect::<Vec<String>>()
            .concat();
        std::fs::write(dir.join("inclusion-proof.txt"), proof)?;
        std::fs::write(dir.join("root.bin"), self.root)?;
        if let Some(token) = &self.tsa_token {
            std::fs::write(dir.join("token-1.tsr"), token)?;
        }
        if let Some(note) = &self.checkpoint_note {
            std::fs::write(dir.join("checkpoint.note"), note)?;
        }
        Ok(())
    }

    /// The JSON the public verifier (`POST /v1/verify`, [`crate::bundle_verify::BundleRequest`])
    /// accepts for this bundle.
    #[must_use]
    pub fn bundle_request(&self) -> Value {
        serde_json::json!({
            "receipt": self.receipt,
            "leafIndex": self.leaf_index,
            "treeSize": self.tree_size,
            "root": nexus_acp::encode_hex(&self.root),
            "inclusionProof": self
                .inclusion_proof
                .iter()
                .map(|hash| nexus_acp::encode_hex(hash))
                .collect::<Vec<_>>(),
        })
    }
}

#[cfg(test)]
mod tests {
    use nexus_acp::merkle::verify_inclusion;
    use nexus_acp::policy::Decision;
    use nexus_acp::spi::ReceiptSigner as _;
    use nexus_acp::{
        build_v1_2, sign_with_spi, DecidedBy, ReceiptBuildInput, ReceiptKind, ReceiptStore,
        ReceiptV12BuildInput, TurnCounters, Verdict, GENESIS_PREV_HASH,
    };
    use nexus_acp_nexus::{signing_key, CryptoReceiptSigner};

    use super::*;

    /// A directory with one signed receipt log of `count` receipts.
    fn log_dir(label: &str, count: usize) -> (std::path::PathBuf, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("nexus-bundle-{label}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch dir");
        let signer = CryptoReceiptSigner::new(
            signing_key::load_or_create_signer(&dir).expect("the test signing key"),
        );
        let log = dir.join("acp-receipts.jsonl");
        let store = ReceiptStore::new(&log);
        let mut previous = GENESIS_PREV_HASH.to_owned();
        for sequence in 0..count as u64 {
            let kid = signer.kid();
            let params = serde_json::json!({
                "sessionId": "attestations",
                "toolCall": { "toolCallId": format!("t-{sequence}"), "kind": "attestation" },
            });
            let verdict = Verdict {
                decision: Decision::Allow,
                option_id: None,
                rule_id: "V0.sealed_attestation",
            };
            let receipt = build_v1_2(&ReceiptV12BuildInput {
                base: ReceiptBuildInput {
                    params: &params,
                    verdict: &verdict,
                    policy_hash: "attestation",
                    counters: &TurnCounters::default(),
                    ts: "2026-12-22T00:00:00Z",
                    kid: &kid,
                    seq: sequence,
                    prev_hash: &previous,
                    decided_by: DecidedBy::Protocol,
                    final_outcome: serde_json::json!({ "kindCode": ReceiptKind::DomainAttestation.code() }),
                    breaker_open: false,
                    redaction: "hash-only",
                },
                kind: ReceiptKind::DomainAttestation,
                decision_ref: None,
                posture_ref: None,
                gap: None,
            });
            let signed = sign_with_spi(&signer, receipt).expect("sign");
            previous = signed.payload_sha256.clone();
            store.append(&signed).expect("append");
        }
        (dir, log)
    }

    #[test]
    fn an_export_proves_a_real_receipt_of_the_log() {
        let (dir, log) = log_dir("real", 5);
        let export =
            export_bundle(&log, "tenant", &ReceiptSelection::Index(2), None).expect("export");
        assert_eq!(export.tree_size, 5);
        assert_eq!(export.leaf_index, 2);
        assert_eq!(export.checkpoint.tree_size, 5);
        assert_eq!(export.checkpoint.root, export.root);
        assert!(export.tsa_token.is_none());
        assert!(export.anchor_error.is_none());

        let leaf = nexus_acp::merkle::leaf_hash_bytes(&export.leaf_canonical);
        assert!(verify_inclusion(
            &leaf,
            export.leaf_index,
            export.tree_size,
            &export.inclusion_proof,
            &export.root
        ));
        assert_eq!(
            export.receipt_canonical,
            canonical_strict(&export.receipt.receipt).expect("canonical")
        );
        // The receipt of the bundle is the selected log line.
        let stored = ReceiptStore::new(&log).read_recent(10).expect("read");
        assert_eq!(
            stored.iter().rev().nth(2).expect("third").payload_sha256,
            export.receipt.payload_sha256
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_selections_name_the_last_index_and_receipt_id() {
        let (dir, log) = log_dir("selection", 3);
        let last = export_bundle(&log, "tenant", &ReceiptSelection::Last, None).expect("export");
        assert_eq!(last.leaf_index, 2);
        let first =
            export_bundle(&log, "tenant", &ReceiptSelection::Index(0), None).expect("export");
        assert_eq!(first.leaf_index, 0);
        let by_id = export_bundle(
            &log,
            "tenant",
            &ReceiptSelection::ReceiptId(first.receipt.payload_sha256.clone()),
            None,
        )
        .expect("export");
        assert_eq!(by_id.receipt, first.receipt);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_invalid_selection_is_refused() {
        let (dir, log) = log_dir("bad-selection", 2);
        assert!(matches!(
            export_bundle(&log, "tenant", &ReceiptSelection::Index(2), None),
            Err(BundleError::IndexOutOfRange { index: 2, size: 2 })
        ));
        assert!(matches!(
            export_bundle(
                &log,
                "tenant",
                &ReceiptSelection::ReceiptId("a1".repeat(32)),
                None
            ),
            Err(BundleError::UnknownReceiptId(_))
        ));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_torn_line_refuses_the_export() {
        let (dir, log) = log_dir("torn", 2);
        let mut text = std::fs::read_to_string(&log).expect("log");
        text.push_str("{\"receipt\":{}}\n");
        std::fs::write(&log, text).expect("write");
        assert!(matches!(
            export_bundle(&log, "tenant", &ReceiptSelection::Last, None),
            Err(BundleError::InvalidLine { line: 3, .. })
        ));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_empty_log_is_refused() {
        let dir = std::env::temp_dir().join(format!("nexus-bundle-empty-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch dir");
        let log = dir.join("acp-receipts.jsonl");
        std::fs::write(&log, "\n").expect("write");
        assert!(matches!(
            export_bundle(&log, "tenant", &ReceiptSelection::Last, None),
            Err(BundleError::EmptyLog)
        ));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_written_bundle_is_the_documented_directory() {
        let (dir, log) = log_dir("write", 4);
        let export =
            export_bundle(&log, "tenant", &ReceiptSelection::Index(1), None).expect("export");
        let out = dir.join("bundle");
        export.write(&out).expect("write");

        let checkpoint = std::fs::read_to_string(out.join("checkpoint.json")).expect("checkpoint");
        assert_eq!(
            checkpoint.trim(),
            format!(
                "{{\"tree_size\":4,\"root\":\"{}\",\"leaf_index\":1}}",
                nexus_acp::encode_hex(&export.root)
            )
        );
        assert_eq!(
            std::fs::read(out.join("receipt.canonical.json")).expect("canonical"),
            export.receipt_canonical
        );
        assert_eq!(
            std::fs::read(out.join("receipt.leaf.canonical.json")).expect("leaf"),
            export.leaf_canonical
        );
        assert_eq!(
            std::fs::read(out.join("root.bin")).expect("root"),
            export.root
        );
        let envelope: Value = serde_json::from_str(
            &std::fs::read_to_string(out.join("receipt.envelope.json")).expect("envelope"),
        )
        .expect("envelope JSON");
        assert_eq!(envelope["alg"], "Ed25519");
        assert_eq!(envelope["kid"], export.receipt.kid.as_str());
        assert_eq!(
            envelope["payloadSha256"],
            export.receipt.payload_sha256.as_str()
        );
        assert_eq!(
            envelope["publicKeyHex"],
            export.receipt.public_key_hex.as_str()
        );
        assert_eq!(
            envelope["signatureHex"],
            export.receipt.signature_hex.as_str()
        );
        let proof = std::fs::read_to_string(out.join("inclusion-proof.txt")).expect("proof");
        assert_eq!(
            proof.lines().count(),
            export.inclusion_proof.len(),
            "one hash per line"
        );
        // Nothing is anchored in this export.
        assert!(!out.join("token-1.tsr").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A publisher that answers a fixed result.
    struct FakePublisher {
        calls: usize,
        outcome: Result<AnchorReceipt, String>,
    }

    impl CheckpointPublisher for FakePublisher {
        fn anchor_checkpoint(
            &mut self,
            _log_id: &str,
            checkpoint: &Checkpoint,
        ) -> Result<AnchorReceipt, String> {
            self.calls += 1;
            self.outcome.clone().map(|mut receipt| {
                receipt.checkpoint = *checkpoint;
                receipt
            })
        }
    }

    fn receipt(checkpoint: Checkpoint) -> AnchorReceipt {
        AnchorReceipt {
            checkpoint,
            token: vec![7, 8, 9],
        }
    }

    /// An anchor that grants a token for whatever checkpoint it is given.
    struct GrantedAnchor;

    impl Anchor for GrantedAnchor {
        fn publish(
            &self,
            checkpoint: &Checkpoint,
        ) -> Result<AnchorReceipt, nexus_acp::spi::AnchorError> {
            Ok(AnchorReceipt {
                checkpoint: *checkpoint,
                token: vec![9, 9],
            })
        }
    }

    #[test]
    fn the_export_publishes_through_the_anchor_aggregator() {
        use crate::anchor::aggregator::{FileWitness, StdClock};

        let (dir, log) = log_dir("aggregator", 3);
        let witness_path = dir.join("witness.jsonl");
        let mut aggregator = AnchorAggregator::new(
            GrantedAnchor,
            FileWitness::new(&witness_path),
            StdClock::new(),
        );
        let export = export_bundle(&log, "log", &ReceiptSelection::Last, Some(&mut aggregator))
            .expect("export");
        assert_eq!(export.tsa_token, Some(vec![9, 9]));
        let records = FileWitness::new(&witness_path).records().expect("records");
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].log_id, "log");
        assert_eq!(records[0].tree_size, export.tree_size);
        assert_eq!(records[0].root, nexus_acp::encode_hex(&export.root));

        // A retry of the same checkpoint is deduplicated: no second witness row.
        export_bundle(&log, "log", &ReceiptSelection::Last, Some(&mut aggregator)).expect("retry");
        assert_eq!(
            FileWitness::new(&witness_path)
                .records()
                .expect("records")
                .len(),
            1
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_anchored_export_carries_the_token_and_a_failed_one_keeps_the_bundle() {
        let (dir, log) = log_dir("anchor", 2);
        let mut publisher = FakePublisher {
            calls: 0,
            outcome: Ok(receipt(Checkpoint {
                tree_size: 0,
                root: [0; 32],
            })),
        };
        let export = export_bundle(
            &log,
            "tenant",
            &ReceiptSelection::Last,
            Some(&mut publisher),
        )
        .expect("export");
        assert_eq!(publisher.calls, 1);
        assert_eq!(export.tsa_token, Some(vec![7, 8, 9]));
        assert!(export.anchor_error.is_none());

        let mut failing = FakePublisher {
            calls: 0,
            outcome: Err("tsa unreachable".to_owned()),
        };
        let export = export_bundle(&log, "tenant", &ReceiptSelection::Last, Some(&mut failing))
            .expect("an anchor failure still exports");
        assert_eq!(failing.calls, 1);
        assert_eq!(export.tsa_token, None);
        assert_eq!(export.anchor_error.as_deref(), Some("tsa unreachable"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_bundle_request_is_the_public_verifier_shape() {
        let (dir, log) = log_dir("request", 3);
        let export =
            export_bundle(&log, "tenant", &ReceiptSelection::Index(1), None).expect("export");
        let request = export.bundle_request();
        let parsed: crate::bundle_verify::BundleRequest =
            serde_json::from_value(request.clone()).expect("the verifier reads it");
        assert_eq!(parsed.leaf_index, 1);
        assert_eq!(parsed.tree_size, 3);
        assert_eq!(parsed.root, nexus_acp::encode_hex(&export.root));
        let verdict = crate::bundle_verify::verify_bundle(&parsed);
        assert!(verdict.valid, "{verdict:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
