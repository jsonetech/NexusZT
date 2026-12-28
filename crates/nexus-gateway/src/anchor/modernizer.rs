//! Gateway-side modernization of pre-D2 legacy checkpoint notes (Fase 5,
//! task F5-2).
//!
//! [`ModernizerService`] maps a legacy `nexus-zt.tlog/v1/` note to a D2
//! `nexus-zt.log/` checkpoint with fresh quorum signatures and persists the
//! old-to-new origin provenance in the operational store, so an auditor can
//! always trace a modernized note back to the exact legacy note it came from.
//!
//! # Flow, fail-closed
//!
//! [`ModernizerService::modernize_legacy_note`] runs strictly in this order:
//!
//! 1. **Pure mapping** — [`nexus_verify::legacy_modernize::modernize_note_text`]
//!    parses the text and requires a legacy note, then
//!    [`LegacyModernization::to_d2_body`] rebuilds the D2 body. The legacy
//!    cosignatures are deliberately not carried over (they cover a different
//!    canonical message); the D2 note gets fresh signatures instead.
//! 2. **Idempotency** — if the provenance store already maps the legacy
//!    origin, the existing mapping is returned untouched and nothing is
//!    re-published.
//! 3. **Publish** — the checkpoint goes through
//!    [`QuorumCheckpointPublisher::publish`], which enforces the
//!    distinct-operator quorum, the split-view check and a per-log checkpoint
//!    key. A quorum failure produces no note.
//! 4. **Provenance** — only after a successful publish is the
//!    `old_origin -> new_origin` row (with the SHA-256 of the original legacy
//!    note text as tamper evidence) written to [`OpsStore`]. A provenance row
//!    therefore never exists without a successfully published note; any error
//!    at any step returns `Err` with no partial state.
//!
//! # Notes
//!
//! - The provenance is keyed per legacy origin. Migrating several distinct
//!   checkpoints (different tree sizes) of the same legacy log returns the
//!   first recorded mapping for the later ones; the CLI consuming this service
//!   should migrate one note per origin per run.
//! - The legacy note text must use LF line endings: the strict note parser
//!   rejects CRLF, so a CRLF legacy file fails closed with a parse error.
//! - The service takes its witnesses and quorum at construction, mirroring
//!   how the gateway builds [`QuorumCheckpointPublisher`] today; the `F5-3`
//!   CLI supplies `LocalWitnessCosigner`s (or HTTP witnesses) from its own
//!   configuration.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use nexus_acp::encode_hex;
use nexus_acp::spi::Checkpoint;
use nexus_verify::checkpoint_note::{CheckpointNote, LEGACY_ORIGIN_PREFIX};
use nexus_verify::legacy_modernize::{modernize_note_text, LegacyModernization, ModernizeError};
use sha2::{Digest, Sha256};

use crate::anchor::checkpoint_note::{QuorumCheckpointPublisher, QuorumError, WitnessCosigner};
use crate::ops_store::OpsStore;

pub use crate::ops_store::LegacyMigrationProvenance;

/// Why a legacy note could not be modernized into a published D2 checkpoint.
#[derive(Debug, PartialEq, thiserror::Error)]
pub enum ModernizerError {
    /// The pure mapping rejected the text: malformed note, not a legacy note,
    /// or legacy fields that cannot become a D2 body.
    #[error(transparent)]
    Modernize(#[from] ModernizeError),
    /// The D2 quorum publisher rejected the note: witness configuration,
    /// insufficient quorum or a split view.
    #[error(transparent)]
    Publish(#[from] QuorumError),
    /// The migration provenance store could not be read or written.
    #[error("the migration provenance store failed: {0}")]
    Provenance(String),
}

/// The result of modernizing one legacy checkpoint note.
#[derive(Debug, Clone)]
pub struct ModernizedCheckpoint {
    /// The freshly published D2 note, or `None` when the legacy origin was
    /// already migrated and nothing was re-published.
    pub note: Option<CheckpointNote>,
    /// The persisted old-to-new origin provenance mapping.
    pub provenance: LegacyMigrationProvenance,
    /// True when the provenance already existed and no new publish happened.
    pub already_migrated: bool,
}

/// The legacy origin `nexus-zt.tlog/v1/<log id>` of a legacy log name.
///
/// This is the provenance key the service records; it is the origin a legacy
/// note carries, not the opaque D2 origin of the modernized note.
#[must_use]
pub fn legacy_origin_for(log_id: &str) -> String {
    format!("{LEGACY_ORIGIN_PREFIX}{log_id}")
}

fn sha256_hex(text: &str) -> String {
    encode_hex(&Sha256::digest(text.as_bytes()))
}

fn now_unix_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .try_into()
        .unwrap_or(i64::MAX)
}

/// Modernizes pre-D2 legacy checkpoint notes into published D2 notes with
/// durable old-to-new provenance.
///
/// Construct it with at least [`DEFAULT_QUORUM`](crate::anchor::checkpoint_note::DEFAULT_QUORUM)
/// distinct-operator witnesses and the path of the operational SQLite store
/// (`gateway-ops.sqlite3`); the publisher gets the same path so its durable
/// split-view detection and the provenance share one database.
pub struct ModernizerService {
    publisher: QuorumCheckpointPublisher,
    ops_store_path: PathBuf,
}

impl ModernizerService {
    /// Builds the service over `witnesses` and a `min_quorum` distinct-operator
    /// quorum, persisting provenance and split-view observations in the SQLite
    /// database at `ops_store_path`.
    ///
    /// # Errors
    ///
    /// Returns [`ModernizerError::Publish`] when the witness set cannot meet
    /// the quorum (fewer witnesses, duplicate ids/operators/keys, or an
    /// empty identity), mirroring [`QuorumCheckpointPublisher::new`].
    pub fn new(
        witnesses: Vec<Arc<dyn WitnessCosigner>>,
        min_quorum: usize,
        ops_store_path: PathBuf,
    ) -> Result<Self, ModernizerError> {
        let publisher = QuorumCheckpointPublisher::new(witnesses, min_quorum)
            .map_err(ModernizerError::Publish)?
            .with_ops_store(ops_store_path.clone());
        Ok(Self {
            publisher,
            ops_store_path,
        })
    }

    /// Modernizes one legacy checkpoint note: maps it to a D2 body, publishes
    /// it through the witness quorum, and records the old-to-new provenance.
    ///
    /// Re-running with the same legacy origin returns the existing provenance
    /// with [`ModernizedCheckpoint::already_migrated`] set and
    /// [`ModernizedCheckpoint::note`] `None`: nothing is re-published. The
    /// note text must use LF line endings (the strict parser rejects CRLF).
    ///
    /// # Errors
    ///
    /// Fails closed at the first problem: [`ModernizerError::Modernize`] for a
    /// malformed or non-legacy note, [`ModernizerError::Publish`] for a quorum
    /// or split-view failure, [`ModernizerError::Provenance`] for a store
    /// error. A provenance row is written only after a successful publish, so
    /// a failed call never leaves a provenance row behind.
    pub fn modernize_legacy_note(
        &mut self,
        legacy_note_text: &str,
    ) -> Result<ModernizedCheckpoint, ModernizerError> {
        // 1. Pure mapping: parse, require a legacy note, rebuild the D2 body.
        let modernization: LegacyModernization = modernize_note_text(legacy_note_text)?;
        let d2_body = modernization.to_d2_body()?;

        // 2. Idempotency: an existing provenance mapping short-circuits the
        //    publish; the legacy origin is the provenance key.
        let old_origin = legacy_origin_for(&modernization.log_id);
        let store = OpsStore::open(&self.ops_store_path).map_err(ModernizerError::Provenance)?;
        if let Some(existing) = store
            .load_legacy_migration_provenance(&old_origin)
            .map_err(ModernizerError::Provenance)?
        {
            tracing::debug!(
                old_origin = %old_origin,
                new_origin = %existing.new_origin,
                "legacy note already migrated; returning the existing provenance"
            );
            return Ok(ModernizedCheckpoint {
                note: None,
                provenance: existing,
                already_migrated: true,
            });
        }

        // 3. Publish through the quorum publisher: fresh log signature and
        //    witness cosignatures over the D2 body. The publisher derives the
        //    opaque origin from the legacy log id itself; the mapped body from
        //    step 1 carries the same source checkpoint.
        let checkpoint = Checkpoint {
            tree_size: d2_body.tree_size,
            root: d2_body.root,
        };
        let note = self
            .publisher
            .publish(&modernization.log_id, &checkpoint)
            .map_err(ModernizerError::Publish)?;

        // 4. Provenance last: the row only exists for a published note.
        let provenance = LegacyMigrationProvenance {
            old_origin,
            new_origin: note.body.origin.clone(),
            legacy_note_sha256: sha256_hex(legacy_note_text),
            migrated_at_ms: now_unix_ms(),
        };
        store
            .save_legacy_migration_provenance(
                &provenance.old_origin,
                &provenance.new_origin,
                &provenance.legacy_note_sha256,
                provenance.migrated_at_ms,
            )
            .map_err(ModernizerError::Provenance)?;

        Ok(ModernizedCheckpoint {
            note: Some(note),
            provenance,
            already_migrated: false,
        })
    }

    /// Reads back the provenance mapping for a legacy origin, if any.
    ///
    /// # Errors
    ///
    /// Returns [`ModernizerError::Provenance`] when the store cannot be read.
    pub fn provenance_for(
        &self,
        old_origin: &str,
    ) -> Result<Option<LegacyMigrationProvenance>, ModernizerError> {
        let store = OpsStore::open(&self.ops_store_path).map_err(ModernizerError::Provenance)?;
        store
            .load_legacy_migration_provenance(old_origin)
            .map_err(ModernizerError::Provenance)
    }

    /// Lists all recorded provenance mappings ordered by `old_origin`.
    ///
    /// # Errors
    ///
    /// Returns [`ModernizerError::Provenance`] when the store cannot be read.
    pub fn list_provenance(&self) -> Result<Vec<LegacyMigrationProvenance>, ModernizerError> {
        let store = OpsStore::open(&self.ops_store_path).map_err(ModernizerError::Provenance)?;
        store
            .load_all_legacy_migration_provenance()
            .map_err(ModernizerError::Provenance)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};

    use nexus_verify::checkpoint_note::{
        opaque_log_id, verify_note_quorum, CheckpointNote, CosignatureEvidence, NoteBody,
        WitnessDirectory, WitnessKey, LOG_ORIGIN_PREFIX,
    };

    use super::*;
    use crate::anchor::checkpoint_note::{LocalWitnessCosigner, QuorumError, DEFAULT_QUORUM};

    static NEXT: AtomicU64 = AtomicU64::new(0);

    fn scratch(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "nexus-modernizer-{label}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn witnesses(count: usize) -> Vec<Arc<dyn WitnessCosigner>> {
        (0..count)
            .map(|index| {
                let mut seed = [0u8; 32];
                seed[0] = (index + 1) as u8;
                Arc::new(LocalWitnessCosigner::new(
                    format!("w-{}", index + 1),
                    format!("org-{}", index + 1),
                    format!("https://w-{}.example", index + 1),
                    &seed,
                )) as Arc<dyn WitnessCosigner>
            })
            .collect()
    }

    fn directory_of(cosigners: &[Arc<dyn WitnessCosigner>]) -> WitnessDirectory {
        WitnessDirectory {
            witnesses: cosigners
                .iter()
                .map(|witness| {
                    WitnessKey::new(
                        witness.witness_id(),
                        witness.operator_id(),
                        witness.public_key(),
                    )
                })
                .collect(),
        }
    }

    fn service(label: &str, witness_count: usize) -> (ModernizerService, PathBuf) {
        let dir = scratch(label);
        let path = crate::ops_store::ops_store_path(&dir);
        let service =
            ModernizerService::new(witnesses(witness_count), DEFAULT_QUORUM, path.clone())
                .expect("service construction");
        (service, dir)
    }

    /// Builds a valid legacy note text (LF line endings) with `witnesses`
    /// dummy `-- ` signature lines. The mapping never verifies the legacy
    /// signatures, so structural dummy payloads suffice.
    fn legacy_note_text(
        log_id: &str,
        tree_size: u64,
        root: [u8; 32],
        witnesses: &[&str],
    ) -> String {
        let body = NoteBody::new_legacy(log_id, tree_size, root).expect("legacy body");
        let mut note = CheckpointNote::unsigned(body);
        for (index, witness) in witnesses.iter().enumerate() {
            let mut signature = [0u8; 64];
            signature[0] = index as u8 + 1;
            note.cosignatures.push(CosignatureEvidence::legacy_ed25519(
                *witness,
                note.body.clone(),
                signature,
            ));
        }
        note.to_legacy_note_text()
    }

    /// A cosigner that always fails, to exercise the runtime quorum failure.
    struct FailingCosigner {
        witness_id: String,
        operator_id: String,
        endpoint: String,
        public_key: [u8; 32],
    }

    impl WitnessCosigner for FailingCosigner {
        fn witness_id(&self) -> &str {
            &self.witness_id
        }

        fn operator_id(&self) -> &str {
            &self.operator_id
        }

        fn public_key(&self) -> [u8; 32] {
            self.public_key
        }

        fn endpoint(&self) -> &str {
            &self.endpoint
        }

        fn cosign(&self, _body: &NoteBody, _timestamp: u64) -> Result<([u8; 4], [u8; 64]), String> {
            Err("witness is offline".to_owned())
        }
    }

    #[test]
    fn a_legacy_note_is_republished_as_a_signed_d2_note_with_provenance() {
        let (mut service, dir) = service("publish", 3);
        let text = legacy_note_text("tenant-a", 7, [0x42; 32], &["legacy-w1", "legacy-w2"]);
        let result = service.modernize_legacy_note(&text).expect("modernize");
        assert!(!result.already_migrated);
        let note = result.note.expect("a fresh note is published");

        // The D2 note: opaque origin derived from the legacy log id, no
        // legacy traces, and fresh signatures from every configured witness.
        let expected_origin = format!("{LOG_ORIGIN_PREFIX}{}", opaque_log_id("tenant-a"));
        assert_eq!(note.body.origin, expected_origin);
        assert_eq!(note.body.log_id, opaque_log_id("tenant-a"));
        assert_eq!(note.body.tree_size, 7);
        assert_eq!(note.body.root, [0x42; 32]);
        assert!(!note.is_legacy());
        assert!(note.log_signature.is_some());
        assert_eq!(note.cosignatures.len(), 3);
        for cosignature in &note.cosignatures {
            assert!(!cosignature.is_legacy());
        }

        // The fresh cosignatures verify offline against the witness directory
        // (Ed25519 path) and the note is witnessed, not legacy.
        let directory = directory_of(&witnesses(3));
        let verdict = verify_note_quorum(&note, &directory, None, DEFAULT_QUORUM);
        assert!(verdict.ok, "quorum verdict: {}", verdict.detail);
        assert!(verdict.witnessed);
        assert!(!verdict.legacy);

        // The published note round-trips through the note text serialization.
        let reparsed = CheckpointNote::from_note_text(&note.to_note_text()).expect("reparse");
        assert_eq!(reparsed, note);

        // Provenance: the legacy origin maps to the opaque D2 origin, with
        // the SHA-256 of the original legacy note text as tamper evidence.
        let provenance = &result.provenance;
        assert_eq!(provenance.old_origin, "nexus-zt.tlog/v1/tenant-a");
        assert_eq!(provenance.old_origin, legacy_origin_for("tenant-a"));
        assert_eq!(provenance.new_origin, expected_origin);
        assert_eq!(provenance.legacy_note_sha256, sha256_hex(&text));
        assert!(provenance.migrated_at_ms > 0);

        // The row is readable through the service read-back API.
        let read_back = service
            .provenance_for("nexus-zt.tlog/v1/tenant-a")
            .expect("read provenance")
            .expect("provenance present");
        assert_eq!(&read_back, provenance);
        assert_eq!(service.list_provenance().expect("list").len(), 1);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn re_modernizing_the_same_note_returns_the_existing_provenance_without_republishing() {
        let (mut service, dir) = service("idempotent", 2);
        let text = legacy_note_text("tenant-b", 3, [0x11; 32], &["legacy-w1"]);
        let first = service
            .modernize_legacy_note(&text)
            .expect("first modernize");
        assert!(!first.already_migrated);

        let second = service
            .modernize_legacy_note(&text)
            .expect("second modernize");
        assert!(second.already_migrated);
        assert!(
            second.note.is_none(),
            "an idempotent re-run must not publish a fresh note"
        );
        assert_eq!(second.provenance, first.provenance);
        assert_eq!(service.list_provenance().expect("list").len(), 1);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_single_witness_configuration_fails_closed() {
        let dir = scratch("single-witness");
        let path = crate::ops_store::ops_store_path(&dir);
        let error = match ModernizerService::new(witnesses(1), DEFAULT_QUORUM, path.clone()) {
            Ok(_) => panic!("one witness cannot meet a quorum of 2"),
            Err(error) => error,
        };
        assert!(
            matches!(error, ModernizerError::Publish(QuorumError::Config(_))),
            "expected a witness configuration error, got {error:?}"
        );

        // No provenance side effects from a rejected construction.
        let store = OpsStore::open(&path).expect("open store");
        assert!(store
            .load_all_legacy_migration_provenance()
            .expect("list")
            .is_empty());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_unreachable_witness_fails_the_publish_and_writes_no_provenance() {
        let dir = scratch("failing-witness");
        let path = crate::ops_store::ops_store_path(&dir);
        let good: Arc<dyn WitnessCosigner> = Arc::new(LocalWitnessCosigner::new(
            "w-ok",
            "org-ok",
            "https://w-ok.example",
            &[9u8; 32],
        ));
        let bad: Arc<dyn WitnessCosigner> = Arc::new(FailingCosigner {
            witness_id: "w-bad".to_owned(),
            operator_id: "org-bad".to_owned(),
            endpoint: "https://w-bad.example".to_owned(),
            public_key: [8u8; 32],
        });
        let mut service = ModernizerService::new(vec![good, bad], DEFAULT_QUORUM, path.clone())
            .expect("service construction");

        let text = legacy_note_text("tenant-c", 5, [0x22; 32], &[]);
        let error = service
            .modernize_legacy_note(&text)
            .expect_err("the quorum fails with one reachable witness");
        assert_eq!(
            error,
            ModernizerError::Publish(QuorumError::InsufficientQuorum { got: 1, need: 2 })
        );

        // Fail-closed: a failed publish leaves no provenance row behind.
        let store = OpsStore::open(&path).expect("open store");
        assert!(store
            .load_all_legacy_migration_provenance()
            .expect("list")
            .is_empty());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_d2_note_is_rejected_as_not_legacy_and_malformed_text_fails_closed() {
        let (mut service, dir) = service("not-legacy", 2);

        // A D2 note is not a legacy note: the mapping error passes through.
        let d2_body = NoteBody::new_opaque_from_log("tenant-d", 9, [0x33; 32]).expect("d2 body");
        let d2_text = CheckpointNote::unsigned(d2_body).to_note_text();
        assert_eq!(
            service
                .modernize_legacy_note(&d2_text)
                .expect_err("a D2 note is not legacy"),
            ModernizerError::Modernize(ModernizeError::NotLegacyNote)
        );

        // Malformed text fails closed as a parse failure.
        assert!(matches!(
            service
                .modernize_legacy_note("garbage")
                .expect_err("malformed text"),
            ModernizerError::Modernize(ModernizeError::ParseFailure(_))
        ));

        // Neither rejection wrote provenance.
        assert!(service.list_provenance().expect("list").is_empty());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_unsigned_legacy_note_modernizes_too() {
        let (mut service, dir) = service("unsigned-legacy", 2);
        let body = NoteBody::new_legacy("tenant-e", 1, [0x44; 32]).expect("legacy body");
        let text = CheckpointNote::unsigned(body).to_note_text();

        let result = service.modernize_legacy_note(&text).expect("modernize");
        assert!(!result.already_migrated);
        let note = result.note.expect("published");
        assert!(!note.is_legacy());
        assert_eq!(note.body.origin, result.provenance.new_origin);
        assert_eq!(result.provenance.old_origin, "nexus-zt.tlog/v1/tenant-e");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
