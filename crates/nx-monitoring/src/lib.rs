//! P1 operational counters for the NexusZT invariants.
//!
//! These four counters exist so a regression in a load-bearing invariant shows up
//! on the existing Prometheus `/metrics` surface (nexus-gateway) *before* it becomes
//! a silent correctness incident. Each counter is defined here with the exact
//! increment point documented; the gateway registers them into its
//! `metrics_registry` at startup (see `nexus_gateway::state::AppState::new`).
//!
//! # Counters and their increment points
//!
//! | Counter | Meaning | Increment site (owner crate) |
//! |---------|---------|------------------------------|
//! | `nexus_sealer_latch_total` | A receipt sealer latch tripped: sealing was
//!   refused because the log was not in a sealable state (fail-closed). |
//!   `nexus-acp` receipt sealing path / gateway sealer that calls it. |
//! | `nexus_canonical_hash_mismatch_total` | A canonical-hash mismatch between the
//!   Rust (`serde_json::to_vec`) and Go (`json.Encoder`) journal canonicalization
//!   (roadmap R2). The journal export aborts on mismatch; the counter records it. |
//!   `nx-evidence-export` journal canonicalization / `internal/d2wire` R2 check. |
//! | `nexus_crypto_panic_caught_total` | A panic raised inside a crypto primitive
//!   was caught (e.g. via `catch_unwind` around a signing/verification call) and
//!   converted to an error instead of aborting the process. |
//!   The crypto adapter that wraps the panicking primitive. |
//! | `nexus_gap_receipts_total` | A gap receipt was emitted: a checkpoint revealed
//!   a gap in the monotonic log that the local node had not seen. |
//!   `nexus-acp` log-sync / gap-detection path. |
//!
//! # Honest status
//!
//! The counters are *materialized and registered* so the metric names, labels and
//! help text are real and scrapeable. The increment sites listed above are the
//! intended owners; wiring each `inc()` into its owner is a follow-up that must not
//! be faked. Until a site calls [`Counters::record_*`], the counter reads zero,
//! which is the correct "no incident observed" value — not a green light.

#![forbid(unsafe_code)]

use prometheus::{IntCounter, Registry};
use std::sync::OnceLock;

/// The four P1 counters, registered once per process.
#[derive(Clone, Debug)]
pub struct Counters {
    /// Sealer latch tripped (sealing refused, fail-closed).
    pub sealer_latch: IntCounter,
    /// Canonical-hash mismatch between Rust and Go journal canonicalization (R2).
    pub canonical_hash_mismatch: IntCounter,
    /// Crypto panic caught and converted to an error.
    pub crypto_panic_caught: IntCounter,
    /// Gap receipt emitted (log gap detected).
    pub gap_receipts: IntCounter,
}

static COUNTERS: OnceLock<Counters> = OnceLock::new();

impl Counters {
    /// Registers the four P1 counters into `registry` (idempotent per process).
    ///
    /// Returns the already-registered [`Counters`] on subsequent calls.
    pub fn register(registry: &Registry) -> prometheus::Result<Counters> {
        if let Some(c) = COUNTERS.get() {
            return Ok(c.clone());
        }
        let sealer_latch = IntCounter::new(
            "nexus_sealer_latch_total",
            "Receipt sealer latch tripped: sealing refused because the log was not sealable (fail-closed).",
        )?;
        let canonical_hash_mismatch = IntCounter::new(
            "nexus_canonical_hash_mismatch_total",
            "Canonical-hash mismatch between Rust and Go journal canonicalization (roadmap R2).",
        )?;
        let crypto_panic_caught = IntCounter::new(
            "nexus_crypto_panic_caught_total",
            "Panic raised inside a crypto primitive, caught and converted to an error.",
        )?;
        let gap_receipts = IntCounter::new(
            "nexus_gap_receipts_total",
            "Gap receipt emitted: a checkpoint revealed a gap in the monotonic log.",
        )?;
        registry.register(Box::new(sealer_latch.clone()))?;
        registry.register(Box::new(canonical_hash_mismatch.clone()))?;
        registry.register(Box::new(crypto_panic_caught.clone()))?;
        registry.register(Box::new(gap_receipts.clone()))?;
        let counters = Counters {
            sealer_latch,
            canonical_hash_mismatch,
            crypto_panic_caught,
            gap_receipts,
        };
        let _ = COUNTERS.set(counters.clone());
        Ok(counters)
    }

    /// Returns the process-wide counters if they have been registered.
    #[must_use]
    pub fn get() -> Option<Counters> {
        COUNTERS.get().cloned()
    }

    /// Records one sealer-latch trip.
    pub fn record_sealer_latch(&self) {
        self.sealer_latch.inc();
    }

    /// Records one canonical-hash mismatch (R2).
    pub fn record_canonical_hash_mismatch(&self) {
        self.canonical_hash_mismatch.inc();
    }

    /// Records one caught crypto panic.
    pub fn record_crypto_panic_caught(&self) {
        self.crypto_panic_caught.inc();
    }

    /// Records one emitted gap receipt.
    pub fn record_gap_receipts(&self) {
        self.gap_receipts.inc();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_all_four_counters_with_stable_names() {
        let registry = Registry::new();
        let c = Counters::register(&registry).expect("register");
        c.record_sealer_latch();
        c.record_canonical_hash_mismatch();
        c.record_crypto_panic_caught();
        c.record_gap_receipts();

        let families = registry.gather();
        let names: Vec<&str> = families.iter().map(|f| f.name()).collect();
        assert!(names.contains(&"nexus_sealer_latch_total"));
        assert!(names.contains(&"nexus_canonical_hash_mismatch_total"));
        assert!(names.contains(&"nexus_crypto_panic_caught_total"));
        assert!(names.contains(&"nexus_gap_receipts_total"));

        // Each counter advanced by exactly one.
        for f in &families {
            let total: i64 = f
                .get_metric()
                .iter()
                .map(|m| m.get_counter().get_value() as i64)
                .sum();
            assert_eq!(
                total,
                1,
                "counter should be 1, got {total} for {}",
                f.name()
            );
        }
    }

    #[test]
    fn register_is_idempotent() {
        let registry = Registry::new();
        let a = Counters::register(&registry).expect("first");
        let b = Counters::register(&registry).expect("second");
        assert_eq!(a.sealer_latch.get(), b.sealer_latch.get());
    }
}
