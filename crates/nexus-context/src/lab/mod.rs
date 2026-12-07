//! Experimental format-lab benchmark harness with per-pattern toggles (F13).
//!
//! This module is **experimental** and opt-in: nothing here changes the default
//! behaviour of [`FormatArbiter`](crate::FormatArbiter),
//! [`PromptPreprocessor`](crate::PromptPreprocessor) or any other entry point.
//! It exists so each audited pattern's impact can be measured **independently**
//! (single-pattern-ON vs. baseline) and **jointly** (all-ON vs. baseline).
//!
//! Pieces:
//! - [`toggles`] — a [`PatternId`] for all 38 audited ids and a
//!   [`ToggleConfig`] (one bool per pattern, all default OFF, env/parse driven).
//! - [`corpus`] — a deterministic, representative corpus (JSON/YAML/TOON;
//!   uniform/nested/heterogeneous; small/medium/large).
//! - [`runner`] — runs the corpus through the entry points under a config.
//! - [`metrics`] — per-run [`RunMetrics`] and a Prometheus [`LabRegistry`].
//! - [`report`] — baseline-vs-each-vs-all JSON + Markdown report.
//! - [`alloc`] — an optional counting global allocator (installed by the binary).
//!
//! The `toon-lab` binary (`src/bin/toon-lab.rs`) wires these together and writes
//! `lab-report.json`, `lab-report.md` and `lab-metrics.prom`.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod alloc;
pub mod corpus;
pub mod metrics;
pub mod quality;
pub mod report;
pub mod runner;
pub mod toggles;

pub use alloc::CountingAllocator;
pub use corpus::{default_corpus, CorpusBlock};
pub use metrics::{LabRegistry, RunMetrics};
pub use quality::Provenance;
pub use report::{build_report, LabReport, ReportRow};
pub use runner::run;
pub use toggles::{PatternId, PatternState, ToggleConfig};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_all_off_is_a_no_op_vs_baseline() {
        // The all-OFF config IS the baseline; running it twice is byte-identical.
        let corpus = default_corpus();
        let first = run(&corpus, ToggleConfig::all_off());
        let second = run(&corpus, ToggleConfig::default());
        // Timing fields may differ run-to-run; compare the deterministic metrics.
        assert_eq!(first.tokens_in, second.tokens_in);
        assert_eq!(first.tokens_out, second.tokens_out);
        assert_eq!(first.blocks, second.blocks);
        assert_eq!(first.round_trip_failures, second.round_trip_failures);
    }

    #[test]
    fn each_wired_toggle_changes_a_metric() {
        // For every wired pattern, enabling only it must move at least one
        // deterministic metric away from the all-OFF baseline.
        let corpus = default_corpus();
        let baseline = run(&corpus, ToggleConfig::all_off());
        for id in PatternId::ALL.into_iter().filter(|id| id.is_wired()) {
            let metrics = run(&corpus, ToggleConfig::only(id));
            let changed = metrics.tokens_in != baseline.tokens_in
                || metrics.tokens_out != baseline.tokens_out
                || metrics.savings_pct != baseline.savings_pct
                || metrics.cache_hit_ratio != baseline.cache_hit_ratio
                || metrics.round_trip_failures != baseline.round_trip_failures
                || metrics.factors != baseline.factors
                || metrics.checks_passed != baseline.checks_passed;
            assert!(changed, "toggle {} did not move any metric", id.code());
        }
    }

    #[test]
    fn report_is_generated_and_parseable() {
        let corpus = default_corpus();
        let report = build_report(&corpus);
        let parsed: serde_json::Value =
            serde_json::from_str(&report.json).expect("report json must parse");
        assert!(parsed["rows"].is_array());
        assert!(!report.markdown.is_empty());
    }
}
