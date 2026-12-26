//! Landmark distribution for relying parties (F5 of SEC-DEV-SPEC00 §5).
//!
//! The gateway serves the newest MTC landmark so a client verifies a tree head
//! against the landmark it already trusts, with a per-client-class freshness
//! window, a hard `not_after` on embedded landmarks (fail-closed on expiry),
//! and a two-signature minimum for clients that cannot use landmarks at all.

use std::sync::{OnceLock, RwLock, RwLockReadGuard, RwLockWriteGuard};

use nexus_acp::mtc_leaf::{Landmark, LandmarkError, LandmarkStore};
use nexus_acp::verify_policy::SignatureSlot;

/// How often a class of client may reuse a landmark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClientClass {
    /// Human-driven tools.
    Interactive,
    /// Batch consumers.
    Batch,
    /// Long-lived devices rotated over the air.
    Iot,
}

impl ClientClass {
    /// Maximum landmark age in seconds before the client must refresh.
    #[must_use]
    pub const fn freshness_max_age(self) -> u64 {
        match self {
            Self::Interactive => 3_600,
            Self::Batch => 86_400,
            Self::Iot => 2_592_000,
        }
    }

    /// Parse the class a client announces; unknown values are `Batch`.
    #[must_use]
    pub fn parse(name: Option<&str>) -> Self {
        match name {
            Some("interactive") => Self::Interactive,
            Some("iot") => Self::Iot,
            _ => Self::Batch,
        }
    }
}

/// A landmark with a hard expiry.
#[derive(Clone, Debug)]
pub struct EmbeddedLandmark {
    /// The landmark itself.
    pub landmark: Landmark,
    /// Unix seconds after which the landmark must not be served.
    pub not_after: u64,
}

impl EmbeddedLandmark {
    /// Fail closed when expired: an expired landmark is never served.
    pub fn verify(&self, now: u64) -> Result<&Landmark, LandmarkError> {
        if now > self.not_after {
            return Err(LandmarkError::Stale);
        }
        Ok(&self.landmark)
    }
}

/// Whether a standalone tree head can be trusted: it needs two signatures.
#[must_use]
pub fn accepts_standalone(signatures: &[SignatureSlot]) -> bool {
    signatures.len() >= 2
}

/// The answer to a client's announcement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Distribution {
    /// The client already holds the newest landmark and it is still fresh.
    UpToDate,
    /// The client holds an older landmark the newest one extends.
    Update {
        /// The newest landmark.
        landmark: Landmark,
        /// Consistency proof from the client's landmark, when the server can build one.
        consistency_proof: Option<Vec<[u8; 32]>>,
    },
    /// The client has no usable landmark; serve the newest one.
    Latest(Landmark),
}

/// Snapshot of periodic landmark publication status.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct LandmarkStatus {
    /// Unix seconds when the last landmark was published.
    pub last_published_at: Option<u64>,
    /// Tree size of the last published landmark.
    pub last_tree_size: Option<u64>,
    /// Configured scheduler interval in seconds.
    pub interval_secs: Option<u64>,
    /// Per-target publication outcomes from the last scheduler tick.
    pub targets: Vec<crate::anchor::transparency::TransparencyTargetStatus>,
}

/// Landmark distribution shared by the HTTP handlers.
#[derive(Debug, Default)]
pub struct LandmarkService {
    store: RwLock<LandmarkStore>,
    embedded: RwLock<Option<EmbeddedLandmark>>,
    status: RwLock<LandmarkStatus>,
    #[cfg(feature = "postgres")]
    pg_pool: OnceLock<deadpool_postgres::Pool>,
}

impl LandmarkService {
    /// An empty service.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Attaches a PostgreSQL pool so landmark persistence and status updates
    /// write to [`crate::ha::pg_ops_store::PostgresOpsStore`].
    #[cfg(feature = "postgres")]
    pub(crate) fn set_pg_pool(&self, pool: deadpool_postgres::Pool) {
        let _ = self.pg_pool.set(pool);
    }

    fn store(&self) -> RwLockReadGuard<'_, LandmarkStore> {
        self.store
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn store_mut(&self) -> RwLockWriteGuard<'_, LandmarkStore> {
        self.store
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Record a landmark; the newest per tree size wins.
    pub fn publish(&self, landmark: Landmark) {
        self.store_mut().insert(landmark);
    }

    /// Persist a landmark and update the in-memory store.
    pub fn publish_durable(
        &self,
        landmark: Landmark,
        store_path: &std::path::Path,
    ) -> Result<(), String> {
        #[cfg(feature = "postgres")]
        if let Some(pool) = self.pg_pool.get() {
            let store = crate::ha::pg_ops_store::PostgresOpsStore::new(pool.clone());
            store.save_landmark(&landmark)?;
            self.publish(landmark);
            return Ok(());
        }
        let store = crate::ops_store::OpsStore::open(store_path)?;
        store.save_landmark(&landmark)?;
        self.publish(landmark);
        Ok(())
    }

    /// Hydrates published landmarks and status from `store_path`.
    pub fn hydrate_from(&self, store_path: &std::path::Path) -> Result<(), String> {
        let store = crate::ops_store::OpsStore::open(store_path)?;
        for lm in store.load_landmarks()? {
            self.store_mut().insert(lm);
        }
        if let Some(saved_status) = store.load_landmark_status()? {
            let mut status = self
                .status
                .write()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            *status = saved_status;
        }
        Ok(())
    }

    /// Hydrates published landmarks and status from a PostgreSQL [`PostgresOpsStore`].
    #[cfg(feature = "postgres")]
    pub fn hydrate_from_pg(
        &self,
        store: &crate::ha::pg_ops_store::PostgresOpsStore,
    ) -> Result<(), String> {
        for lm in store.load_landmarks()? {
            self.store_mut().insert(lm);
        }
        if let Some(saved_status) = store.load_landmark_status()? {
            let mut status = self
                .status
                .write()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            *status = saved_status;
        }
        Ok(())
    }

    /// Build, double-sign (Ed25519 + ML-DSA-65), and store a landmark for
    /// `checkpoint` at `signed_at`. Fails closed when no signer is configured.
    pub fn publish_signed(
        &self,
        checkpoint: &nexus_acp::spi::Checkpoint,
        signed_at: u64,
        double_signer: Option<&crate::anchor::double_signer::DoubleSigner>,
    ) -> anyhow::Result<Landmark> {
        let Some(ds) = double_signer else {
            anyhow::bail!("refusing to publish unsigned landmark: DoubleSigner is not configured");
        };
        let signatures = ds.sign(checkpoint, signed_at)?.signatures;
        let landmark = Landmark {
            tree_size: checkpoint.tree_size,
            root: checkpoint.root,
            fetched_at: signed_at,
            signatures,
        };
        self.publish(landmark.clone());
        Ok(landmark)
    }

    /// Record publication outcomes from a scheduler tick.
    pub fn record_status(
        &self,
        published_at: u64,
        tree_size: u64,
        interval_secs: u64,
        targets: Vec<crate::anchor::transparency::TransparencyTargetStatus>,
    ) {
        let mut status = self
            .status
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        status.last_published_at = Some(published_at);
        status.last_tree_size = Some(tree_size);
        status.interval_secs = Some(interval_secs);
        status.targets = targets;
        let snapshot = status.clone();
        drop(status);
        #[cfg(feature = "postgres")]
        if let Some(pool) = self.pg_pool.get() {
            let store = crate::ha::pg_ops_store::PostgresOpsStore::new(pool.clone());
            if let Err(err) = store.save_landmark_status(&snapshot) {
                tracing::warn!(error = %err, "failed to persist landmark status to postgres");
            }
            return;
        }
        if let Ok(dir) = nexus_acp::hub::try_default_state_dir() {
            if let Ok(store) =
                crate::ops_store::OpsStore::open(&crate::ops_store::ops_store_path(&dir))
            {
                if let Err(err) = store.save_landmark_status(&snapshot) {
                    tracing::warn!(error = %err, "failed to persist landmark status");
                }
            }
        }
    }

    /// Current publication status snapshot.
    #[must_use]
    pub fn status(&self) -> LandmarkStatus {
        self.status
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    /// The newest landmark.
    #[must_use]
    pub fn latest(&self) -> Option<Landmark> {
        self.store().latest().cloned()
    }

    /// The landmark at exactly `tree_size`.
    #[must_use]
    pub fn by_tree_size(&self, tree_size: u64) -> Option<Landmark> {
        self.store().get(tree_size).cloned()
    }

    /// Set the embedded landmark clients ship with.
    pub fn set_embedded(&self, embedded: EmbeddedLandmark) {
        let mut slot = self
            .embedded
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *slot = Some(embedded);
    }

    /// The embedded landmark, if any.
    #[must_use]
    pub fn embedded(&self) -> Option<EmbeddedLandmark> {
        self.embedded
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    /// Decide what to serve a client that announces `announced` at `now`.
    #[must_use]
    pub fn for_client(
        &self,
        announced: Option<u64>,
        now: u64,
        class: ClientClass,
    ) -> Option<Distribution> {
        let latest = self.latest()?;
        if let Some(announced) = announced {
            if announced == latest.tree_size && latest.is_fresh(now, class.freshness_max_age()) {
                return Some(Distribution::UpToDate);
            }
            if announced < latest.tree_size {
                return Some(Distribution::Update {
                    landmark: latest,
                    consistency_proof: None,
                });
            }
        }
        Some(Distribution::Latest(latest))
    }
}

/// The process-wide landmark service the HTTP handlers read.
pub fn service() -> &'static LandmarkService {
    static SERVICE: OnceLock<LandmarkService> = OnceLock::new();
    SERVICE.get_or_init(|| {
        let svc = LandmarkService::new();
        if let Ok(dir) = nexus_acp::hub::try_default_state_dir() {
            if let Err(err) = svc.hydrate_from(&crate::ops_store::ops_store_path(&dir)) {
                tracing::warn!(error = %err, "failed to hydrate landmarks from ops store");
            }
        }
        svc
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_acp::mtc_leaf::{verify_landmark, LandmarkStore};
    use nexus_acp::verify_policy::{AlgorithmId, VerifyPolicy};

    fn landmark(tree_size: u64, fetched_at: u64) -> Landmark {
        Landmark {
            tree_size,
            root: [tree_size as u8; 32],
            fetched_at,
            signatures: vec![SignatureSlot {
                alg: AlgorithmId::MlDsa65.code(),
                key_id: [7u8; 32],
                signed_at: fetched_at,
                bytes: vec![8u8; 16],
            }],
        }
    }

    #[test]
    fn freshness_windows_differ_per_client_class() {
        assert!(
            ClientClass::Interactive.freshness_max_age() < ClientClass::Batch.freshness_max_age()
        );
        assert!(ClientClass::Batch.freshness_max_age() < ClientClass::Iot.freshness_max_age());
        assert_eq!(ClientClass::parse(Some("iot")), ClientClass::Iot);
        assert_eq!(ClientClass::parse(Some("nonsense")), ClientClass::Batch);
    }

    #[test]
    fn an_expired_embedded_landmark_is_never_served() {
        let embedded = EmbeddedLandmark {
            landmark: landmark(5, 1_000),
            not_after: 2_000,
        };
        assert!(embedded.verify(2_000).is_ok());
        assert_eq!(embedded.verify(2_001), Err(LandmarkError::Stale));
    }

    #[test]
    fn a_standalone_tree_head_needs_two_signatures() {
        let slot = SignatureSlot {
            alg: AlgorithmId::Ed25519.code(),
            key_id: [1u8; 32],
            signed_at: 0,
            bytes: vec![2u8; 8],
        };
        assert!(!accepts_standalone(std::slice::from_ref(&slot)));
        assert!(accepts_standalone(&[slot.clone(), slot]));
    }

    #[test]
    fn distribution_follows_the_announcement_and_the_clock() {
        let service = LandmarkService::new();
        assert_eq!(service.for_client(None, 0, ClientClass::Batch), None);
        service.publish(landmark(5, 1_000));

        assert_eq!(
            service.for_client(None, 1_010, ClientClass::Batch),
            Some(Distribution::Latest(landmark(5, 1_000)))
        );
        assert_eq!(
            service.for_client(Some(5), 1_010, ClientClass::Interactive),
            Some(Distribution::UpToDate)
        );
        assert_eq!(
            service.for_client(Some(4), 1_010, ClientClass::Batch),
            Some(Distribution::Update {
                landmark: landmark(5, 1_000),
                consistency_proof: None
            })
        );
        // Stale for an interactive client even though the size matches.
        assert_eq!(
            service.for_client(Some(5), 5_000, ClientClass::Interactive),
            Some(Distribution::Latest(landmark(5, 1_000)))
        );
        assert_eq!(service.by_tree_size(5), Some(landmark(5, 1_000)));
        assert_eq!(service.by_tree_size(6), None);
    }

    #[test]
    fn the_store_exposes_the_newest_landmark() {
        let mut store = LandmarkStore::new();
        store.insert(landmark(3, 0));
        store.insert(landmark(8, 0));
        assert_eq!(store.latest().expect("latest").tree_size, 8);
    }

    #[test]
    fn a_landmark_can_be_checked_against_a_policy() {
        let policy = VerifyPolicy {
            version: 1,
            trusted_algs: vec![AlgorithmId::MlDsa65],
            min_signatures: 1,
        };
        verify_landmark(&landmark(5, 0), &policy).expect("policy accepts");
    }

    #[test]
    fn publish_signed_fails_closed_without_signer() {
        let svc = LandmarkService::new();
        let cp = nexus_acp::spi::Checkpoint {
            tree_size: 1,
            root: [0x22; 32],
        };
        let err = svc
            .publish_signed(&cp, 1_735_140_000, None)
            .expect_err("must refuse unsigned landmark");
        assert!(err.to_string().contains("unsigned landmark"));
    }
}
