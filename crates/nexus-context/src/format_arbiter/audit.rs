//! A bounded, deduplicating audit log.
//!
//! [`AuditLog`] records signatures (short strings describing an event) and
//! collapses duplicates seen within a sliding time window into a single record
//! with an `occurrence_count`. It is bounded to `max_entries`; inserting past
//! the bound evicts the oldest record. The hot path (a duplicate hit) is O(1)
//! via a [`HashMap`] index keyed by an inline FNV-1a hash of the signature.
//!
//! A small inline FNV-1a is used instead of pulling in a hashing crate; it is
//! only used to index signatures within this process and is not a security
//! primitive.

use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

/// A single audit record with its deduplication counter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditRecord {
    /// The recorded signature.
    pub signature: String,
    /// How many times this signature was seen within the window.
    pub occurrence_count: u64,
    /// When the record was first seen.
    pub first_seen: Instant,
    /// When the record was last seen.
    pub last_seen: Instant,
}

/// A bounded, window-deduplicating audit log.
pub struct AuditLog {
    window: Duration,
    max_entries: usize,
    records: HashMap<u64, AuditRecord>,
    order: VecDeque<u64>,
}

/// Inline FNV-1a (64-bit) hash of a byte slice.
#[must_use]
pub fn fnv1a(bytes: &[u8]) -> u64 {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut hash = OFFSET;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(PRIME);
    }
    hash
}

impl AuditLog {
    /// Create a log with the given deduplication `window` and `max_entries`
    /// bound.
    #[must_use]
    pub fn new(window: Duration, max_entries: usize) -> Self {
        Self {
            window,
            max_entries,
            records: HashMap::new(),
            order: VecDeque::new(),
        }
    }

    /// The deduplication window.
    #[must_use]
    pub fn window(&self) -> Duration {
        self.window
    }

    /// The maximum number of retained records.
    #[must_use]
    pub fn max_entries(&self) -> usize {
        self.max_entries
    }

    /// The current number of records.
    #[must_use]
    pub fn len(&self) -> usize {
        self.records.len()
    }

    /// Whether the log holds no records.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// Record `signature`, deduplicating within the window.
    ///
    /// Returns the FNV-1a key under which the signature is indexed.
    pub fn record(&mut self, signature: &str) -> u64 {
        let key = fnv1a(signature.as_bytes());
        let now = Instant::now();
        if let Some(existing) = self.records.get_mut(&key) {
            if now.duration_since(existing.last_seen) <= self.window {
                existing.occurrence_count = existing.occurrence_count.saturating_add(1);
                existing.last_seen = now;
                return key;
            }
            // L1 retention fix: the window expired, so the count restarts. Refresh
            // the existing record *in place* and keep its current slot in `order`
            // instead of pushing a duplicate key. Pushing here (the previous
            // behavior) left a stale duplicate in the `order` deque that was never
            // removed, so `order` could grow past `max_entries` and a stale entry
            // could evict a still-live record early. Keeping `order` unique keeps
            // it bounded to `max_entries` with O(1) per record. This affects
            // retention/eviction timing only — dedup correctness (the occurrence
            // count and the record itself) is unchanged.
            existing.signature = signature.to_owned();
            existing.occurrence_count = 1;
            existing.first_seen = now;
            existing.last_seen = now;
            return key;
        }
        self.evict(now);
        self.records.insert(
            key,
            AuditRecord {
                signature: signature.to_owned(),
                occurrence_count: 1,
                first_seen: now,
                last_seen: now,
            },
        );
        self.order.push_back(key);
        key
    }

    /// Look up the occurrence count for a signature, if present.
    #[must_use]
    pub fn occurrence_count(&self, signature: &str) -> Option<u64> {
        let key = fnv1a(signature.as_bytes());
        self.records.get(&key).map(|record| record.occurrence_count)
    }

    /// Drop the oldest records until there is room for one more.
    fn evict(&mut self, _now: Instant) {
        while self.records.len() >= self.max_entries {
            match self.order.pop_front() {
                Some(oldest) => {
                    self.records.remove(&oldest);
                }
                None => break,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicates_within_window_increment_count() {
        let mut log = AuditLog::new(Duration::from_secs(60), 16);
        log.record("roundtrip_failed");
        log.record("roundtrip_failed");
        log.record("roundtrip_failed");
        assert_eq!(log.len(), 1);
        assert_eq!(log.occurrence_count("roundtrip_failed"), Some(3));
    }

    #[test]
    fn distinct_signatures_are_separate_records() {
        let mut log = AuditLog::new(Duration::from_secs(60), 16);
        log.record("a");
        log.record("b");
        assert_eq!(log.len(), 2);
        assert_eq!(log.occurrence_count("a"), Some(1));
        assert_eq!(log.occurrence_count("b"), Some(1));
    }

    #[test]
    fn window_expiry_starts_a_new_record() {
        let mut log = AuditLog::new(Duration::from_millis(5), 16);
        log.record("x");
        std::thread::sleep(Duration::from_millis(20));
        log.record("x");
        // The stale record was replaced; the count restarts at 1.
        assert_eq!(log.occurrence_count("x"), Some(1));
        assert_eq!(log.len(), 1);
    }

    #[test]
    fn window_expiry_reinsert_does_not_duplicate_order_entries() {
        // Regression for the L1 retention bug: a window-expiry re-insert must not
        // leave a stale duplicate key in `order`. `order` stays unique and bounded
        // to the number of live records.
        let mut log = AuditLog::new(Duration::from_millis(5), 16);
        log.record("x");
        std::thread::sleep(Duration::from_millis(20));
        log.record("x");
        assert_eq!(log.occurrence_count("x"), Some(1));
        assert_eq!(log.len(), 1);
        assert_eq!(log.order.len(), log.records.len());
        assert_eq!(log.order.len(), 1);
    }

    #[test]
    fn bounded_log_evicts_oldest() {
        let mut log = AuditLog::new(Duration::from_secs(60), 2);
        log.record("a");
        log.record("b");
        log.record("c");
        assert_eq!(log.len(), 2);
        assert_eq!(log.occurrence_count("a"), None);
        assert_eq!(log.occurrence_count("c"), Some(1));
    }

    #[test]
    fn fnv1a_is_deterministic_and_distinct() {
        assert_eq!(fnv1a(b"abc"), fnv1a(b"abc"));
        assert_ne!(fnv1a(b"abc"), fnv1a(b"abd"));
    }
}
