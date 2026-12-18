// SPDX-License-Identifier: Apache-2.0
//! Service Provider Interface (SPI) ports for `nexus-acp`.
//!
//! Zero NEXUS crate types and zero ACP SDK types appear in any signature here.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::future::Future;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use crate::policy::Policy;

/// Isolation scope for a single turn's policy & budget evaluation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scope<'a> {
    /// Tenant or launch-profile identifier (from composition root config, never agent claims).
    pub tenant: &'a str,
    /// ACP `sessionId`.
    pub session: &'a str,
    /// Monotonic turn counter within the session.
    pub turn: u64,
}

/// Read-only budget snapshot returned by [`BudgetView`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BudgetState {
    /// Budget telemetry is available.
    Available {
        /// Configured ceiling in abstract budget units.
        ceiling_units: u64,
        /// Units already consumed.
        spent_units: u64,
    },
    /// Budget telemetry is unavailable or stale; the gate MUST fail-closed to `Ask`.
    Unavailable,
}

/// Per-turn tool-call counters owned by the proxy.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TurnCounters {
    /// Total tool calls evaluated in the current turn.
    pub tool_calls: u32,
    /// Total `execute` tool calls evaluated in the current turn.
    pub execute: u32,
}

/// Thread-safe per-`(tenant, session, turn)` counter store with explicit eviction.
#[derive(Debug, Default)]
pub struct TurnCounterStore {
    inner: Mutex<BTreeMap<(String, String, u64), TurnCounters>>,
}

impl TurnCounterStore {
    /// Creates an empty counter store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns a snapshot of counters for `(tenant, session, turn)`.
    #[must_use]
    pub fn get(&self, tenant: &str, session: &str, turn: u64) -> TurnCounters {
        self.inner
            .lock()
            .ok()
            .and_then(|g| {
                g.get(&(tenant.to_owned(), session.to_owned(), turn))
                    .copied()
            })
            .unwrap_or_default()
    }

    /// Increments counters for `(tenant, session, turn)` and returns the updated value.
    #[must_use]
    pub fn increment(
        &self,
        tenant: &str,
        session: &str,
        turn: u64,
        is_execute: bool,
    ) -> TurnCounters {
        let mut guard = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let entry = guard
            .entry((tenant.to_owned(), session.to_owned(), turn))
            .or_default();
        entry.tool_calls = entry.tool_calls.saturating_add(1);
        if is_execute {
            entry.execute = entry.execute.saturating_add(1);
        }
        *entry
    }

    /// Evicts counters for a completed or cancelled turn.
    pub fn evict_turn(&self, tenant: &str, session: &str, turn: u64) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.remove(&(tenant.to_owned(), session.to_owned(), turn));
        }
    }

    /// Returns the number of active tracked turn scopes.
    #[must_use]
    pub fn active_scopes(&self) -> usize {
        self.inner.lock().map_or(0, |g| g.len())
    }
}

/// Monotonic epoch guard preventing stale in-flight decisions from emitting receipts
/// after a turn is cancelled or reset.
#[derive(Debug, Default)]
pub struct EpochGuard {
    epoch: AtomicU64,
}

impl EpochGuard {
    /// Creates a new epoch guard starting at `0`.
    #[must_use]
    pub fn new() -> Self {
        Self {
            epoch: AtomicU64::new(0),
        }
    }

    /// Captures the current epoch before starting an evaluation.
    #[must_use]
    pub fn current(&self) -> u64 {
        self.epoch.load(Ordering::Acquire)
    }

    /// Advances the epoch (invalidating any in-flight evaluations from prior epochs).
    pub fn advance(&self) -> u64 {
        self.epoch.fetch_add(1, Ordering::AcqRel).saturating_add(1)
    }

    /// Returns `true` only if `captured_epoch` is still the active epoch.
    #[must_use]
    pub fn is_valid(&self, captured_epoch: u64) -> bool {
        self.epoch.load(Ordering::Acquire) == captured_epoch
    }
}

/// Single-shot completion guard preventing duplicate receipt emission for one decision.
#[derive(Debug, Default)]
pub struct CompleteOnce {
    done: AtomicBool,
}

impl CompleteOnce {
    /// Creates a fresh uncompleted guard.
    #[must_use]
    pub fn new() -> Self {
        Self {
            done: AtomicBool::new(false),
        }
    }

    /// Attempts to claim completion; returns `true` only on the first call.
    #[must_use]
    pub fn try_complete(&self) -> bool {
        !self.done.swap(true, Ordering::AcqRel)
    }
}

/// Signing error returned by [`ReceiptSigner`].
#[derive(Debug, thiserror::Error)]
#[error("receipt signing failed: {0}")]
pub struct SignError(pub String);

/// Sink persistence error returned by [`ReceiptSink`].
#[derive(Debug, thiserror::Error)]
#[error("receipt sink failed: {0}")]
pub struct SinkError(pub String);

/// Read-only budget view. Timeouts or errors MUST map to [`BudgetState::Unavailable`].
pub trait BudgetView: Send + Sync {
    /// Fetches a read-only budget snapshot for `scope`.
    fn snapshot(&self, scope: Scope<'_>) -> impl Future<Output = BudgetState> + Send;
}

/// Injectable clock for deterministic receipt timestamps.
pub trait Clock: Send + Sync {
    /// Current timestamp formatted as RFC 3339 (UTC).
    fn now_rfc3339(&self) -> String;
}

/// Detached receipt signer.
pub trait ReceiptSigner: Send + Sync {
    /// 16-char lowercase hex key identifier (`SHA-256(pubkey)[0..8]`).
    fn kid(&self) -> String;
    /// 32-byte Ed25519 public key.
    fn public_key_bytes(&self) -> [u8; 32];
    /// Signs domain-prefixed canonical receipt bytes.
    ///
    /// # Errors
    ///
    /// Returns [`SignError`] if signing fails.
    fn sign(&self, payload: &[u8]) -> Result<Vec<u8>, SignError>;
}

/// Append-only audit receipt sink.
pub trait ReceiptSink: Send + Sync {
    /// Appends a signed receipt payload and signature.
    ///
    /// # Errors
    ///
    /// Returns [`SinkError`] if the sink is full or unavailable.
    fn append(&self, receipt_json: &[u8], sig: &[u8]) -> Result<(), SinkError>;
}

/// Atomic policy snapshot provider.
pub trait PolicySource: Send + Sync {
    /// Returns `(policy, policy_hash)` atomically, or `None` if unavailable.
    fn snapshot(&self) -> Option<(Arc<Policy>, String)>;
}
