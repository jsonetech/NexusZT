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
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use super::error::ArbiterError;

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

    /// Snapshot all currently retained audit records.
    #[must_use]
    pub fn records(&self) -> Vec<&AuditRecord> {
        self.records.values().collect()
    }
}

/// Timestamped entry in [`RecentErrorsRing`] (C6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecentErrorEntry {
    /// The typed arbiter error.
    pub error: ArbiterError,
    /// When the error was recorded.
    pub timestamp: Instant,
}

/// Bounded O(1) ring buffer of recent errors for `/admin/errors` (C6).
#[derive(Debug)]
pub struct RecentErrorsRing {
    ring: VecDeque<RecentErrorEntry>,
    capacity: usize,
    total_errors: u64,
}

impl RecentErrorsRing {
    /// Create a ring buffer retaining at most `capacity` recent errors.
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        let cap = capacity.max(1);
        Self {
            ring: VecDeque::with_capacity(cap),
            capacity: cap,
            total_errors: 0,
        }
    }

    /// Record an error, evicting the oldest in O(1) when full.
    pub fn record(&mut self, error: ArbiterError) {
        self.total_errors = self.total_errors.saturating_add(1);
        if self.ring.len() >= self.capacity {
            self.ring.pop_front();
        }
        self.ring.push_back(RecentErrorEntry {
            error,
            timestamp: Instant::now(),
        });
    }

    /// Snapshot of currently retained recent errors.
    #[must_use]
    pub fn snapshot(&self) -> Vec<&RecentErrorEntry> {
        self.ring.iter().collect()
    }

    /// Total errors ever recorded into this ring.
    #[must_use]
    pub fn total_errors(&self) -> u64 {
        self.total_errors
    }

    /// Observed error rate per second over the retained ring window.
    #[must_use]
    pub fn rate_per_second(&self) -> f64 {
        if self.ring.len() < 2 {
            return 0.0;
        }
        let Some(first) = self.ring.front() else {
            return 0.0;
        };
        let Some(last) = self.ring.back() else {
            return 0.0;
        };
        let secs = last.timestamp.duration_since(first.timestamp).as_secs_f64();
        if secs <= 0.0 {
            0.0
        } else {
            (self.ring.len() - 1) as f64 / secs
        }
    }
}

/// Size-and-age rotation policy for [`RotatingAuditLog`] (C7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RotationPolicy {
    /// Rotate when the active file reaches or exceeds this many bytes.
    pub max_bytes: u64,
    /// Rotate when the active file is at least this old.
    pub max_age: Duration,
    /// Maximum number of rotated files to retain.
    pub max_files: u32,
}

impl RotationPolicy {
    /// Gateway production profile: 100 MB, 1 hour, 168 files (7 days).
    pub const GATEWAY: Self = Self {
        max_bytes: 100 * 1024 * 1024,
        max_age: Duration::from_secs(3600),
        max_files: 168,
    };

    /// Debug profile: 10 MB, 5 minutes, 24 files.
    pub const DEBUG: Self = Self {
        max_bytes: 10 * 1024 * 1024,
        max_age: Duration::from_secs(300),
        max_files: 24,
    };
}

/// Audit log rotation tracker enforcing both size and time limits (C7).
#[derive(Debug)]
pub struct RotatingAuditLog {
    base_path: PathBuf,
    current_size: u64,
    last_rotation: Instant,
    policy: RotationPolicy,
    current_index: u32,
    rotations: u64,
}

impl RotatingAuditLog {
    /// Create a rotation tracker at `base_path` with `policy`.
    #[must_use]
    pub fn new(base_path: PathBuf, policy: RotationPolicy) -> Self {
        Self {
            base_path,
            current_size: 0,
            last_rotation: Instant::now(),
            policy,
            current_index: 0,
            rotations: 0,
        }
    }

    /// Whether either the size threshold or age threshold has been reached.
    #[must_use]
    pub fn should_rotate(&self) -> bool {
        self.current_size >= self.policy.max_bytes
            || self.last_rotation.elapsed() >= self.policy.max_age
    }

    /// Path of the active log segment.
    #[must_use]
    pub fn active_path(&self) -> PathBuf {
        self.base_path
            .with_extension(format!("{}.log", self.current_index))
    }

    /// Base path configured for this log.
    #[must_use]
    pub fn base_path(&self) -> &Path {
        &self.base_path
    }

    /// Record `bytes_written` and rotate to the next segment when needed (C7).
    ///
    /// # Errors
    ///
    /// Returns an `std::io::Error` if writing to disk fails.
    pub fn write_line(&mut self, line: &[u8]) -> std::io::Result<bool> {
        let mut rotated = false;
        if self.should_rotate() {
            self.rotate_now()?;
            rotated = true;
        }
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.active_path())?;
        file.write_all(line)?;
        file.write_all(b"\n")?;
        self.current_size = self.current_size.saturating_add(line.len() as u64 + 1);
        Ok(rotated)
    }

    /// Force a rotation step, advancing the segment index modulo `max_files`.
    ///
    /// # Errors
    ///
    /// Returns an `std::io::Error` if creating the parent directory fails.
    pub fn rotate_now(&mut self) -> std::io::Result<()> {
        if let Some(parent) = self.base_path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let max_files = self.policy.max_files.max(1);
        self.current_index = (self.current_index + 1) % max_files;
        let next = self.active_path();
        if next.exists() {
            let _ = std::fs::remove_file(&next);
        }
        self.current_size = 0;
        self.last_rotation = Instant::now();
        self.rotations = self.rotations.saturating_add(1);
        Ok(())
    }

    /// Total number of rotations performed.
    #[must_use]
    pub fn rotations(&self) -> u64 {
        self.rotations
    }
}

/// Bit-flags selecting which audit sinks are active (C8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuditSinks(u8);

impl AuditSinks {
    /// Rotated file sink.
    pub const FILE: Self = Self(0b0000_0001);
    /// Standard output sink.
    pub const STDOUT: Self = Self(0b0000_0010);
    /// OpenTelemetry OTLP sink.
    pub const OTLP: Self = Self(0b0000_0100);
    /// Prometheus counter sink.
    pub const PROMETHEUS: Self = Self(0b0000_1000);
    /// All sinks enabled.
    pub const ALL: Self = Self(0b0000_1111);
    /// No sinks enabled.
    pub const NONE: Self = Self(0);

    /// Combine two sink sets.
    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Whether `self` contains all flags in `other`.
    #[must_use]
    pub const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    /// Raw bit representation.
    #[must_use]
    pub const fn bits(self) -> u8 {
        self.0
    }
}

/// Audit sink routing configuration (C8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuditConfig {
    /// Enabled output sinks.
    pub sinks: AuditSinks,
}

impl AuditConfig {
    /// Production profile: file + OTLP + Prometheus (no stdout).
    pub const PRODUCTION: Self = Self {
        sinks: AuditSinks::FILE
            .union(AuditSinks::OTLP)
            .union(AuditSinks::PROMETHEUS),
    };

    /// Debug profile: all sinks enabled.
    pub const DEBUG: Self = Self {
        sinks: AuditSinks::ALL,
    };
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
