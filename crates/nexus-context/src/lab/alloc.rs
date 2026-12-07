//! Allocation accounting for the format lab (F13).
//!
//! [`CountingAllocator`] wraps [`std::alloc::System`] and accumulates the
//! *net* number of bytes currently outstanding (allocated minus deallocated)
//! plus a cumulative allocated-byte counter. The `toon-lab` binary installs it
//! as the process `#[global_allocator]` (the `unsafe impl GlobalAlloc` lives in
//! that binary crate, keeping this library `#![forbid(unsafe_code)]`-clean) and
//! reads [`CountingAllocator::live_bytes`] through the runner's alloc probe.
//!
//! The counters are monotonic and `saturating`: an underflow (a deallocation
//! that predates the first measured allocation) clamps to zero rather than
//! wrapping.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

/// Allocation counters shared with the binary's global allocator.
///
/// The binary owns the `unsafe impl GlobalAlloc` and forwards every
/// allocate/deallocate/reallocate to the methods below, so all accounting logic
/// (and its overflow behaviour) is defined and unit-tested here in safe code.
pub struct CountingAllocator {
    allocated: AtomicU64,
    deallocated: AtomicU64,
    live: AtomicUsize,
}

impl CountingAllocator {
    /// Create a new, zeroed set of counters.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            allocated: AtomicU64::new(0),
            deallocated: AtomicU64::new(0),
            live: AtomicUsize::new(0),
        }
    }

    /// Record a successful allocation of `size` bytes.
    pub fn on_alloc(&self, size: usize) {
        self.allocated.fetch_add(size as u64, Ordering::Relaxed);
        self.live.fetch_add(size, Ordering::Relaxed);
    }

    /// Record a deallocation of `size` bytes (floored at zero live).
    pub fn on_dealloc(&self, size: usize) {
        self.deallocated.fetch_add(size as u64, Ordering::Relaxed);
        let _ = self
            .live
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |current| {
                Some(current.saturating_sub(size))
            });
    }

    /// Record a reallocation from `old_size` to `new_size` bytes.
    pub fn on_realloc(&self, old_size: usize, new_size: usize) {
        self.allocated.fetch_add(new_size as u64, Ordering::Relaxed);
        self.deallocated
            .fetch_add(old_size as u64, Ordering::Relaxed);
        if new_size >= old_size {
            self.live.fetch_add(new_size - old_size, Ordering::Relaxed);
        } else {
            let _ = self
                .live
                .try_update(Ordering::Relaxed, Ordering::Relaxed, |current| {
                    Some(current.saturating_sub(old_size - new_size))
                });
        }
    }

    /// Total bytes ever handed out by `alloc` (cumulative, saturating).
    #[must_use]
    pub fn allocated_bytes(&self) -> u64 {
        self.allocated.load(Ordering::Relaxed)
    }

    /// Total bytes ever returned by `dealloc` (cumulative, saturating).
    #[must_use]
    pub fn deallocated_bytes(&self) -> u64 {
        self.deallocated.load(Ordering::Relaxed)
    }

    /// Net bytes currently outstanding (`allocated - deallocated`, floored at 0).
    #[must_use]
    pub fn live_bytes(&self) -> u64 {
        self.live.load(Ordering::Relaxed) as u64
    }

    /// Reset all counters to zero. Intended for use between measured runs.
    pub fn reset(&self) {
        self.allocated.store(0, Ordering::Relaxed);
        self.deallocated.store(0, Ordering::Relaxed);
        self.live.store(0, Ordering::Relaxed);
    }
}

impl Default for CountingAllocator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counters_track_alloc_dealloc_realloc() {
        let allocator = CountingAllocator::new();
        assert_eq!(allocator.live_bytes(), 0);
        allocator.on_alloc(100);
        assert_eq!(allocator.allocated_bytes(), 100);
        assert_eq!(allocator.live_bytes(), 100);
        allocator.on_dealloc(40);
        assert_eq!(allocator.live_bytes(), 60);
        allocator.on_realloc(60, 30);
        assert_eq!(allocator.live_bytes(), 30);
        // Deallocating more than is live floors at zero.
        allocator.on_dealloc(1_000);
        assert_eq!(allocator.live_bytes(), 0);
        allocator.reset();
        assert_eq!(allocator.allocated_bytes(), 0);
        assert_eq!(allocator.live_bytes(), 0);
    }
}
