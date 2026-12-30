// SPDX-License-Identifier: Apache-2.0

//! Result and report types mirroring the Strands Evals Python data
//! model (`strands_evals.types.evaluation` and
//! `strands_evals.types.evaluation_report`). Field declaration order
//! equals the JSON wire key order.

use serde::{Deserialize, Serialize};

/// Label value for a result row that had nothing to judge. Rows with
/// this label are excluded from the overall score mean but retained in
/// the per-case `scores` and `detailed_results`.
pub const NOT_APPLICABLE: &str = "not_applicable";

/// Metadata key present on a [`NOT_APPLICABLE`] row when the evaluator
/// never ran (for example the judge context window was exceeded). Such
/// rows carry `test_pass = false`.
pub const COULD_NOT_EVALUATE: &str = "could_not_evaluate";

/// Cause values recorded under the [`COULD_NOT_EVALUATE`] metadata key.
pub const CAUSE_JUDGE_CONTEXT_WINDOW_EXCEEDED: &str = "judge_context_window_exceeded";
/// Cause values recorded under the [`COULD_NOT_EVALUATE`] metadata key.
pub const CAUSE_JUDGE_CALLED_MISSING_TOOLS: &str = "judge_called_missing_tools";

/// A single evaluator's verdict for one case.
///
/// Field order matches the Python `EvaluationOutput` model: `score`,
/// `test_pass`, `reason`, `label`, `metadata`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationOutput {
    /// Numeric score (required, finite).
    pub score: f64,
    /// Whether the case passed (required).
    pub test_pass: bool,
    /// Optional human-readable reason.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Optional label (for example `correct`, `met`, or
    /// [`NOT_APPLICABLE`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Optional free-form metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Value>,
}

impl EvaluationOutput {
    /// Build a passing output.
    pub fn pass(score: f64) -> Self {
        Self {
            score,
            test_pass: true,
            reason: None,
            label: None,
            metadata: None,
        }
    }

    /// Build a failing output.
    pub fn fail(score: f64, reason: impl Into<String>) -> Self {
        Self {
            score,
            test_pass: false,
            reason: Some(reason.into()),
            label: None,
            metadata: None,
        }
    }

    /// Build a [`NOT_APPLICABLE`] output (score 0.0 by convention).
    pub fn not_applicable() -> Self {
        Self {
            score: 0.0,
            test_pass: false,
            reason: None,
            label: Some(NOT_APPLICABLE.to_string()),
            metadata: None,
        }
    }

    /// Build a [`COULD_NOT_EVALUATE`] output: a [`NOT_APPLICABLE`] row
    /// whose metadata records why the evaluator never ran.
    pub fn could_not_evaluate(cause: impl Into<String>) -> Self {
        let mut metadata = serde_json::Map::new();
        metadata.insert(
            COULD_NOT_EVALUATE.to_string(),
            serde_json::Value::String(cause.into()),
        );
        Self {
            score: 0.0,
            test_pass: false,
            reason: None,
            label: Some(NOT_APPLICABLE.to_string()),
            metadata: Some(serde_json::Value::Object(metadata)),
        }
    }

    /// Whether this row had nothing to judge.
    #[must_use]
    pub fn is_not_applicable(&self) -> bool {
        self.label.as_deref() == Some(NOT_APPLICABLE)
    }

    /// Whether this is a [`NOT_APPLICABLE`] row that also records a
    /// [`COULD_NOT_EVALUATE`] cause in its metadata.
    #[must_use]
    pub fn is_could_not_evaluate(&self) -> bool {
        self.is_not_applicable()
            && self
                .metadata
                .as_ref()
                .and_then(|m| m.get(COULD_NOT_EVALUATE))
                .is_some()
    }

    /// Whether this row counts toward the overall score mean. Rows
    /// labeled [`NOT_APPLICABLE`] are excluded.
    #[must_use]
    pub fn counts_toward_mean(&self) -> bool {
        !self.is_not_applicable()
    }
}

/// Whether every output in the batch could not be evaluated (used by
/// the reference to decide the whole experiment is unjudgable).
#[must_use]
pub fn all_could_not_evaluate(outputs: &[EvaluationOutput]) -> bool {
    !outputs.is_empty() && outputs.iter().all(EvaluationOutput::is_could_not_evaluate)
}

/// The mean score over rows that count toward it, excluding
/// [`NOT_APPLICABLE`] rows. Returns `None` when there are no scorable
/// rows.
#[must_use]
pub fn mean_scorable(outputs: &[EvaluationOutput]) -> Option<f64> {
    let scorable: Vec<f64> = outputs
        .iter()
        .filter(|o| o.counts_toward_mean())
        .map(|o| o.score)
        .collect();
    if scorable.is_empty() {
        return None;
    }
    Some(scorable.iter().sum::<f64>() / scorable.len() as f64)
}

/// The full evaluation report. Top-level key order matches the Python
/// `EvaluationReport` field definition order.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationReport {
    /// Mean score over scorable rows.
    pub overall_score: f64,
    /// One score per case row (aligned with `cases`).
    pub scores: Vec<f64>,
    /// One object per case row (the `EvaluationData` dump plus the
    /// appended `evaluator` and `evaluator_type` keys).
    pub cases: Vec<serde_json::Value>,
    /// One boolean per case row.
    pub test_passes: Vec<bool>,
    /// Optional reasons per case row.
    #[serde(default)]
    pub reasons: Vec<String>,
    /// Per-case list of evaluator outputs.
    #[serde(default)]
    pub detailed_results: Vec<Vec<EvaluationOutput>>,
    /// Optional diagnoses per case row.
    #[serde(default)]
    pub diagnoses: Vec<Option<serde_json::Value>>,
    /// Optional recommendations.
    #[serde(default)]
    pub recommendations: Vec<Option<String>>,
    /// Optional per-case summaries.
    #[serde(default)]
    pub case_summaries: Vec<Option<serde_json::Value>>,
}
