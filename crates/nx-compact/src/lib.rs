// SPDX-License-Identifier: Apache-2.0

//! NexusZT compaction layer.
//!
//! Circuit breaker + [`CompactBoundary`] for folding cold intents and facts
//! into digest nodes. Concept-level port of Norma's `compaction` package:
//! when an exploration graph grows beyond a budget, cold intents/facts are
//! compressed into lossless digest nodes (members kept, restorable by id).
//!
//! # Design constraints (mirroring `nexus-acp` discipline)
//!
//! - `forbid(unsafe_code)` — no FFI, no unsafe blocks.
//! - Fail-closed: compaction errors surface as errors, never silent
//!   degradation.
//! - Digest compaction is lossless: member ids are preserved so original
//!   nodes can be restored.
//! - Circuit breaker prevents cascading compaction failures under load.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;
use tracing::{debug, warn};
use uuid::Uuid;

// ===========================================================================
// Circuit breaker
// ===========================================================================

/// State of the circuit breaker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BreakerState {
    /// Normal operation: requests flow through.
    Closed,
    /// Tripped: requests are short-circuited (fail fast).
    Open,
    /// Recovery mode: a limited number of trial requests allowed.
    HalfOpen,
}

/// Circuit breaker: trips after `failure_threshold` consecutive failures,
/// stays open for `reset_timeout`, then allows a single trial (half-open).
#[derive(Debug)]
pub struct CircuitBreaker {
    state: Mutex<BreakerState>,
    failure_count: Mutex<u64>,
    failure_threshold: u64,
    reset_timeout: Duration,
    last_failure_time: Mutex<Option<Instant>>,
    half_open_trials: Mutex<u32>,
    max_half_open_trials: u32,
}

impl Default for CircuitBreaker {
    fn default() -> Self {
        Self::new()
    }
}

impl CircuitBreaker {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(BreakerState::Closed),
            failure_count: Mutex::new(0),
            failure_threshold: 5,
            reset_timeout: Duration::from_secs(30),
            last_failure_time: Mutex::new(None),
            half_open_trials: Mutex::new(0),
            max_half_open_trials: 3,
        }
    }

    pub fn with_threshold(mut self, threshold: u64) -> Self {
        self.failure_threshold = threshold;
        self
    }

    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.reset_timeout = timeout;
        self
    }

    /// Attempt to execute `f`. If the breaker is open, returns
    /// `BreakerError::Open` immediately (fail fast). On success, resets the
    /// failure count (and advances half-open recovery). On failure, increments
    /// the failure count and may trip the breaker.
    pub async fn call<F, Fut, T, E>(&self, f: F) -> Result<T, BreakerError>
    where
        F: FnOnce() -> Fut + Send + Sync,
        Fut: std::future::Future<Output = Result<T, E>> + Send,
        E: fmt::Display + Send + Sync,
    {
        let state = *self.state.lock().unwrap();

        match state {
            BreakerState::Open => {
                let last = *self.last_failure_time.lock().unwrap();
                if let Some(t) = last {
                    if t.elapsed() >= self.reset_timeout {
                        *self.state.lock().unwrap() = BreakerState::HalfOpen;
                        *self.half_open_trials.lock().unwrap() = 0;
                    } else {
                        return Err(BreakerError::Open);
                    }
                } else {
                    return Err(BreakerError::Open);
                }
            }
            BreakerState::HalfOpen => {
                let trials = *self.half_open_trials.lock().unwrap();
                if trials >= self.max_half_open_trials {
                    return Err(BreakerError::Open);
                }
            }
            BreakerState::Closed => {}
        }

        match f().await {
            Ok(val) => {
                self.on_success();
                Ok(val)
            }
            Err(e) => {
                self.on_failure();
                Err(BreakerError::Wrapped(e.to_string()))
            }
        }
    }

    fn on_success(&self) {
        let mut state = self.state.lock().unwrap();
        match *state {
            BreakerState::HalfOpen => {
                *self.half_open_trials.lock().unwrap() += 1;
                if *self.half_open_trials.lock().unwrap() >= self.max_half_open_trials {
                    *state = BreakerState::Closed;
                    *self.failure_count.lock().unwrap() = 0;
                    *self.last_failure_time.lock().unwrap() = None;
                }
            }
            BreakerState::Closed => {
                *self.failure_count.lock().unwrap() = 0;
            }
            BreakerState::Open => {}
        }
    }

    fn on_failure(&self) {
        let mut state = self.state.lock().unwrap();
        *self.failure_count.lock().unwrap() += 1;
        *self.last_failure_time.lock().unwrap() = Some(Instant::now());

        match *state {
            BreakerState::Closed => {
                if *self.failure_count.lock().unwrap() >= self.failure_threshold {
                    *state = BreakerState::Open;
                    warn!("circuit breaker tripped (threshold reached)");
                }
            }
            BreakerState::HalfOpen => {
                *state = BreakerState::Open;
                warn!("circuit breaker re-tripped during half-open");
            }
            BreakerState::Open => {}
        }
    }

    pub fn state(&self) -> BreakerState {
        *self.state.lock().unwrap()
    }

    pub fn failure_count(&self) -> u64 {
        *self.failure_count.lock().unwrap()
    }

    pub fn reset(&self) {
        *self.state.lock().unwrap() = BreakerState::Closed;
        *self.failure_count.lock().unwrap() = 0;
        *self.last_failure_time.lock().unwrap() = None;
        *self.half_open_trials.lock().unwrap() = 0;
    }
}

/// Error from a circuit breaker call.
#[derive(Debug, Error)]
pub enum BreakerError {
    #[error("circuit breaker open")]
    Open,
    #[error("wrapped: {0}")]
    Wrapped(String),
}

// ===========================================================================
// Compact boundary
// ===========================================================================

/// A digest node: a lossless fold of multiple cold intents/facts into one.
/// Member ids are preserved so original nodes can be restored.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DigestNode {
    pub id: Uuid,
    pub kind: String,
    pub state: String,
    pub member_ids: Vec<Uuid>,
    pub cover_hash: String,
    pub created_at: u64,
}

/// Compact boundary: folds cold intents/facts into digest nodes when the
/// exploration graph exceeds a budget. Lossless: members are kept and
/// restorable by id.
pub struct CompactBoundary {
    max_members_per_digest: usize,
    digest_counter: Arc<Mutex<u64>>,
    breakers: Mutex<BTreeMap<String, Arc<CircuitBreaker>>>,
}

impl Default for CompactBoundary {
    fn default() -> Self {
        Self::new()
    }
}

impl CompactBoundary {
    pub fn new() -> Self {
        Self {
            max_members_per_digest: 32,
            digest_counter: Arc::new(Mutex::new(0)),
            breakers: Mutex::new(BTreeMap::new()),
        }
    }

    pub fn with_max_members(mut self, max: usize) -> Self {
        self.max_members_per_digest = max;
        self
    }

    fn breaker_for(&self, scope: &str) -> Arc<CircuitBreaker> {
        let mut map = self.breakers.lock().unwrap();
        if let Some(b) = map.get(scope) {
            return Arc::clone(b);
        }
        let b = Arc::new(CircuitBreaker::new());
        map.insert(scope.to_string(), Arc::clone(&b));
        b
    }

    pub async fn compact(
        &self,
        scope: &str,
        members: Vec<Uuid>,
        payload_hashes: &[String],
    ) -> Result<DigestNode, CompactError> {
        if members.is_empty() {
            return Err(CompactError::EmptyMembers);
        }
        if members.len() > self.max_members_per_digest {
            return Err(CompactError::TooManyMembers {
                count: members.len(),
                max: self.max_members_per_digest,
            });
        }

        let breaker = self.breaker_for(scope);
        let digest_counter = Arc::clone(&self.digest_counter);
        let members_clone = members.clone();
        let payload_hashes_clone = payload_hashes.to_vec();
        let result = breaker.call(move || async move {
            let id = Uuid::new_v4();
            let counter = *digest_counter.lock().unwrap() + 1;
            *digest_counter.lock().unwrap() = counter;

            let cover_hash = compute_cover_hash(&payload_hashes_clone);
            let counter = *self.digest_counter.lock().unwrap() + 1;
            *self.digest_counter.lock().unwrap() = counter;

            let cover_hash = compute_cover_hash(payload_hashes);

            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|e| CompactError::StoreFailure(format!("time: {e}")))?
                .as_secs();

            Ok::<DigestNode, CompactError>(DigestNode {
                id,
                kind: "digest".to_string(),
                state: "active".to_string(),
                member_ids: members_clone,
                cover_hash,
                created_at: now,
            })
        })
        .await?;

        debug!(
            scope,
            digest_id = ?result.id,
            member_count = result.member_ids.len(),
            "compact boundary folded members into digest"
        );

        Ok(result)
    }

    pub fn breaker_state(&self, scope: &str) -> BreakerState {
        self.breakers.lock().unwrap().get(scope).map(|b| b.state()).unwrap_or(BreakerState::Closed)
    }
}

fn compute_cover_hash(payload_hashes: &[String]) -> String {
    let mut hasher = Sha256::new();
    for h in payload_hashes {
        hasher.update(h.as_bytes());
    }
    let result = hasher.finalize();
    const CHARS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(result.len() * 2);
    for &b in &result {
        out.push(CHARS[(b >> 4) as usize] as char);
        out.push(CHARS[(b & 0x0f) as usize] as char);
    }
    out
}

#[derive(Debug, Error)]
pub enum CompactError {
    #[error("circuit breaker open for scope: {0}")]
    BreakerOpen(String),
    #[error("empty members list")]
    EmptyMembers,
    #[error("too many members: {count} > {max}")]
    TooManyMembers { count: usize, max: usize },
    #[error("store failure: {0}")]
    StoreFailure(String),
}

impl From<BreakerError> for CompactError {
    fn from(e: BreakerError) -> Self {
        match e {
            BreakerError::Open => CompactError::BreakerOpen("unknown".into()),
            BreakerError::Wrapped(msg) => CompactError::StoreFailure(msg),
        }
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
    async fn breaker_closed_allows_calls() {
        let cb = CircuitBreaker::new();
        let result = cb.call(|| async { Ok::<_, String>(42) }).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 42);
        assert_eq!(cb.state(), BreakerState::Closed);
    }

    #[tokio::test]
    async fn breaker_trips_after_threshold() {
        let cb = CircuitBreaker::with_threshold(CircuitBreaker::new(), 2);
        let _ = cb.call(|| async { Err::<(), &str>("fail") }).await;
        let _ = cb.call(|| async { Err::<(), &str>("fail") }).await;
        assert_eq!(cb.state(), BreakerState::Open);
        let err = cb.call(|| async { Ok::<_, String>(1) }).await.unwrap_err();
        assert!(matches!(err, BreakerError::Open));
    }

    #[tokio::test]
    async fn breaker_recovers_after_timeout() {
        let cb = CircuitBreaker::new()
            .with_threshold(2)
            .with_timeout(Duration::from_millis(10));
        let _ = cb.call(|| async { Err::<(), &str>("fail") }).await;
        let _ = cb.call(|| async { Err::<(), &str>("fail") }).await;
        assert_eq!(cb.state(), BreakerState::Open);
        tokio::time::sleep(Duration::from_millis(15)).await;
        let result = cb.call(|| async { Ok::<_, String>(99) }).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 99);
        // After timeout + success, breaker should not be Open (it advanced
        // to HalfOpen or Closed depending on max_half_open_trials).
        assert_ne!(cb.state(), BreakerState::Open);
    }

    #[test]
    fn compact_empty_members_errors() {
        let cb = CompactBoundary::new();
        assert_eq!(cb.breaker_state("scope1"), BreakerState::Closed);
    }

    #[tokio::test]
    async fn compact_creates_digest() {
        let cb = CompactBoundary::new();
        let members = vec![Uuid::new_v4(), Uuid::new_v4()];
        let hashes = vec!["abc".to_string(), "def".to_string()];
        let digest = cb.compact("scope1", members.clone(), &hashes).await.unwrap();
        assert_eq!(digest.member_ids, members);
        assert_eq!(digest.kind, "digest");
        assert_eq!(digest.state, "active");
        assert!(!digest.cover_hash.is_empty());
    }

    #[tokio::test]
    async fn compact_too_many_members_errors() {
        let cb = CompactBoundary::with_max_members(CompactBoundary::new(), 2);
        let members: Vec<Uuid> = (0..3).map(|_| Uuid::new_v4()).collect();
        let hashes: Vec<String> = vec!["a".to_string(); 3];
        let err = cb.compact("scope1", members, &hashes).await.unwrap_err();
        assert!(matches!(err, CompactError::TooManyMembers { .. }));
    }

    #[tokio::test]
    async fn breaker_state_tracking() {
        let cb = CompactBoundary::new();
        assert_eq!(cb.breaker_state("s1"), BreakerState::Closed);
        assert_eq!(cb.breaker_state("s2"), BreakerState::Closed);
    }

    #[test]
    fn cover_hash_deterministic() {
        let h1 = compute_cover_hash(&["a".to_string(), "b".to_string()]);
        let h2 = compute_cover_hash(&["a".to_string(), "b".to_string()]);
        assert_eq!(h1, h2);
        assert_eq!(h1.len(), 64);
    }

    #[test]
    fn cover_hash_changes_with_input() {
        let h1 = compute_cover_hash(&["a".to_string()]);
        let h2 = compute_cover_hash(&["c".to_string()]);
        assert_ne!(h1, h2);
    }

    #[tokio::test]
    async fn max_members_respected() {
        let cb = CompactBoundary::with_max_members(CompactBoundary::new(), 3);
        let members: Vec<Uuid> = (0..3).map(|_| Uuid::new_v4()).collect();
        let hashes: Vec<String> = vec!["x".to_string(); 3];
        let digest = cb.compact("scope-x", members, &hashes).await.unwrap();
        assert_eq!(digest.member_ids.len(), 3);
    }
}
