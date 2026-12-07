//! Per-run metrics and a Prometheus exporter for the format lab (F13).
//!
//! A [`RunMetrics`] captures everything a single measured run produces: token
//! counts, savings, latency percentiles, allocation bytes, round-trip failures,
//! cache hit ratio and the [`ArbiterFactors`] sub-scores. [`LabRegistry`] holds
//! the per-toggle Prometheus collectors and exposes them in the Prometheus text
//! exposition format via [`LabRegistry::encode`].

use std::time::Duration;

use prometheus::{Encoder, HistogramVec, IntCounterVec, Opts, Registry, TextEncoder};

use crate::format_arbiter::ArbiterFactors;

/// The measured metrics for one run of the corpus under one toggle config.
#[derive(Debug, Clone, PartialEq)]
pub struct RunMetrics {
    /// Number of corpus blocks processed.
    pub blocks: usize,
    /// Estimated tokens before compression (summed over blocks).
    pub tokens_in: u64,
    /// Estimated tokens after compression (summed over blocks).
    pub tokens_out: u64,
    /// Token savings as a percentage in `[0, 100]`.
    pub savings_pct: f64,
    /// Median (p50) latency per block, in nanoseconds.
    pub latency_p50_ns: u64,
    /// Tail (p99) latency per block, in nanoseconds.
    pub latency_p99_ns: u64,
    /// Net allocation bytes observed during the run (0 when no allocator is
    /// installed).
    pub alloc_bytes: u64,
    /// How many blocks failed the mandatory round-trip.
    pub round_trip_failures: u64,
    /// Cache hit ratio in `[0, 1]` (0 when caching is disabled).
    pub cache_hit_ratio: f64,
    /// Mean of each [`ArbiterFactors`] sub-score across blocks that produced a
    /// decision.
    pub factors: ArbiterFactors,
    /// Number of pattern-level verification checks that passed in this run.
    pub checks_passed: u64,
    /// Percentage of the 53 audited patterns verified (`100 * checks / 53`).
    pub effectiveness_pct: f64,
    /// Measured empty-loop instrument overhead per block, in nanoseconds (D5).
    pub instrument_cost_ns: u64,
}

impl RunMetrics {
    /// The token-savings percentage as `100 * (in - out) / in`, or `0` when the
    /// input is empty.
    #[must_use]
    pub fn savings_pct(tokens_in: u64, tokens_out: u64) -> f64 {
        if tokens_in == 0 {
            0.0
        } else {
            let saved = tokens_in.saturating_sub(tokens_out);
            100.0 * saved as f64 / tokens_in as f64
        }
    }

    /// Compute a percentile (nearest-rank) from an unsorted slice of samples.
    ///
    /// Returns `0` for an empty slice. `pct` is clamped to `[0, 100]`.
    #[must_use]
    pub fn percentile(samples: &[u64], pct: u8) -> u64 {
        if samples.is_empty() {
            return 0;
        }
        let mut sorted = samples.to_vec();
        sorted.sort_unstable();
        let pct = u32::from(pct.min(100));
        // Nearest-rank: rank = ceil(pct/100 * n), 1-based, clamped to n.
        let rank = (pct as u64 * sorted.len() as u64).div_ceil(100);
        let index = (rank.max(1).min(sorted.len() as u64) - 1) as usize;
        sorted[index]
    }
}

/// Prometheus collectors for the lab, keyed by toggle-config label.
///
/// Each metric is a `*Vec` labelled by `config` (e.g. `baseline`, `A7`, `all`)
/// so a single registry holds every configuration's results side by side for a
/// joint report. The registry is private to the lab; nothing here touches the
/// process default registry.
pub struct LabRegistry {
    registry: Registry,
    tokens_in: IntCounterVec,
    tokens_out: IntCounterVec,
    savings_pct: HistogramVec,
    latency: HistogramVec,
    alloc_bytes: IntCounterVec,
    round_trip_failures: IntCounterVec,
    cache_hits: IntCounterVec,
    cache_lookups: IntCounterVec,
}

impl LabRegistry {
    /// Create and register all lab collectors.
    ///
    /// # Errors
    ///
    /// Returns a `prometheus::Error` if a collector cannot be created or
    /// registered (e.g. a duplicate name).
    pub fn new() -> Result<Self, prometheus::Error> {
        let registry = Registry::new();
        let tokens_in = IntCounterVec::new(
            Opts::new("lab_tokens_in_total", "Estimated tokens before compression"),
            &["config"],
        )?;
        let tokens_out = IntCounterVec::new(
            Opts::new("lab_tokens_out_total", "Estimated tokens after compression"),
            &["config"],
        )?;
        let savings_pct = HistogramVec::new(
            prometheus::HistogramOpts::new("lab_savings_pct", "Token savings percentage per run")
                .buckets(vec![0.0, 10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 80.0, 100.0]),
            &["config"],
        )?;
        let latency = HistogramVec::new(
            prometheus::HistogramOpts::new("lab_latency_seconds", "Per-block latency in seconds")
                .buckets(vec![
                    0.000_001, 0.000_005, 0.000_010, 0.000_050, 0.000_100, 0.001_000, 0.010_000,
                ]),
            &["config"],
        )?;
        let alloc_bytes = IntCounterVec::new(
            Opts::new("lab_alloc_bytes", "Net allocation bytes"),
            &["config"],
        )?;
        let round_trip_failures = IntCounterVec::new(
            Opts::new("lab_round_trip_failures_total", "Round-trip failures"),
            &["config"],
        )?;
        let cache_hits =
            IntCounterVec::new(Opts::new("lab_cache_hits_total", "Cache hits"), &["config"])?;
        let cache_lookups = IntCounterVec::new(
            Opts::new("lab_cache_lookups_total", "Cache lookups"),
            &["config"],
        )?;

        registry.register(Box::new(tokens_in.clone()))?;
        registry.register(Box::new(tokens_out.clone()))?;
        registry.register(Box::new(savings_pct.clone()))?;
        registry.register(Box::new(latency.clone()))?;
        registry.register(Box::new(alloc_bytes.clone()))?;
        registry.register(Box::new(round_trip_failures.clone()))?;
        registry.register(Box::new(cache_hits.clone()))?;
        registry.register(Box::new(cache_lookups.clone()))?;

        Ok(Self {
            registry,
            tokens_in,
            tokens_out,
            savings_pct,
            latency,
            alloc_bytes,
            round_trip_failures,
            cache_hits,
            cache_lookups,
        })
    }

    /// Record one run's metrics under the given `config` label.
    pub fn record(&self, config: &str, metrics: &RunMetrics) {
        self.tokens_in
            .with_label_values(&[config])
            .inc_by(metrics.tokens_in);
        self.tokens_out
            .with_label_values(&[config])
            .inc_by(metrics.tokens_out);
        self.savings_pct
            .with_label_values(&[config])
            .observe(metrics.savings_pct);
        // Record the mean per-block latency as a representative sample.
        let per_block = if metrics.blocks == 0 {
            0.0
        } else {
            (metrics.latency_p50_ns as f64) / 1e9
        };
        self.latency.with_label_values(&[config]).observe(per_block);
        self.alloc_bytes
            .with_label_values(&[config])
            .inc_by(metrics.alloc_bytes);
        self.round_trip_failures
            .with_label_values(&[config])
            .inc_by(metrics.round_trip_failures);
        let lookups = metrics.blocks as u64;
        let hits = (metrics.cache_hit_ratio * lookups as f64).round() as u64;
        self.cache_hits.with_label_values(&[config]).inc_by(hits);
        self.cache_lookups
            .with_label_values(&[config])
            .inc_by(lookups);
    }

    /// Encode every recorded metric in the Prometheus text exposition format.
    ///
    /// # Errors
    ///
    /// Returns a `prometheus::Error` if encoding fails.
    pub fn encode(&self) -> Result<String, prometheus::Error> {
        let encoder = TextEncoder::new();
        let mut buffer = Vec::new();
        encoder.encode(&self.registry.gather(), &mut buffer)?;
        String::from_utf8(buffer)
            .map_err(|_| prometheus::Error::Msg("prometheus output was not UTF-8".to_owned()))
    }
}

/// A single labelled latency observation in seconds, for tests.
#[must_use]
pub fn latency_seconds(nanos: u64) -> f64 {
    Duration::from_nanos(nanos).as_secs_f64()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn savings_pct_is_percentage() {
        assert!((RunMetrics::savings_pct(100, 40) - 60.0).abs() < 1e-9);
        assert_eq!(RunMetrics::savings_pct(0, 0), 0.0);
        assert_eq!(RunMetrics::savings_pct(10, 20), 0.0);
    }

    #[test]
    fn percentile_uses_nearest_rank() {
        let samples = vec![10, 20, 30, 40, 50];
        assert_eq!(RunMetrics::percentile(&samples, 50), 30);
        assert_eq!(RunMetrics::percentile(&samples, 99), 50);
        assert_eq!(RunMetrics::percentile(&samples, 0), 10);
        assert_eq!(RunMetrics::percentile(&[], 50), 0);
    }

    #[test]
    fn registry_records_and_encodes() {
        let lab = LabRegistry::new().expect("registry should build");
        let metrics = RunMetrics {
            blocks: 3,
            tokens_in: 100,
            tokens_out: 40,
            savings_pct: 60.0,
            latency_p50_ns: 1_000,
            latency_p99_ns: 5_000,
            alloc_bytes: 2_048,
            round_trip_failures: 1,
            cache_hit_ratio: 0.5,
            factors: ArbiterFactors::all_ones(),
            checks_passed: 0,
            effectiveness_pct: 0.0,
            instrument_cost_ns: 0,
        };
        lab.record("baseline", &metrics);
        let text = lab.encode().expect("encode should succeed");
        assert!(text.contains("lab_tokens_in_total"));
        assert!(text.contains("config=\"baseline\""));
    }
}
