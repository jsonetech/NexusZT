// SPDX-License-Identifier: Apache-2.0

//! NexusZT transcript layer.
//!
//! Append-only, UUID-parent, hash-chained JSONL transcript anchored to the
//! `nexus-acp` Merkle log. Concept-level port of Norma's `transcript` package:
//! entries are immutable once written, each entry's hash covers the previous
//! entry's hash (tamper-evidence), and boundaries can be anchored as receipts
//! for agent-audit.
//!
//! # Design constraints (mirroring `nexus-acp` discipline)
//!
//! - `forbid(unsafe_code)` — no FFI, no unsafe blocks.
//! - Fail-closed: any store or anchor failure yields an error, never silent
//!   degradation.
//! - Append-only by construction: entries can be added but never modified or
//!   removed.
//! - Hash chain: `hash_self = SHA-256(hash_prev || payload || turn_id)`.
//! - Anchor trait decouples the transcript from the concrete Merkle log
//!   implementation; higher layers wire `nexus-acp` Anchor SPI.
//! - Traits use native `async fn` (Rust 1.100.1+) — no `async-trait` crate needed.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;
use tracing::debug;
use uuid::Uuid;

// ===========================================================================
// Core domain types
// ===========================================================================

/// Unique identifier for a transcript entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct EntryId(pub Uuid);

impl EntryId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for EntryId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for EntryId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A single transcript entry: immutable once written.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptEntry {
    pub id: EntryId,
    /// Parent entry (the entry this one follows in the chain). `None` for the
    /// first entry of a transcript.
    pub parent_id: Option<EntryId>,
    /// Turn this entry belongs to (links to nx-agent-core Session/Turn).
    pub turn_id: Option<uuid::Uuid>,
    /// Monotonic timestamp (seconds since epoch).
    pub timestamp: u64,
    /// Arbitrary JSON payload (agent observations, tool calls, findings, etc.).
    pub payload: serde_json::Value,
    /// Hash of the parent entry's `hash_self` (empty string for first entry).
    pub hash_prev: String,
    /// SHA-256 of `hash_prev || payload || turn_id`.
    pub hash_self: String,
}

/// Transcript entry output (includes verification status).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerifiedEntry {
    pub entry: TranscriptEntry,
    pub chain_valid: bool,
}

/// Transcript error. Fail-closed: every variant is a hard error.
#[derive(Debug, Error)]
pub enum TranscriptError {
    #[error("store failure: {0}")]
    StoreFailure(String),
    #[error("anchor failure: {0}")]
    AnchorFailure(String),
    #[error("invalid entry: {0}")]
    InvalidEntry(String),
    #[error("chain broken: expected {expected}, got {got}")]
    ChainBroken { expected: String, got: String },
    #[error("entry not found: {0}")]
    EntryNotFound(EntryId),
}

pub type TranscriptResult<T> = Result<T, TranscriptError>;

// ===========================================================================
// Store port (implemented by higher layers)
// ===========================================================================

/// Append-only transcript store port. Higher layers (e.g. backed by a file,
/// PostgreSQL via nx-platform, or nx-durable) provide the concrete
/// implementation.
///
/// Fail-closed: any persistence failure yields `TranscriptError::StoreFailure`.
pub trait TranscriptStore: Send + Sync {
    /// Append a new entry. Returns the entry with its computed `hash_self`.
    async fn append(&self, entry: TranscriptEntry) -> TranscriptResult<TranscriptEntry>;

    /// Load an entry by ID.
    async fn get(&self, id: EntryId) -> TranscriptResult<Option<TranscriptEntry>>;

    /// List entries for a transcript (newest first), optionally limited.
    async fn list(&self, limit: Option<usize>) -> TranscriptResult<Vec<TranscriptEntry>>;
}

/// No-op store for tests (entries kept in memory).
pub struct MemoryStore {
    entries: Arc<std::sync::Mutex<BTreeMap<EntryId, TranscriptEntry>>>,
}

impl Default for MemoryStore {
    fn default() -> Self {
        Self::new()
    }
}

impl MemoryStore {
    pub fn new() -> Self {
        Self {
            entries: Arc::new(std::sync::Mutex::new(BTreeMap::new())),
        }
    }
}

impl TranscriptStore for MemoryStore {
    async fn append(&self, entry: TranscriptEntry) -> TranscriptResult<TranscriptEntry> {
        let id = entry.id;
        let entries = Arc::clone(&self.entries);
        entries.lock().unwrap().insert(id, entry.clone());
        Ok(entry)
    }

    async fn get(&self, id: EntryId) -> TranscriptResult<Option<TranscriptEntry>> {
        let entries = Arc::clone(&self.entries);
        let guard = entries.lock().unwrap();
        let result = guard.get(&id).cloned();
        Ok(result)
    }

    async fn list(&self, limit: Option<usize>) -> TranscriptResult<Vec<TranscriptEntry>> {
        let entries = Arc::clone(&self.entries);
        let mut entries: Vec<TranscriptEntry> = entries.lock().unwrap().values().cloned().collect();
        entries.sort_by_key(|a| std::cmp::Reverse(a.timestamp));
        if let Some(limit) = limit {
            entries.truncate(limit);
        }
        Ok(entries)
    }
}

// ===========================================================================
// Anchor port (implemented by nexus-acp / higher layers)
// ===========================================================================

/// Anchor port: anchors a transcript boundary (a hash) into an external
/// tamper-evident log (e.g. nexus-acp Merkle log). Implementations live in
/// higher layers.
///
/// Fail-closed: any anchor failure yields `TranscriptError::AnchorFailure`.
pub trait Anchor: Send + Sync {
    /// Anchor `hash` at `boundary_id`. Returns an anchor reference (e.g. Merkle
    /// leaf index / receipt ID) on success.
    async fn anchor(&self, boundary_id: &str, hash: &[u8]) -> TranscriptResult<String>;

    /// Verify an anchor reference. Returns true if the anchor is valid.
    async fn verify(&self, anchor_ref: &str) -> TranscriptResult<bool>;
}

/// No-op anchor for tests.
pub struct NoopAnchor;

impl Anchor for NoopAnchor {
    async fn anchor(&self, _boundary_id: &str, _hash: &[u8]) -> TranscriptResult<String> {
        Ok("noop-anchor".into())
    }

    async fn verify(&self, _anchor_ref: &str) -> TranscriptResult<bool> {
        Ok(true)
    }
}

/// Real [`Anchor`] backed by [`nexus_acp::spi::Anchor`] using RFC 9162 Merkle roots.
///
/// Fail-closed: rejects provider errors, mismatched checkpoints, and unknown,
/// empty, tampered, or `noop-anchor` references.
pub struct SpiTranscriptAnchor {
    anchor: Arc<dyn nexus_acp::spi::Anchor>,
    state: std::sync::Mutex<SpiTranscriptAnchorState>,
}

#[derive(Default)]
struct SpiTranscriptAnchorState {
    leaves: Vec<[u8; 32]>,
    receipts: BTreeMap<String, nexus_acp::spi::AnchorReceipt>,
}

impl SpiTranscriptAnchor {
    pub fn new(anchor: Arc<dyn nexus_acp::spi::Anchor>) -> Self {
        Self {
            anchor,
            state: std::sync::Mutex::new(SpiTranscriptAnchorState::default()),
        }
    }

    pub fn tree_size(&self) -> u64 {
        self.state.lock().unwrap().leaves.len() as u64
    }
}

impl Anchor for SpiTranscriptAnchor {
    async fn anchor(&self, boundary_id: &str, hash: &[u8]) -> TranscriptResult<String> {
        let mut leaf_input = Vec::with_capacity(boundary_id.len() + 1 + hash.len());
        leaf_input.extend_from_slice(boundary_id.as_bytes());
        leaf_input.push(0x00);
        leaf_input.extend_from_slice(hash);
        let leaf = nexus_acp::merkle::leaf_hash_bytes(&leaf_input);

        let (checkpoint, next_leaves) = {
            let state = self.state.lock().unwrap();
            let mut leaves = state.leaves.clone();
            leaves.push(leaf);
            let root = nexus_acp::merkle::merkle_root(&leaves);
            (
                nexus_acp::spi::Checkpoint {
                    tree_size: leaves.len() as u64,
                    root,
                },
                leaves,
            )
        };

        let receipt = self
            .anchor
            .publish(&checkpoint)
            .map_err(|e| TranscriptError::AnchorFailure(e.to_string()))?;

        if receipt.checkpoint != checkpoint {
            return Err(TranscriptError::AnchorFailure(
                "anchor returned mismatched checkpoint".to_string(),
            ));
        }

        let root_hex = nexus_acp::receipt::sha256_hex(&receipt.checkpoint.root);
        let token_hex = nexus_acp::receipt::sha256_hex(&receipt.token);
        let anchor_ref = format!(
            "acp-tx:{}:{}:{}",
            receipt.checkpoint.tree_size,
            &root_hex[..16],
            &token_hex[..16]
        );

        let mut state = self.state.lock().unwrap();
        state.leaves = next_leaves;
        state.receipts.insert(anchor_ref.clone(), receipt);
        Ok(anchor_ref)
    }

    async fn verify(&self, anchor_ref: &str) -> TranscriptResult<bool> {
        let state = self.state.lock().unwrap();
        let Some(receipt) = state.receipts.get(anchor_ref) else {
            return Ok(false);
        };
        let root_hex = nexus_acp::receipt::sha256_hex(&receipt.checkpoint.root);
        let token_hex = nexus_acp::receipt::sha256_hex(&receipt.token);
        let expected = format!(
            "acp-tx:{}:{}:{}",
            receipt.checkpoint.tree_size,
            &root_hex[..16],
            &token_hex[..16]
        );
        Ok(anchor_ref == expected)
    }
}

// ===========================================================================
// Helpers
// ===========================================================================

/// Lowercase hex encode of a byte slice (manual, no `hex` crate dependency).
fn hex_encode(bytes: &[u8]) -> String {
    const CHARS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(CHARS[(b >> 4) as usize] as char);
        out.push(CHARS[(b & 0x0f) as usize] as char);
    }
    out
}

/// Compute the hash for a transcript entry: SHA-256(hash_prev || payload ||
/// turn_id || timestamp).
fn compute_hash(
    hash_prev: &str,
    payload: &serde_json::Value,
    turn_id: Option<uuid::Uuid>,
    timestamp: u64,
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(hash_prev.as_bytes());
    hasher.update(
        serde_json::to_string(payload)
            .unwrap_or_default()
            .as_bytes(),
    );
    if let Some(tid) = turn_id {
        hasher.update(tid.to_string().as_bytes());
    }
    hasher.update(timestamp.to_string().as_bytes());
    let result = hasher.finalize();
    hex_encode(&result)
}

// ===========================================================================
// Transcript: the append-only hash-chained log
// ===========================================================================

/// An append-only, hash-chained transcript.
///
/// Entries are linked: each entry's `hash_self` covers `hash_prev || payload ||
/// turn_id`. The transcript maintains the last hash so new entries chain
/// correctly. Boundaries can be anchored into an external Merkle log via the
/// `Anchor` port.
pub struct Transcript<S: TranscriptStore, A: Anchor> {
    store: Arc<S>,
    anchor: Arc<A>,
    /// Last entry hash (for chaining). Loaded from store on creation.
    last_hash: std::sync::Mutex<String>,
    /// Entry count (for invariants).
    count: std::sync::Mutex<usize>,
}

impl<S: TranscriptStore, A: Anchor> Transcript<S, A> {
    pub fn new(store: Arc<S>, anchor: Arc<A>) -> Self {
        Self {
            store,
            anchor,
            last_hash: std::sync::Mutex::new(String::new()),
            count: std::sync::Mutex::new(0),
        }
    }

    /// Initialize the transcript from an existing store: loads the last entry's
    /// hash so new entries chain correctly.
    pub async fn init(&self) -> TranscriptResult<()> {
        let entries = self.store.list(Some(1)).await?;
        if let Some(last) = entries.first() {
            *self.last_hash.lock().unwrap() = last.hash_self.clone();
            *self.count.lock().unwrap() = 1;
        }
        Ok(())
    }

    /// Append a new entry to the transcript. Fail-closed: store errors surface
    /// as errors.
    pub async fn append(
        &self,
        parent_id: Option<EntryId>,
        turn_id: Option<uuid::Uuid>,
        payload: serde_json::Value,
    ) -> TranscriptResult<TranscriptEntry> {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| TranscriptError::StoreFailure(format!("time: {e}")))?
            .as_secs();

        let hash_prev = self.last_hash.lock().unwrap().clone();

        let hash_self = compute_hash(&hash_prev, &payload, turn_id, timestamp);

        let entry = TranscriptEntry {
            id: EntryId::new(),
            parent_id,
            turn_id,
            timestamp,
            payload,
            hash_prev: hash_prev.clone(),
            hash_self,
        };

        let stored = self.store.append(entry.clone()).await?;

        *self.last_hash.lock().unwrap() = stored.hash_self.clone();
        *self.count.lock().unwrap() += 1;

        debug!(
            entry_id = ?stored.id,
            hash = ?stored.hash_self,
            "transcript entry appended"
        );

        Ok(stored)
    }

    /// Load an entry by ID.
    pub async fn get(&self, id: EntryId) -> TranscriptResult<Option<TranscriptEntry>> {
        self.store.get(id).await
    }

    /// List entries (newest first), optionally limited.
    pub async fn list(&self, limit: Option<usize>) -> TranscriptResult<Vec<TranscriptEntry>> {
        self.store.list(limit).await
    }

    /// Verify the entire hash chain from the store by reconstructing links
    /// from the genesis entry (`hash_prev == ""`) rather than 1s timestamps.
    pub async fn verify_chain(&self) -> TranscriptResult<()> {
        let entries = self.store.list(None).await?;
        if entries.is_empty() {
            return Ok(());
        }

        let mut by_prev: BTreeMap<String, &TranscriptEntry> = BTreeMap::new();
        for entry in &entries {
            if by_prev.insert(entry.hash_prev.clone(), entry).is_some() {
                return Err(TranscriptError::ChainBroken {
                    expected: "unique hash_prev link".into(),
                    got: entry.hash_prev.clone(),
                });
            }
        }

        let mut expected_hash = String::new();
        let mut visited = 0usize;
        while let Some(entry) = by_prev.get(&expected_hash) {
            let computed = compute_hash(
                &entry.hash_prev,
                &entry.payload,
                entry.turn_id,
                entry.timestamp,
            );
            if computed != entry.hash_self {
                return Err(TranscriptError::ChainBroken {
                    expected: computed,
                    got: entry.hash_self.clone(),
                });
            }
            expected_hash = entry.hash_self.clone();
            visited += 1;
        }

        if visited != entries.len() {
            return Err(TranscriptError::ChainBroken {
                expected: format!("{} linked entries", entries.len()),
                got: format!("{visited} linked entries"),
            });
        }

        Ok(())
    }

    /// Anchor the current chain tip into the external Merkle log.
    pub async fn anchor_tip(&self, boundary_id: &str) -> TranscriptResult<String> {
        let tip_hash = self.last_hash.lock().unwrap().clone();
        let anchor_ref = self.anchor.anchor(boundary_id, tip_hash.as_bytes()).await?;
        debug!(boundary_id, anchor_ref, "transcript tip anchored");
        Ok(anchor_ref)
    }

    /// Verify an anchor reference.
    pub async fn verify_anchor(&self, anchor_ref: &str) -> TranscriptResult<bool> {
        self.anchor.verify(anchor_ref).await
    }

    /// Returns the current chain tip hash.
    pub fn tip_hash(&self) -> String {
        self.last_hash.lock().unwrap().clone()
    }

    /// Returns the approximate entry count.
    pub fn count(&self) -> usize {
        *self.count.lock().unwrap()
    }
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[tokio::test]
    async fn append_and_chain() {
        let store: Arc<MemoryStore> = Arc::new(MemoryStore::new());
        let anchor: Arc<NoopAnchor> = Arc::new(NoopAnchor);
        let transcript = Transcript::new(store.clone(), anchor);
        transcript.init().await.unwrap();

        let e1 = transcript
            .append(None, None, serde_json::json!({"event": "start"}))
            .await
            .unwrap();
        assert!(!e1.hash_self.is_empty());
        assert_eq!(e1.hash_prev, "");

        let e2 = transcript
            .append(Some(e1.id), None, serde_json::json!({"event": "step"}))
            .await
            .unwrap();
        assert_eq!(e2.hash_prev, e1.hash_self);
        assert_ne!(e2.hash_self, e1.hash_self);

        transcript.verify_chain().await.unwrap();
    }

    #[test]
    fn compute_hash_is_deterministic() {
        let h1 = compute_hash("prev", &serde_json::json!({"a": 1}), None, 100);
        let h2 = compute_hash("prev", &serde_json::json!({"a": 1}), None, 100);
        assert_eq!(h1, h2);
        assert_eq!(h1.len(), 64);
    }

    #[test]
    fn hash_changes_with_payload() {
        let h1 = compute_hash("prev", &serde_json::json!({"a": 1}), None, 100);
        let h2 = compute_hash("prev", &serde_json::json!({"a": 2}), None, 100);
        assert_ne!(h1, h2);
    }

    #[test]
    fn hash_changes_with_prev() {
        let h1 = compute_hash("prev-a", &serde_json::json!({}), None, 100);
        let h2 = compute_hash("prev-b", &serde_json::json!({}), None, 100);
        assert_ne!(h1, h2);
    }

    #[tokio::test]
    async fn anchor_tip_returns_ref() {
        let store: Arc<MemoryStore> = Arc::new(MemoryStore::new());
        let anchor: Arc<NoopAnchor> = Arc::new(NoopAnchor);
        let transcript = Transcript::new(store, anchor);
        transcript.init().await.unwrap();

        transcript
            .append(None, None, serde_json::json!({"e": 1}))
            .await
            .unwrap();

        let ref_ = transcript.anchor_tip("boundary-1").await.unwrap();
        assert!(!ref_.is_empty());

        let ok = transcript.verify_anchor(&ref_).await.unwrap();
        assert!(ok);
    }

    #[tokio::test]
    async fn entry_id_display() {
        let id = EntryId::new();
        assert!(!id.to_string().is_empty());
    }
}
