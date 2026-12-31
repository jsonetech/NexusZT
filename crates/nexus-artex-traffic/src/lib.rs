// SPDX-License-Identifier: Apache-2.0

//! NexusZT ARTEX traffic layer.
//!
//! Recording proxy (MITM), hash-chained exchanges, CaptureCA/CaptureToken
//! plumbing for finding evidence.
//!
//! # Design constraints (mirroring `nexus-acp` discipline)
//!
//! - `forbid(unsafe_code)` — no FFI, no unsafe blocks.
//! - Fail-closed: any traffic capture failure yields an error, never silent
//!   degradation.
//! - Exchanges are immutable once written; each exchange's hash covers the
//!   previous exchange's hash (tamper-evidence chain).
//! - CaptureCA/CaptureToken are passed to each exec request so the runner can
//!   record proxied traffic and the worker can trust re-signed certificates.
//! - Clean-room concept-level design: no ARTEX Go source copied.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;
use tracing::debug;
use uuid::Uuid;

// ===========================================================================
// Exchange
// ===========================================================================

/// A single recorded HTTP exchange (request/response pair).
///
/// Exchanges are immutable once written. The hash chain links exchanges:
/// `hash_self = SHA-256(hash_prev || request_hash || response_hash ||
/// timestamp)`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Exchange {
    pub id: Uuid,
    pub parent_id: Option<Uuid>,
    pub task_id: Uuid,
    pub timestamp: u64,
    pub request_hash: String,
    pub response_hash: String,
    pub hash_prev: String,
    pub hash_self: String,
}

impl Exchange {
    pub fn new(
        id: Uuid,
        parent_id: Option<Uuid>,
        task_id: Uuid,
        request_hash: String,
        response_hash: String,
        hash_prev: String,
    ) -> Self {
        let timestamp = now_seconds();
        let hash_self = compute_exchange_hash(&hash_prev, &request_hash, &response_hash, timestamp);
        Self {
            id,
            parent_id,
            task_id,
            timestamp,
            request_hash,
            response_hash,
            hash_prev,
            hash_self,
        }
    }
}

/// Compute the hash for an exchange.
fn compute_exchange_hash(
    hash_prev: &str,
    request_hash: &str,
    response_hash: &str,
    timestamp: u64,
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(hash_prev.as_bytes());
    hasher.update(request_hash.as_bytes());
    hasher.update(response_hash.as_bytes());
    hasher.update(timestamp.to_string().as_bytes());
    hex_encode(&hasher.finalize())
}

/// Current time in seconds since Unix epoch.
fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Lowercase hex encode of a byte slice (manual, no `hex` crate dependency).
fn hex_encode(bytes: &[u8]) -> String {
    const CHARS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(CHARS[(b >> 4) as usize] as char);
        out.push(CHARS[(b & 0x0F) as usize] as char);
    }
    out
}

// ===========================================================================
// Traffic errors
// ===========================================================================

#[derive(Debug, Error)]
pub enum TrafficError {
    #[error("not found: {0}")]
    NotFound(String),
    #[error("capture failure: {0}")]
    CaptureFailure(String),
    #[error("store failure: {0}")]
    StoreFailure(String),
    #[error("invalid exchange: {0}")]
    InvalidExchange(String),
}

pub type TrafficResult<T> = Result<T, TrafficError>;

// ===========================================================================
// CaptureCA / CaptureToken
// ===========================================================================

/// The recording proxy's CA certificate path (Manager.ProxyCACert).
pub type CaptureCACert = String;

/// The recording proxy's capture token (Manager.ProxyCaptureToken).
pub type CaptureToken = String;

/// Source of the recording proxy's CA certificate.
pub trait CaptureCAProvider: Send + Sync {
    fn capture_ca_cert(&self) -> Option<CaptureCACert>;
}

/// Source of the recording proxy's capture token.
pub trait CaptureTokenProvider: Send + Sync {
    fn capture_token(&self) -> Option<CaptureToken>;
}

/// Combined capture context: CA + token for proxying traffic.
#[derive(Debug, Clone, Default)]
pub struct CaptureContext {
    pub ca_cert: Option<CaptureCACert>,
    pub token: Option<CaptureToken>,
}

impl CaptureContext {
    pub fn new(ca_cert: Option<CaptureCACert>, token: Option<CaptureToken>) -> Self {
        Self { ca_cert, token }
    }

    pub fn is_enabled(&self) -> bool {
        self.ca_cert.is_some() && self.token.is_some()
    }
}

// ===========================================================================
// Traffic store (dyn-compatible)
// ===========================================================================

/// Append-only exchange store.
#[async_trait::async_trait]
pub trait TrafficStore: Send + Sync {
    async fn create_exchange(&self, exchange: &Exchange) -> TrafficResult<Uuid>;
    async fn get_exchange(&self, id: Uuid) -> TrafficResult<Option<Exchange>>;
    async fn list_exchanges_for_task(&self, task_id: Uuid) -> TrafficResult<Vec<Exchange>>;
}

/// In-memory traffic store for tests/dev.
#[derive(Debug, Default)]
pub struct MemoryTrafficStore {
    exchanges: Mutex<BTreeMap<Uuid, Exchange>>,
}

impl MemoryTrafficStore {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait::async_trait]
impl TrafficStore for MemoryTrafficStore {
    async fn create_exchange(&self, exchange: &Exchange) -> TrafficResult<Uuid> {
        let id = exchange.id;
        self.exchanges.lock().unwrap().insert(id, exchange.clone());
        Ok(id)
    }
    async fn get_exchange(&self, id: Uuid) -> TrafficResult<Option<Exchange>> {
        Ok(self.exchanges.lock().unwrap().get(&id).cloned())
    }
    async fn list_exchanges_for_task(&self, task_id: Uuid) -> TrafficResult<Vec<Exchange>> {
        Ok(self
            .exchanges
            .lock()
            .unwrap()
            .values()
            .filter(|e| e.task_id == task_id)
            .cloned()
            .collect())
    }
}

// ===========================================================================
// Recording proxy
// ===========================================================================

/// A recording proxy (MITM) that captures HTTP traffic and stores exchanges
/// in a `TrafficStore`.
///
/// Each recorded request/response is hashed and chained. The proxy does not
/// perform actual network I/O in this crate; it defines the contract that
/// higher layers (e.g. a real MITM proxy wired to `nx-platform`) implement.
pub struct RecordingProxy {
    store: Arc<dyn TrafficStore>,
    capture_ctx: CaptureContext,
}

impl RecordingProxy {
    pub fn new(store: Arc<dyn TrafficStore>, capture_ctx: CaptureContext) -> Self {
        Self { store, capture_ctx }
    }

    /// Record an exchange: hash request + response, chain to previous
    /// parent exchange for the task, and store it.
    #[tracing::instrument(skip(self, request_hash, response_hash), fields(task_id, exchange_id))]
    pub async fn record_exchange(
        &self,
        task_id: Uuid,
        request_hash: String,
        response_hash: String,
    ) -> TrafficResult<Exchange> {
        // Get the last exchange for this task to chain from (ordered by timestamp).
        let mut last = self.store.list_exchanges_for_task(task_id).await?;
        last.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));
        let parent_id = last.last().map(|e| e.id);
        let hash_prev = last
            .last()
            .map(|e| e.hash_self.clone())
            .unwrap_or_default();

        let exchange = Exchange::new(
            Uuid::new_v4(),
            parent_id,
            task_id,
            request_hash,
            response_hash,
            hash_prev,
        );

        self.store.create_exchange(&exchange).await?;

        debug!(
            task_id = ?task_id.to_string(),
            exchange_id = ?exchange.id.to_string(),
            "traffic exchange recorded"
        );

        Ok(exchange)
    }

    /// Get an exchange by id.
    pub async fn get_exchange(&self, id: Uuid) -> TrafficResult<Option<Exchange>> {
        self.store.get_exchange(id).await
    }

    /// List exchanges for a task.
    pub async fn list_exchanges_for_task(&self, task_id: Uuid) -> TrafficResult<Vec<Exchange>> {
        self.store.list_exchanges_for_task(task_id).await
    }

    /// Returns the capture context (CA + token) for proxying.
    pub fn capture_ctx(&self) -> &CaptureContext {
        &self.capture_ctx
    }

    /// Verify the hash chain for all exchanges of a task.
    pub async fn verify_chain(&self, task_id: Uuid) -> TrafficResult<()> {
        let exchanges = self.store.list_exchanges_for_task(task_id).await?;
        if exchanges.is_empty() {
            return Ok(());
        }

        // Reconstruct the unique chain order by following `hash_prev` links
        // starting from the genesis entry (`hash_prev == ""`), avoiding flaky
        // ties when multiple exchanges share the same 1-second timestamp.
        let mut by_prev: BTreeMap<String, Exchange> = BTreeMap::new();
        for ex in exchanges {
            if by_prev.contains_key(&ex.hash_prev) {
                return Err(TrafficError::InvalidExchange(format!(
                    "forked hash chain at prev `{}`",
                    ex.hash_prev
                )));
            }
            by_prev.insert(ex.hash_prev.clone(), ex);
        }

        let total = by_prev.len();
        let mut expected_hash = String::new();
        let mut visited = 0usize;
        while let Some(exchange) = by_prev.remove(&expected_hash) {
            let computed = compute_exchange_hash(
                &exchange.hash_prev,
                &exchange.request_hash,
                &exchange.response_hash,
                exchange.timestamp,
            );
            if computed != exchange.hash_self {
                return Err(TrafficError::InvalidExchange(format!(
                    "hash mismatch for exchange {}",
                    exchange.id
                )));
            }
            expected_hash = exchange.hash_self;
            visited += 1;
        }
        if visited != total {
            return Err(TrafficError::InvalidExchange(
                "hash chain broken: disconnected exchange(s)".into(),
            ));
        }

        Ok(())
    }
}

// ===========================================================================
// TrafficRef
// ===========================================================================

/// A reference to a recorded traffic exchange, suitable for storing in a
/// finding as evidence.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrafficRef {
    pub exchange_id: Uuid,
    pub task_id: Uuid,
    pub timestamp: u64,
}

impl TrafficRef {
    pub fn from_exchange(exchange: &Exchange) -> Self {
        Self {
            exchange_id: exchange.id,
            task_id: exchange.task_id,
            timestamp: exchange.timestamp,
        }
    }
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn exchange_chain_is_tamper_evident() {
        let store: Arc<MemoryTrafficStore> = Arc::new(MemoryTrafficStore::new());
        let proxy = RecordingProxy::new(store.clone(), CaptureContext::default());

        let e1 = proxy
            .record_exchange(
                Uuid::new_v4(),
                "req1".into(),
                "resp1".into(),
            )
            .await
            .unwrap();
        assert!(!e1.hash_self.is_empty());
        assert_eq!(e1.hash_prev, "");

        let e2 = proxy
            .record_exchange(
                e1.task_id,
                "req2".into(),
                "resp2".into(),
            )
            .await
            .unwrap();
        assert_eq!(e2.hash_prev, e1.hash_self);
        assert_ne!(e2.hash_self, e1.hash_self);

        // Chain is valid.
        proxy.verify_chain(e1.task_id).await.unwrap();
    }

    #[tokio::test]
    async fn verify_chain_detects_tampering() {
        let store: Arc<MemoryTrafficStore> = Arc::new(MemoryTrafficStore::new());
        let proxy = RecordingProxy::new(store.clone(), CaptureContext::default());

        let e1 = proxy
            .record_exchange(
                Uuid::new_v4(),
                "req1".into(),
                "resp1".into(),
            )
            .await
            .unwrap();
        let e2 = proxy
            .record_exchange(
                e1.task_id,
                "req2".into(),
                "resp2".into(),
            )
            .await
            .unwrap();

        // Tamper: modify e1's request_hash directly in store.
        let mut tampered = e1.clone();
        tampered.request_hash = "tampered".into();
        // Recompute hash so e1 is internally consistent but breaks the chain
        // because e2.hash_prev still points to old e1 hash_self.
        tampered.hash_self = compute_exchange_hash(
            &tampered.hash_prev,
            &tampered.request_hash,
            &tampered.response_hash,
            tampered.timestamp,
        );
        store.create_exchange(&tampered).await.unwrap();

        // The chain should now be broken because e2.hash_prev != new e1.hash_self.
        let result = proxy.verify_chain(e1.task_id).await;
        assert!(result.is_err());
    }

    #[test]
    fn capture_context_default_disabled() {
        let ctx = CaptureContext::default();
        assert!(!ctx.is_enabled());
    }

    #[test]
    fn capture_context_enabled() {
        let ctx = CaptureContext::new(Some("ca.pem".into()), Some("token123".into()));
        assert!(ctx.is_enabled());
        assert_eq!(ctx.ca_cert.as_deref(), Some("ca.pem"));
        assert_eq!(ctx.token.as_deref(), Some("token123"));
    }

    #[test]
    fn traffic_ref_from_exchange() {
        let exchange = Exchange {
            id: Uuid::new_v4(),
            parent_id: None,
            task_id: Uuid::new_v4(),
            timestamp: 12345,
            request_hash: "req".into(),
            response_hash: "resp".into(),
            hash_prev: "".into(),
            hash_self: "self".into(),
        };
        let ref_ = TrafficRef::from_exchange(&exchange);
        assert_eq!(ref_.exchange_id, exchange.id);
        assert_eq!(ref_.task_id, exchange.task_id);
        assert_eq!(ref_.timestamp, 12345);
    }

    #[test]
    fn hex_encode_is_deterministic() {
        let h1 = hex_encode(b"hello");
        let h2 = hex_encode(b"hello");
        assert_eq!(h1, h2);
    }

    #[test]
    fn compute_exchange_hash_is_deterministic() {
        let h1 = compute_exchange_hash("prev", "req", "resp", 100);
        let h2 = compute_exchange_hash("prev", "req", "resp", 100);
        assert_eq!(h1, h2);
        assert_eq!(h1.len(), 64);
    }
}
