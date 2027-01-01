// SPDX-License-Identifier: Apache-2.0
//! Clean-room pure-Rust telemetry counters & bounded latency summaries
//! inspired by `deepseek-ai/deepseek-harness` (`packages/telemetry`, MIT).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Deterministic percentile summary computed from recorded latency samples.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LatencySummary {
    pub count: usize,
    pub p50_ms: u64,
    pub p95_ms: u64,
    pub max_ms: u64,
}

/// Snapshot of all counters and latency summaries.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TelemetrySnapshot {
    pub counters: BTreeMap<String, u64>,
    pub gauges: BTreeMap<String, i64>,
    pub latencies: BTreeMap<String, LatencySummary>,
}

/// Lightweight in-memory telemetry registry with bounded per-series retention.
#[derive(Debug, Clone)]
pub struct TelemetryRegistry {
    max_samples: usize,
    counters: BTreeMap<String, u64>,
    gauges: BTreeMap<String, i64>,
    samples: BTreeMap<String, Vec<u64>>,
}

impl Default for TelemetryRegistry {
    fn default() -> Self {
        Self::new(256)
    }
}

fn percentile(sorted: &[u64], pct: usize) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let idx = ((sorted.len() - 1) * pct) / 100;
    sorted[idx]
}

impl TelemetryRegistry {
    pub fn new(max_samples: usize) -> Self {
        Self {
            max_samples: max_samples.max(1),
            counters: BTreeMap::new(),
            gauges: BTreeMap::new(),
            samples: BTreeMap::new(),
        }
    }

    pub fn inc(&mut self, name: impl Into<String>, delta: u64) {
        let entry = self.counters.entry(name.into()).or_insert(0);
        *entry = entry.saturating_add(delta);
    }

    pub fn set_gauge(&mut self, name: impl Into<String>, value: i64) {
        self.gauges.insert(name.into(), value);
    }

    pub fn record_latency(&mut self, name: impl Into<String>, elapsed_ms: u64) {
        let list = self.samples.entry(name.into()).or_default();
        if list.len() >= self.max_samples {
            list.remove(0);
        }
        list.push(elapsed_ms);
    }

    pub fn snapshot(&self) -> TelemetrySnapshot {
        let mut latencies = BTreeMap::new();
        for (name, vals) in &self.samples {
            let mut sorted = vals.clone();
            sorted.sort_unstable();
            latencies.insert(
                name.clone(),
                LatencySummary {
                    count: sorted.len(),
                    p50_ms: percentile(&sorted, 50),
                    p95_ms: percentile(&sorted, 95),
                    max_ms: sorted.last().copied().unwrap_or(0),
                },
            );
        }
        TelemetrySnapshot {
            counters: self.counters.clone(),
            gauges: self.gauges.clone(),
            latencies,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn telemetry_tracks_counters_gauges_and_bounded_percentiles() {
        let mut reg = TelemetryRegistry::new(5);
        reg.inc("turn.ok", 2);
        reg.set_gauge("active.sessions", 1);
        for v in [10, 20, 30, 40, 50, 100] {
            reg.record_latency("llm.ms", v);
        }
        let snap = reg.snapshot();
        assert_eq!(snap.counters.get("turn.ok"), Some(&2));
        assert_eq!(snap.gauges.get("active.sessions"), Some(&1));
        let lat = snap.latencies.get("llm.ms").unwrap();
        assert_eq!(lat.count, 5);
        assert_eq!(lat.max_ms, 100);
        assert_eq!(lat.p50_ms, 40);
    }
}
