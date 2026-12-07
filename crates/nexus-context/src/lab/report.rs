//! Baseline-vs-toggle report generation (F13).
//!
//! [`build_report`] runs the corpus once per configuration (baseline all-OFF,
//! each wired single-pattern-ON, and all-ON) and renders both a machine-readable
//! JSON document and a human-readable Markdown table with absolute and
//! percentage deltas against the baseline.

use serde_json::{json, Value};

use crate::lab::corpus::CorpusBlock;
use crate::lab::metrics::RunMetrics;
use crate::lab::quality::Provenance;
use crate::lab::runner;
use crate::lab::toggles::{PatternId, ToggleConfig};

/// One configuration's label, provenance, and measured metrics in the report.
#[derive(Debug, Clone, PartialEq)]
pub struct ReportRow {
    /// The configuration label (`baseline`, a pattern code, or `all`).
    pub label: String,
    /// Evidence provenance tag (D9).
    pub provenance: Provenance,
    /// The measured metrics for this configuration.
    pub metrics: RunMetrics,
}

/// A full report: the ordered rows plus rendered JSON and Markdown.
#[derive(Debug, Clone, PartialEq)]
pub struct LabReport {
    /// One row per configuration, baseline first.
    pub rows: Vec<ReportRow>,
    /// The serialized JSON document.
    pub json: String,
    /// The rendered Markdown document.
    pub markdown: String,
}

/// Build a report comparing baseline, each wired single pattern, and all-on.
///
/// The order is deterministic: baseline, then every [`PatternId::is_wired`]
/// pattern in declaration order, then `all`.
#[must_use]
pub fn build_report(corpus: &[CorpusBlock]) -> LabReport {
    let mut rows = Vec::new();

    let baseline = runner::run(corpus, ToggleConfig::all_off());
    rows.push(ReportRow {
        label: "baseline".to_owned(),
        provenance: Provenance::Measured,
        metrics: baseline.clone(),
    });

    for id in PatternId::ALL.into_iter().filter(|id| id.is_wired()) {
        let metrics = runner::run(corpus, ToggleConfig::only(id));
        rows.push(ReportRow {
            label: id.code().to_owned(),
            provenance: Provenance::Measured,
            metrics,
        });
    }

    let all = runner::run(corpus, ToggleConfig::all_on());
    rows.push(ReportRow {
        label: "all".to_owned(),
        provenance: Provenance::Measured,
        metrics: all,
    });

    let json = render_json(&rows);
    let markdown = render_markdown(&rows);
    LabReport {
        rows,
        json,
        markdown,
    }
}

/// Compute the percentage delta of `value` relative to `baseline`.
///
/// Returns `0.0` when `baseline` is `0` (delta undefined -> reported as 0).
#[must_use]
pub fn pct_delta(baseline: f64, value: f64) -> f64 {
    if baseline == 0.0 {
        0.0
    } else {
        100.0 * (value - baseline) / baseline
    }
}

fn row_json(row: &ReportRow, baseline: &RunMetrics) -> Value {
    let m = &row.metrics;
    json!({
        "label": row.label,
        "provenance": row.provenance.as_str(),
        "blocks": m.blocks,
        "checks_passed": m.checks_passed,
        "effectiveness_pct": m.effectiveness_pct,
        "instrument_cost_ns": m.instrument_cost_ns,
        "tokens_in": m.tokens_in,
        "tokens_out": m.tokens_out,
        "savings_pct": m.savings_pct,
        "savings_pct_delta": m.savings_pct - baseline.savings_pct,
        "latency_p50_ns": m.latency_p50_ns,
        "latency_p99_ns": m.latency_p99_ns,
        "alloc_bytes": m.alloc_bytes,
        "round_trip_failures": m.round_trip_failures,
        "cache_hit_ratio": m.cache_hit_ratio,
        "factors": {
            "size": m.factors.size,
            "uniformity": m.factors.uniformity,
            "provider": m.factors.provider,
            "reliability": m.factors.reliability,
            "savings": m.factors.savings,
            "roundtrip": m.factors.roundtrip,
        },
    })
}

fn render_json(rows: &[ReportRow]) -> String {
    let baseline = &rows
        .first()
        .map(|r| r.metrics.clone())
        .unwrap_or_else(|| runner::run(&[], ToggleConfig::all_off()));
    let body: Vec<Value> = rows.iter().map(|row| row_json(row, baseline)).collect();
    let doc = json!({
        "schema": "nexus-format-lab/v1",
        "baseline": "baseline",
        "rows": body,
    });
    serde_json::to_string_pretty(&doc).unwrap_or_else(|_| "{}".to_owned())
}

fn render_markdown(rows: &[ReportRow]) -> String {
    let baseline = rows
        .first()
        .map(|r| r.metrics.clone())
        .unwrap_or_else(|| runner::run(&[], ToggleConfig::all_off()));

    let mut out = String::new();
    out.push_str("# Format Lab Report (F13)\n\n");
    out.push_str(
        "| config | provenance | checks | eff_% | tokens_in | tokens_out | savings_pct | Δ savings | p50 ns | p99 ns | instr ns | alloc_bytes | rt_fail | cache_hit | size | unif | savings_f |\n",
    );
    out.push_str(
        "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |\n",
    );
    for row in rows {
        let m = &row.metrics;
        let savings_delta = m.savings_pct - baseline.savings_pct;
        out.push_str(&format!(
            "| {} | {} | {}/53 | {:.1}% | {} | {} | {:.2} | {:+.2} | {} | {} | {} | {} | {} | {:.3} | {:.3} | {:.3} | {:.3} |\n",
            row.label,
            row.provenance.as_str(),
            m.checks_passed,
            m.effectiveness_pct,
            m.tokens_in,
            m.tokens_out,
            m.savings_pct,
            savings_delta,
            m.latency_p50_ns,
            m.latency_p99_ns,
            m.instrument_cost_ns,
            m.alloc_bytes,
            m.round_trip_failures,
            m.cache_hit_ratio,
            m.factors.size,
            m.factors.uniformity,
            m.factors.savings,
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab::corpus::default_corpus;

    #[test]
    fn report_has_baseline_wired_and_all() {
        let corpus = default_corpus();
        let report = build_report(&corpus);
        assert_eq!(
            report.rows.first().map(|r| r.label.as_str()),
            Some("baseline")
        );
        assert_eq!(report.rows.last().map(|r| r.label.as_str()), Some("all"));
        // baseline + 53 wired + all = 55 rows.
        assert_eq!(report.rows.len(), 55);
    }

    #[test]
    fn report_json_is_parseable() {
        let corpus = default_corpus();
        let report = build_report(&corpus);
        let parsed: Value = serde_json::from_str(&report.json).expect("json should parse");
        assert_eq!(parsed["schema"], "nexus-format-lab/v1");
        assert!(parsed["rows"].as_array().is_some_and(|a| a.len() == 55));
    }

    #[test]
    fn report_markdown_has_table() {
        let corpus = default_corpus();
        let report = build_report(&corpus);
        assert!(report.markdown.contains("| config |"));
        assert!(report.markdown.contains("| baseline |"));
        assert!(report.markdown.contains("| all |"));
    }

    #[test]
    fn pct_delta_is_percentage() {
        assert!((pct_delta(100.0, 150.0) - 50.0).abs() < 1e-9);
        assert!((pct_delta(100.0, 50.0) + 50.0).abs() < 1e-9);
        assert_eq!(pct_delta(0.0, 10.0), 0.0);
    }
}
