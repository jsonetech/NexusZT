// SPDX-License-Identifier: Apache-2.0
//! NEXUS adapters implementing `nexus-acp` SPI ports.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod aat_projector;
pub mod anchor;
pub mod correlation;
pub mod lease;
pub mod signing_key;
pub mod uow;

pub use correlation::{CorrelationStore, TraceJoinRow};

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use nexus_acp::{
    append_line_durably, compute_kid, BudgetState, BudgetView, ReceiptSigner, ReceiptSink, Scope,
    SignError, SignedReceipt, SinkError,
};
use nexus_crypto::Ed25519ReceiptSigner;
use rusqlite::Connection;

use crate::lease::{claim_lease, fenced_append, init_schema, restore_chain, snapshot_chain};

const LEASE_TTL_MS: i64 = 5_000;
static NEXT_OWNER: AtomicU64 = AtomicU64::new(0);

fn lease_db_path(receipt_path: &std::path::Path) -> PathBuf {
    let mut path = receipt_path.as_os_str().to_owned();
    path.push(".leases.sqlite3");
    PathBuf::from(path)
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as i64)
        .unwrap_or(0)
}

fn new_owner() -> String {
    format!(
        "nexus-acp-proxy:{}:{}",
        std::process::id(),
        NEXT_OWNER.fetch_add(1, Ordering::SeqCst)
    )
}

/// Static [`BudgetView`] for standalone or test runs without a live budget guard.
#[derive(Debug, Clone, Copy)]
pub struct StaticBudgetView {
    /// Total ceiling units.
    pub ceiling_units: u64,
}

impl Default for StaticBudgetView {
    fn default() -> Self {
        Self {
            ceiling_units: 1_000_000,
        }
    }
}

impl BudgetView for StaticBudgetView {
    async fn snapshot(&self, _scope: Scope<'_>) -> BudgetState {
        BudgetState::Available {
            ceiling_units: self.ceiling_units,
            spent_units: 0,
        }
    }
}

/// [`ReceiptSigner`] adapter wrapping [`nexus_crypto::Ed25519ReceiptSigner`].
#[derive(Debug)]
pub struct CryptoReceiptSigner {
    inner: Ed25519ReceiptSigner,
    kid: String,
}

impl CryptoReceiptSigner {
    /// Wraps `inner` and precomputes its 16-char hex `kid`.
    #[must_use]
    pub fn new(inner: Ed25519ReceiptSigner) -> Self {
        let pk = inner.public_key_bytes();
        let kid = compute_kid(&pk);
        Self { inner, kid }
    }
}

impl ReceiptSigner for CryptoReceiptSigner {
    fn kid(&self) -> String {
        self.kid.clone()
    }

    fn public_key_bytes(&self) -> [u8; 32] {
        self.inner.public_key_bytes()
    }

    fn sign(&self, payload: &[u8]) -> Result<Vec<u8>, SignError> {
        Ok(self.inner.sign(payload).to_vec())
    }
}

/// Append-only JSONL [`ReceiptSink`] persisting signed receipts to disk through lease fencing.
///
/// A receipt is on disk, flushed, before [`ReceiptSink::append`] returns: the gate acts on
/// a decision only after its receipt was recorded, so a crash cannot leave an acted-upon
/// decision without a receipt. The price is one flush per receipt.
///
/// Each append is fenced against a per-session lease generation before any byte reaches the
/// log. A takeover increments the generation, so a ghost writer holding an older generation is
/// rejected without writing. The lease ledger lives in `<log>.leases.sqlite3`.
#[derive(Debug, Clone)]
pub struct FileReceiptSink {
    path: PathBuf,
    owner: String,
    generations: Arc<Mutex<HashMap<String, i64>>>,
}

impl FileReceiptSink {
    /// Creates a new [`FileReceiptSink`] at `path`.
    #[must_use]
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            owner: new_owner(),
            generations: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    fn append_fenced(&self, receipt_json: &[u8]) -> Result<(), SinkError> {
        let signed: SignedReceipt = serde_json::from_slice(receipt_json)
            .map_err(|err| SinkError(format!("lease fencing: invalid receipt JSON: {err}")))?;
        let session = signed.receipt["sessionId"]
            .as_str()
            .filter(|value| !value.is_empty())
            .ok_or_else(|| SinkError("lease fencing: receipt has no sessionId".to_owned()))?;
        let seq = signed.receipt["seq"]
            .as_u64()
            .ok_or_else(|| SinkError("lease fencing: receipt has no seq".to_owned()))?;

        let mut generations = self
            .generations
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        if let Some(parent) = self.path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|err| {
                    SinkError(format!("lease fencing: cannot create log directory: {err}"))
                })?;
            }
        }

        let conn = Connection::open(lease_db_path(&self.path)).map_err(|err| {
            SinkError(format!("lease fencing: cannot open lease database: {err}"))
        })?;
        init_schema(&conn)
            .map_err(|err| SinkError(format!("lease fencing: cannot init lease schema: {err}")))?;

        let generation = if let Some(&generation) = generations.get(session) {
            generation
        } else {
            let claimed = claim_lease(&conn, session, &self.owner, now_ms(), LEASE_TTL_MS)
                .map_err(|err| SinkError(format!("lease fencing: {err}")))?;
            generations.insert(session.to_owned(), claimed);
            claimed
        };

        let previous = snapshot_chain(&conn, session)
            .map_err(|err| SinkError(format!("lease fencing: {err}")))?;

        fenced_append(
            &conn,
            session,
            seq as i64,
            signed.payload_sha256.as_bytes(),
            generation,
        )
        .map_err(|err| SinkError(format!("lease fencing: {err}")))?;

        if let Err(err) = append_line_durably(&self.path, receipt_json) {
            let rollback = previous.and_then(|(last_seq, terminal_hash)| {
                restore_chain(&conn, session, last_seq, &terminal_hash, generation)
                    .err()
                    .map(|restore_err| restore_err.to_string())
            });
            let detail = match rollback {
                Some(restore_err) => format!("; lease ledger rollback failed: {restore_err}"),
                None => String::new(),
            };
            return Err(SinkError(format!(
                "lease fencing: durable append failed: {err}{detail}"
            )));
        }

        Ok(())
    }
}

impl ReceiptSink for FileReceiptSink {
    fn append(&self, receipt_json: &[u8], _sig: &[u8]) -> Result<(), SinkError> {
        self.append_fenced(receipt_json)
    }
}
