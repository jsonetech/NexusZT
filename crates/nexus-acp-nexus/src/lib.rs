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

use std::path::PathBuf;
use std::sync::Arc;

use nexus_acp::{
    compute_kid, BudgetState, BudgetView, ReceiptSigner, ReceiptSink, Scope, SignError, SinkError,
};
use nexus_agent::BudgetGuard;
use nexus_crypto::Ed25519ReceiptSigner;

/// Read-only [`BudgetView`] adapter over [`nexus_agent::BudgetGuard`].
///
/// Never mutates or reserves budget; maps unavailable/zero ceilings cleanly.
#[derive(Clone)]
pub struct BudgetGuardView {
    guard: Arc<BudgetGuard>,
    ceiling_units: u64,
}

impl BudgetGuardView {
    /// Wraps `guard` with its configured `ceiling_units`.
    #[must_use]
    pub fn new(guard: Arc<BudgetGuard>, ceiling_units: u64) -> Self {
        Self {
            guard,
            ceiling_units,
        }
    }
}

impl BudgetView for BudgetGuardView {
    async fn snapshot(&self, scope: Scope<'_>) -> BudgetState {
        if self.ceiling_units == 0 {
            return BudgetState::Unavailable;
        }
        let remaining = self.guard.remaining(scope.tenant);
        let spent_units = self.ceiling_units.saturating_sub(remaining);
        BudgetState::Available {
            ceiling_units: self.ceiling_units,
            spent_units,
        }
    }
}

/// Static [`BudgetView`] for standalone or test runs without a live [`BudgetGuard`].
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

/// Append-only JSONL [`ReceiptSink`] persisting signed receipts to disk.
///
/// A receipt is on disk, flushed, before [`ReceiptSink::append`] returns: the gate acts on
/// a decision only after its receipt was recorded, so a crash cannot leave an acted-upon
/// decision without a receipt. The price is one flush per receipt.
#[derive(Debug, Clone)]
pub struct FileReceiptSink {
    path: PathBuf,
}

impl FileReceiptSink {
    /// Creates a new [`FileReceiptSink`] at `path`.
    #[must_use]
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }
}

impl ReceiptSink for FileReceiptSink {
    fn append(&self, receipt_json: &[u8], _sig: &[u8]) -> Result<(), SinkError> {
        nexus_acp::append_line_durably(&self.path, receipt_json)
            .map_err(|err| SinkError(err.to_string()))
    }
}
