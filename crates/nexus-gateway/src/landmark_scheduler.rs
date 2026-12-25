//! Periodic background scheduler for MTC landmark publication.

use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use nexus_acp::hub;
use nexus_acp::merkle::{leaf_hash_bytes, merkle_root};
use nexus_acp::spi::Checkpoint;
use tokio::sync::watch;

use crate::anchor::double_signer::DoubleSigner;
use crate::anchor::transparency::{TransparencyPublisher, TransparencyTargetStatus};
use crate::bundle::{leaf_canonical, read_receipts};
use crate::landmark;
use crate::tenant_scope::TenantScope;

/// Spawns a periodic task that publishes a signed landmark for the latest
/// checkpoint and fans it out to configured transparency repositories.
pub fn spawn_scheduler(
    interval_secs: u64,
    double_signer: Option<Arc<DoubleSigner>>,
    publishers: Arc<Vec<Box<dyn TransparencyPublisher>>>,
    mut shutdown: watch::Receiver<bool>,
) -> tokio::task::JoinHandle<()> {
    let interval_secs = interval_secs.max(1);
    tokio::task::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_secs(interval_secs));
        loop {
            tokio::select! {
                _ = ticker.tick() => {
                    if *shutdown.borrow() {
                        break;
                    }
                    let ds = double_signer.clone();
                    let pubs = publishers.clone();
                    let _ = tokio::task::spawn_blocking(move || {
                        run_once(interval_secs, ds.as_deref(), pubs.as_slice());
                    }).await;
                }
                res = shutdown.changed() => {
                    if res.is_err() || *shutdown.borrow() {
                        break;
                    }
                }
            }
        }
    })
}

fn all_scopes(state_dir: &std::path::Path) -> Vec<TenantScope> {
    let mut scopes = vec![TenantScope::legacy(state_dir)];
    let tenants_dir = state_dir.join(crate::tenant_scope::TENANTS_DIR);
    if let Ok(entries) = std::fs::read_dir(tenants_dir) {
        for entry in entries.flatten() {
            if !entry.file_type().is_ok_and(|t| t.is_dir()) {
                continue;
            }
            if let Some(name) = entry.file_name().to_str() {
                if let Ok(scope) = TenantScope::for_tenant(state_dir, name) {
                    scopes.push(scope);
                }
            }
        }
    }
    scopes
}

fn run_once(
    interval_secs: u64,
    double_signer: Option<&DoubleSigner>,
    publishers: &[Box<dyn TransparencyPublisher>],
) {
    let Ok(state_dir) = hub::try_default_state_dir() else {
        return;
    };
    let ops_path = crate::ops_store::ops_store_path(&state_dir);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    for scope in all_scopes(&state_dir) {
        let Ok(receipts) = read_receipts(scope.log_path()) else {
            continue;
        };
        if receipts.is_empty() {
            continue;
        }
        let mut leaves = Vec::with_capacity(receipts.len());
        let mut leaf_failed = false;
        for receipt in &receipts {
            if let Ok(bytes) = leaf_canonical(receipt) {
                leaves.push(leaf_hash_bytes(&bytes));
            } else {
                tracing::warn!(scope = %scope.label(), "skipping landmark tick: failed to canonicalize leaf");
                leaf_failed = true;
                break;
            }
        }
        if leaf_failed {
            continue;
        }
        let checkpoint = Checkpoint {
            tree_size: leaves.len() as u64,
            root: merkle_root(&leaves),
        };

        let landmark = match landmark::service().publish_signed(&checkpoint, now, double_signer) {
            Ok(lm) => lm,
            Err(err) => {
                tracing::warn!(scope = %scope.label(), error = %err, "landmark signing failed");
                continue;
            }
        };
        if let Err(err) = landmark::service().publish_durable(landmark.clone(), &ops_path) {
            tracing::warn!(scope = %scope.label(), error = %err, "failed to persist landmark");
        }

        let mut statuses = Vec::with_capacity(publishers.len());
        for publisher in publishers {
            match publisher.publish_landmark(&landmark) {
                Ok(detail) => statuses.push(TransparencyTargetStatus {
                    target: publisher.name().to_owned(),
                    ok: true,
                    detail,
                    attempted_at: now,
                }),
                Err(err) => {
                    tracing::warn!(scope = %scope.label(), target = publisher.name(), error = %err, "landmark publication failed");
                    statuses.push(TransparencyTargetStatus {
                        target: publisher.name().to_owned(),
                        ok: false,
                        detail: err,
                        attempted_at: now,
                    });
                }
            }
        }
        landmark::service().record_status(now, checkpoint.tree_size, interval_secs, statuses);
    }
}
