//! A small, lazy, TTL cache with a composite key.
//!
//! [`TtlCache`] is a bounded, single-thread-owned map guarded by the caller
//! (the arbiter wraps it in a [`std::sync::Mutex`]). It provides:
//!
//! - **Lazy eviction on read**: an expired entry is dropped the moment it is
//!   observed, never by a background timer.
//! - **Sliding touch**: a successful read refreshes `last_touch`.
//! - **Atomic `get_or_set`**: the compute closure runs at most once per key
//!   while the cache is exclusively borrowed, so concurrent callers cannot
//!   double-compute.
//! - **Bounded capacity**: inserting past capacity evicts the least-recently
//!   touched entry.
//!
//! [`TtlCache::persist`] is a no-op that returns `Ok(false)`: the cache is
//! ephemeral and intentionally never written to disk.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use prometheus::{IntCounter, IntGauge, Opts, Registry};

/// A composite cache key: a block identifier, a format discriminant and a
/// digest of the block's content.
///
/// The caller-assigned `block_id` is **not** an identity for the content: the
/// gateway reuses small ids (a fixed `1`, a segment index) across unrelated
/// requests. Keying on the id alone would serve one request's converted block
/// to another, so [`FormatArbiter`](super::FormatArbiter) always builds its
/// keys with [`CacheKey::with_content`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CacheKey {
    /// Caller-assigned block identifier.
    pub block_id: u64,
    /// Stable format discriminant (see `Format::discriminant`).
    pub format: u8,
    /// SHA-256 digest of the block content (all zeroes for id-only keys).
    pub content: [u8; 32],
}

impl CacheKey {
    /// Build an id-only key from a block id and a format discriminant.
    ///
    /// The content digest is all zeroes, so two different payloads that share
    /// an id and format collide. Use [`CacheKey::with_content`] whenever the
    /// cached value is derived from the payload.
    #[must_use]
    pub const fn new(block_id: u64, format: u8) -> Self {
        Self {
            block_id,
            format,
            content: [0; 32],
        }
    }

    /// Build a key that also pins the SHA-256 digest of the block content.
    #[must_use]
    pub const fn with_content(block_id: u64, format: u8, content: [u8; 32]) -> Self {
        Self {
            block_id,
            format,
            content,
        }
    }
}

struct Entry<V> {
    value: V,
    inserted: Instant,
    last_touch: Instant,
}

/// A bounded TTL cache with lazy eviction and sliding touch.
pub struct TtlCache<V> {
    map: HashMap<CacheKey, Entry<V>>,
    ttl: Duration,
    capacity: usize,
}

impl<V: Clone> TtlCache<V> {
    /// Create a cache with the given time-to-live and maximum capacity.
    ///
    /// A `capacity` of `0` disables caching (every lookup misses).
    #[must_use]
    pub fn new(ttl: Duration, capacity: usize) -> Self {
        Self {
            map: HashMap::new(),
            ttl,
            capacity,
        }
    }

    /// The configured time-to-live.
    #[must_use]
    pub fn ttl(&self) -> Duration {
        self.ttl
    }

    /// The configured capacity.
    #[must_use]
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// The current number of live entries (expired entries are not counted
    /// until observed).
    #[must_use]
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// Whether the cache holds no entries.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Look up `key`, refreshing its touch time on a hit.
    ///
    /// An expired entry is removed and reported as a miss (lazy eviction).
    pub fn get(&mut self, key: CacheKey) -> Option<V> {
        let now = Instant::now();
        let expired = now.duration_since(self.map.get(&key)?.inserted) > self.ttl;
        if expired {
            self.map.remove(&key);
            return None;
        }
        let entry = self.map.get_mut(&key)?;
        entry.last_touch = now;
        Some(entry.value.clone())
    }

    /// Return the cached value for `key`, computing it with `compute` on a
    /// miss and caching the result.
    ///
    /// The closure runs at most once per call; because the cache is exclusively
    /// borrowed for the duration, the compute is atomic with respect to other
    /// `get_or_set` calls on the same cache.
    pub fn get_or_set<F>(&mut self, key: CacheKey, compute: F) -> V
    where
        F: FnOnce() -> V,
    {
        if let Some(value) = self.get(key) {
            return value;
        }
        let value = compute();
        self.insert(key, value.clone());
        value
    }

    /// Insert or replace `key`, evicting the least-recently touched entry when
    /// over capacity.
    fn insert(&mut self, key: CacheKey, value: V) {
        let now = Instant::now();
        if self.capacity == 0 {
            return;
        }
        // Drop a stale entry for the same key before re-inserting.
        self.map.remove(&key);
        while self.map.len() >= self.capacity {
            if !self.evict_one() {
                break;
            }
        }
        self.map.insert(
            key,
            Entry {
                value,
                inserted: now,
                last_touch: now,
            },
        );
    }

    /// Remove the least-recently touched entry. Returns `false` when empty.
    fn evict_one(&mut self) -> bool {
        let mut oldest: Option<CacheKey> = None;
        let mut oldest_touch = Instant::now();
        for (key, entry) in &self.map {
            if oldest.is_none() || entry.last_touch < oldest_touch {
                oldest = Some(*key);
                oldest_touch = entry.last_touch;
            }
        }
        match oldest {
            Some(key) => {
                self.map.remove(&key);
                true
            }
            None => false,
        }
    }

    /// Extend the TTL of an existing live entry without reallocating (B3).
    ///
    /// Returns `false` if the entry is missing or already expired (in which case
    /// it is lazily evicted).
    pub fn touch(&mut self, key: CacheKey, additional: Duration) -> bool {
        let now = Instant::now();
        let Some(entry) = self.map.get_mut(&key) else {
            return false;
        };
        if now.duration_since(entry.inserted) > self.ttl {
            self.map.remove(&key);
            return false;
        }
        entry.inserted = entry.inserted.checked_add(additional).unwrap_or(now);
        entry.last_touch = now;
        true
    }

    /// Whether `block_id` is cached under any format discriminant or content
    /// digest (B5).
    #[must_use]
    pub fn contains_any(&self, block_id: u64) -> bool {
        self.map.keys().any(|k| k.block_id == block_id)
    }

    /// Whether `block_id` is cached under the exact `format` discriminant, for
    /// any content digest (B5).
    #[must_use]
    pub fn contains_format(&self, block_id: u64, format: u8) -> bool {
        self.map
            .keys()
            .any(|k| k.block_id == block_id && k.format == format)
    }

    /// The cache is ephemeral; this never writes to disk.
    ///
    /// # Errors
    ///
    /// Always returns `Ok(false)` (nothing was persisted).
    pub fn persist(&self) -> Result<bool, std::io::Error> {
        Ok(false)
    }
}

/// First-class Prometheus observability for [`TtlCache`] (B7).
pub struct CacheMetrics {
    /// Total cache hits.
    pub hits: IntCounter,
    /// Total cache misses.
    pub misses: IntCounter,
    /// Entries evicted lazily on TTL expiry.
    pub evicted_ttl: IntCounter,
    /// Entries evicted due to capacity pressure.
    pub evicted_pressure: IntCounter,
    /// Current live entry count.
    pub entries: IntGauge,
    /// Estimated tokens saved across cached conversions.
    pub estimated_tokens_saved: IntCounter,
}

impl CacheMetrics {
    /// Register cache metrics into `registry` (B7).
    ///
    /// # Errors
    ///
    /// Returns a `prometheus::Error` if any metric fails to register.
    pub fn new(registry: &Registry) -> Result<Self, prometheus::Error> {
        let hits = IntCounter::with_opts(Opts::new("toon_cache_hits_total", "Cache hits"))?;
        let misses = IntCounter::with_opts(Opts::new("toon_cache_misses_total", "Cache misses"))?;
        let evicted_ttl = IntCounter::with_opts(Opts::new(
            "toon_cache_evicted_ttl_total",
            "Entries evicted by TTL",
        ))?;
        let evicted_pressure = IntCounter::with_opts(Opts::new(
            "toon_cache_evicted_pressure_total",
            "Entries evicted by pressure",
        ))?;
        let entries = IntGauge::with_opts(Opts::new("toon_cache_entries", "Current entries"))?;
        let estimated_tokens_saved = IntCounter::with_opts(Opts::new(
            "toon_tokens_saved_total",
            "Estimated tokens saved vs JSON",
        ))?;

        registry.register(Box::new(hits.clone()))?;
        registry.register(Box::new(misses.clone()))?;
        registry.register(Box::new(evicted_ttl.clone()))?;
        registry.register(Box::new(evicted_pressure.clone()))?;
        registry.register(Box::new(entries.clone()))?;
        registry.register(Box::new(estimated_tokens_saved.clone()))?;

        Ok(Self {
            hits,
            misses,
            evicted_ttl,
            evicted_pressure,
            entries,
            estimated_tokens_saved,
        })
    }

    /// Derived hit ratio in `[0.0, 1.0]`.
    #[must_use]
    pub fn hit_ratio(&self) -> f64 {
        let h = self.hits.get() as f64;
        let m = self.misses.get() as f64;
        if h + m == 0.0 {
            0.0
        } else {
            h / (h + m)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn miss_then_hit_reports_and_touches() {
        let mut cache = TtlCache::new(Duration::from_secs(60), 8);
        let key = CacheKey::new(1, 0);
        assert_eq!(cache.get(key), None);
        assert_eq!(cache.get_or_set(key, || 7), 7);
        assert_eq!(cache.get(key), Some(7));
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn expired_entry_is_evicted_lazily_on_get() {
        let mut cache = TtlCache::new(Duration::from_millis(5), 8);
        let key = CacheKey::new(2, 0);
        cache.get_or_set(key, || 11);
        std::thread::sleep(Duration::from_millis(20));
        // The expired entry is dropped on the next read.
        assert_eq!(cache.get(key), None);
        assert!(cache.is_empty());
    }

    #[test]
    fn composite_key_separates_formats() {
        let mut cache = TtlCache::new(Duration::from_secs(60), 8);
        let json = CacheKey::new(3, 0);
        let yaml = CacheKey::new(3, 1);
        cache.get_or_set(json, || "json");
        cache.get_or_set(yaml, || "yaml");
        assert_eq!(cache.get(json), Some("json"));
        assert_eq!(cache.get(yaml), Some("yaml"));
        assert_eq!(cache.len(), 2);
    }

    #[test]
    fn capacity_evicts_least_recently_touched() {
        let mut cache = TtlCache::new(Duration::from_secs(60), 2);
        cache.get_or_set(CacheKey::new(1, 0), || 1);
        cache.get_or_set(CacheKey::new(2, 0), || 2);
        // Touch key 1 so key 2 becomes the least-recently used.
        assert_eq!(cache.get(CacheKey::new(1, 0)), Some(1));
        cache.get_or_set(CacheKey::new(3, 0), || 3);
        assert_eq!(cache.get(CacheKey::new(2, 0)), None);
        assert_eq!(cache.get(CacheKey::new(1, 0)), Some(1));
        assert_eq!(cache.get(CacheKey::new(3, 0)), Some(3));
    }

    #[test]
    fn content_digest_separates_entries_with_the_same_block_id() {
        let mut cache = TtlCache::new(Duration::from_secs(60), 8);
        let first = CacheKey::with_content(1, 0, [1; 32]);
        let second = CacheKey::with_content(1, 0, [2; 32]);
        cache.get_or_set(first, || "first");
        // Same id and format, different content: must be a miss.
        assert_eq!(cache.get(second), None);
        cache.get_or_set(second, || "second");
        assert_eq!(cache.get(first), Some("first"));
        assert_eq!(cache.get(second), Some("second"));
        assert_eq!(cache.len(), 2);
        // Introspection ignores the digest.
        assert!(cache.contains_any(1));
        assert!(cache.contains_format(1, 0));
        assert!(!cache.contains_format(1, 1));
        assert!(!cache.contains_any(2));
    }

    #[test]
    fn persist_is_ephemeral() {
        let cache = TtlCache::<u32>::new(Duration::from_secs(1), 4);
        assert_eq!(cache.persist().ok(), Some(false));
    }
}
