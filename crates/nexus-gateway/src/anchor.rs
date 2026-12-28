//! Anchor implementations for the ACP checkpoint port.
//!
//! These live in the composition root, never in `nexus-acp-nexus` (which
//! Sentinel links): `nexus-acp` owns the [`Anchor`] port and the pure
//! verification primitives, this module owns the external publication.

pub mod aggregator;
pub mod checkpoint_note;
pub mod double_signer;
pub mod modernizer;
pub mod transparency;
pub mod worm;

use std::path::PathBuf;
use std::sync::OnceLock;

use nexus_acp::anchor::{anchor_with_failover, AnchorStatus, TsaResponse};
use nexus_acp::spi::{Anchor, AnchorError, AnchorReceipt, Checkpoint};
use nexus_acp::{append_line_durably, encode_hex};
use prometheus::IntCounter;

/// Process-wide `anchor_pending_total` counter, registered once in the metrics registry.
static ANCHOR_PENDING_TOTAL: OnceLock<IntCounter> = OnceLock::new();
/// Persisted baseline loaded from `ops_store` on startup so totals survive restarts.
static ANCHOR_PENDING_BASE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
#[cfg(feature = "postgres")]
static OPS_PG_POOL: OnceLock<deadpool_postgres::Pool> = OnceLock::new();

/// Attaches a PostgreSQL pool so `anchor_pending_total` persists to `ops_counters`.
#[cfg(feature = "postgres")]
pub(crate) fn set_pg_pool(pool: deadpool_postgres::Pool) {
    let _ = OPS_PG_POOL.set(pool);
}

/// Seeds the persisted baseline value of `anchor_pending_total` after restart.
pub(crate) fn seed_anchor_pending_base(persisted: u64) {
    let current = ANCHOR_PENDING_TOTAL
        .get()
        .map_or(0, |counter| counter.get());
    let base = persisted.saturating_sub(current);
    ANCHOR_PENDING_BASE.fetch_max(base, std::sync::atomic::Ordering::Release);
}

/// Registers (once per process) and returns the `anchor_pending_total` counter.
///
/// It counts anchor publications that failed closed: no TSA produced a valid
/// token. A sustained increase means checkpoints are not reaching a third
/// party and the log is temporarily operator-only.
pub fn anchor_pending_counter(registry: &prometheus::Registry) -> prometheus::Result<IntCounter> {
    if let Some(counter) = ANCHOR_PENDING_TOTAL.get() {
        return Ok(counter.clone());
    }
    let counter = IntCounter::new(
        "anchor_pending_total",
        "Anchor publications that failed closed (no TSA produced a valid token).",
    )?;
    registry.register(Box::new(counter.clone()))?;
    let _ = ANCHOR_PENDING_TOTAL.set(counter.clone());
    Ok(counter)
}

/// Counts one anchor publication that failed closed on the process-wide
/// `anchor_pending_total` counter and persists it to `ops_store`.
pub(crate) fn record_anchor_pending() {
    if let Some(counter) = ANCHOR_PENDING_TOTAL.get() {
        counter.inc();
    }
    #[cfg(feature = "postgres")]
    if let Some(pool) = OPS_PG_POOL.get() {
        let store = crate::ha::pg_ops_store::PostgresOpsStore::new(pool.clone());
        if let Err(err) = store.increment_anchor_pending() {
            tracing::warn!(error = %err, "failed to persist anchor_pending_total to postgres");
        }
        return;
    }
    if let Ok(dir) = nexus_acp::hub::try_default_state_dir() {
        if let Ok(store) = crate::ops_store::OpsStore::open(&crate::ops_store::ops_store_path(&dir))
        {
            if let Err(err) = store.increment_anchor_pending() {
                tracing::warn!(error = %err, "failed to persist anchor_pending_total");
            }
        }
    }
}

/// Reads the current persisted + in-process value of `anchor_pending_total`.
#[must_use]
pub fn anchor_pending_total() -> u64 {
    ANCHOR_PENDING_BASE.load(std::sync::atomic::Ordering::Acquire)
        + ANCHOR_PENDING_TOTAL
            .get()
            .map_or(0, |counter| counter.get())
}

/// Anchors checkpoints with an RFC 3161 TSA and fails closed.
///
/// The provider parses and signs a timestamp request (transport lives with the
/// caller); the checkpoint is only reported as anchored when the returned
/// token passes the RFC 3161 five-point verification in
/// [`nexus_acp::anchor::verify_tsa_token_rfc3161`]. A pending TSA is an error,
/// never a silent unanchored success.
pub struct TsaAnchor<F> {
    provider: F,
    count_pending: bool,
}

impl<F> TsaAnchor<F> {
    /// Creates the anchor over a TSA provider closure. A fail-closed
    /// publication increments `anchor_pending_total`.
    pub fn new(provider: F) -> Self {
        Self {
            provider,
            count_pending: true,
        }
    }

    /// Same verification, but the caller owns `anchor_pending_total` (the
    /// bundle export counts a failed publication once at its own boundary).
    pub fn without_pending_counter(provider: F) -> Self {
        Self {
            provider,
            count_pending: false,
        }
    }
}

impl<F> Anchor for TsaAnchor<F>
where
    F: Fn(&[u8; 32]) -> Result<TsaResponse, &'static str> + Send + Sync,
{
    fn publish(&self, checkpoint: &Checkpoint) -> Result<AnchorReceipt, AnchorError> {
        match anchor_with_failover(checkpoint.root, std::slice::from_ref(&self.provider)) {
            AnchorStatus::Anchored { root, tsa_token } => Ok(AnchorReceipt {
                checkpoint: Checkpoint {
                    tree_size: checkpoint.tree_size,
                    root,
                },
                token: tsa_token,
            }),
            AnchorStatus::Pending { reason, .. } => {
                if self.count_pending {
                    record_anchor_pending();
                }
                Err(AnchorError(format!(
                    "the TSA could not anchor the checkpoint: {reason}"
                )))
            }
        }
    }
}

/// Anchors checkpoints durably in a local JSONL witness file.
///
/// An append-only file of published checkpoints lets an auditor detect a
/// rewritten log later, even without a remote service. Writes go through
/// [`append_line_durably`], so a published checkpoint survives a crash.
pub struct FileCheckpointAnchor {
    path: PathBuf,
}

impl FileCheckpointAnchor {
    /// Creates the anchor writing to `path`.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// The witness file this anchor appends to.
    #[must_use]
    pub fn path(&self) -> &std::path::Path {
        &self.path
    }
}

impl Anchor for FileCheckpointAnchor {
    fn publish(&self, checkpoint: &Checkpoint) -> Result<AnchorReceipt, AnchorError> {
        let line = serde_json::json!({
            "treeSize": checkpoint.tree_size,
            "root": encode_hex(&checkpoint.root),
        })
        .to_string();
        append_line_durably(&self.path, line.as_bytes())
            .map_err(|err| AnchorError(format!("cannot persist the checkpoint: {err}")))?;
        Ok(AnchorReceipt {
            checkpoint: *checkpoint,
            token: line.into_bytes(),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::*;

    fn scratch(label: &str) -> PathBuf {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "nexus-anchor-{label}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn file_anchor_appends_a_durable_line_per_checkpoint() {
        let dir = scratch("file");
        let anchor = FileCheckpointAnchor::new(dir.join("checkpoints.jsonl"));
        let first = Checkpoint {
            tree_size: 3,
            root: [7u8; 32],
        };
        let second = Checkpoint {
            tree_size: 4,
            root: [8u8; 32],
        };

        let receipt = anchor.publish(&first).expect("publishing succeeds");
        assert_eq!(receipt.checkpoint, first);
        anchor.publish(&second).expect("publishing succeeds");

        let stored = std::fs::read_to_string(anchor.path()).unwrap();
        let lines: Vec<serde_json::Value> = stored
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0]["treeSize"], 3);
        assert_eq!(lines[0]["root"], encode_hex(&[7u8; 32]));
        assert_eq!(lines[1]["treeSize"], 4);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn tsa_anchor_publishes_a_verified_token_and_fails_closed() {
        let checkpoint = Checkpoint {
            tree_size: 2,
            root: [9u8; 32],
        };
        let granted = |root: &[u8; 32]| {
            Ok(TsaResponse {
                status_granted: true,
                message_imprint: *root,
                cert_valid_now: true,
                cert_not_revoked: true,
                signature_valid: true,
                token_bytes: vec![42],
            })
        };
        let receipt = TsaAnchor::new(granted)
            .publish(&checkpoint)
            .expect("a granted token anchors");
        assert_eq!(receipt.checkpoint, checkpoint);
        assert_eq!(receipt.token, vec![42]);

        let expired = |root: &[u8; 32]| {
            Ok(TsaResponse {
                status_granted: true,
                message_imprint: *root,
                cert_valid_now: false,
                cert_not_revoked: true,
                signature_valid: true,
                token_bytes: vec![1],
            })
        };
        assert!(TsaAnchor::new(expired).publish(&checkpoint).is_err());

        let wrong_imprint = |_: &[u8; 32]| {
            Ok(TsaResponse {
                status_granted: true,
                message_imprint: [0u8; 32],
                cert_valid_now: true,
                cert_not_revoked: true,
                signature_valid: true,
                token_bytes: vec![1],
            })
        };
        assert!(TsaAnchor::new(wrong_imprint).publish(&checkpoint).is_err());
    }

    #[test]
    fn a_pending_anchor_increments_the_pending_counter() {
        let registry = prometheus::Registry::new();
        let counter = anchor_pending_counter(&registry).expect("the counter registers");
        let before = counter.get();
        let pending = |_: &[u8; 32]| Err("tsa down");
        let checkpoint = Checkpoint {
            tree_size: 1,
            root: [1u8; 32],
        };
        assert!(TsaAnchor::new(pending).publish(&checkpoint).is_err());
        assert!(
            counter.get() > before,
            "a fail-closed publication is counted"
        );
    }
}
