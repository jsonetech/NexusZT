// SPDX-License-Identifier: Apache-2.0

//! The `Evaluator` trait and the deterministic built-in evaluators,
//! mirroring the Strands Evals Python surface
//! (`strands_evals.evaluators`). The trait is this crate's own async
//! abstraction; the wire registry names match the Python
//! `_builtin_evaluator_types()` registry so `experiment.json` files are
//! interchangeable.

use async_trait::async_trait;
use serde_json::{json, Value};

use crate::error::EvalsError;
use crate::report::EvaluationOutput;

/// The built-in evaluator wire names, matching the Python
/// `_builtin_evaluator_types()` registry (`evaluator_type` serialized
/// name == Python class `__name__`). Judge-based evaluators are listed
/// for wire compatibility; this skeleton implements the deterministic
/// ones below.
pub const BUILTIN_EVALUATOR_TYPES: &[&str] = &[
    "Evaluator",
    "OutputEvaluator",
    "TrajectoryEvaluator",
    "InteractionsEvaluator",
    "CoherenceEvaluator",
    "ConcisenessEvaluator",
    "ContextUtilizationEvaluator",
    "CorrectnessEvaluator",
    "FaithfulnessEvaluator",
    "GoalSuccessRateEvaluator",
    "HarmfulnessEvaluator",
    "HelpfulnessEvaluator",
    "InstructionFollowingEvaluator",
    "RefusalEvaluator",
    "ResponseRelevanceEvaluator",
    "SkillInstructionFollowingEvaluator",
    "SkillSelectionAccuracyEvaluator",
    "StereotypingEvaluator",
    "ToolParameterAccuracyEvaluator",
    "ToolSelectionAccuracyEvaluator",
    "MultimodalCorrectnessEvaluator",
    "MultimodalFaithfulnessEvaluator",
    "MultimodalInstructionFollowingEvaluator",
    "MultimodalOutputEvaluator",
    "MultimodalOverallQualityEvaluator",
    "Equals",
    "Contains",
    "StartsWith",
    "StateEquals",
    "StructuredOutputSimilarity",
    "ToolCalled",
    "SkillInvoked",
    "TypedRubricEvaluator",
    "Cascade",
];

/// Whether a wire name is a known built-in evaluator type.
#[must_use]
pub fn is_builtin_evaluator(evaluator_type: &str) -> bool {
    BUILTIN_EVALUATOR_TYPES.contains(&evaluator_type)
}

/// The inputs an evaluator judges for a single case.
#[derive(Debug, Clone)]
pub struct EvaluationInputs<'a> {
    /// The case input.
    pub input: &'a Value,
    /// The expected output, if any.
    pub expected_output: Option<&'a Value>,
    /// The agent's actual output.
    pub actual_output: &'a Value,
    /// The actual trajectory (tool names or a session object), if any.
    pub actual_trajectory: Option<&'a Value>,
}

/// An async evaluator that scores one case.
///
/// Implementations must be `Send + Sync` so the experiment runner can
/// evaluate cases with bounded concurrency. The runner is responsible
/// for error isolation: an evaluator that returns `Err` is recorded as
/// a failing row (`{ test_pass: false, score: 0, reason }`) rather than
/// aborting the run.
#[async_trait]
pub trait Evaluator: Send + Sync {
    /// The wire registry name (for example `"Equals"`).
    fn evaluator_type(&self) -> &'static str;

    /// Score one case.
    ///
    /// # Errors
    ///
    /// Returns [`EvalsError`] when evaluation cannot complete. The
    /// experiment runner converts this into a failing row.
    async fn evaluate(&self, inputs: EvaluationInputs<'_>) -> Result<EvaluationOutput, EvalsError>;

    /// The instance-level name used as the evaluator tag in report rows
    /// (Python `get_name()` parity). `None` means the evaluator type
    /// name is used as the tag.
    fn name(&self) -> Option<&str> {
        None
    }

    /// Serialize this evaluator's non-default constructor kwargs into
    /// the flat wire form `{ "evaluator_type": ..., ...kwargs }`.
    fn to_wire(&self) -> Value {
        json!({ "evaluator_type": self.evaluator_type() })
    }
}

/// The `Equals` evaluator: passes when the actual output equals the
/// expected value. Wire kwargs: `value` (required), `case_sensitive`
/// (default `true`).
#[derive(Debug, Clone)]
pub struct Equals {
    /// The expected value.
    pub value: Value,
    /// Whether comparison is case-sensitive (default `true`).
    pub case_sensitive: bool,
}

impl Equals {
    /// Build an `Equals` evaluator.
    pub fn new(value: impl Into<Value>, case_sensitive: bool) -> Self {
        Self {
            value: value.into(),
            case_sensitive,
        }
    }
}

#[async_trait]
impl Evaluator for Equals {
    fn evaluator_type(&self) -> &'static str {
        "Equals"
    }

    async fn evaluate(&self, inputs: EvaluationInputs<'_>) -> Result<EvaluationOutput, EvalsError> {
        let equal = if self.case_sensitive {
            inputs.actual_output == &self.value
        } else {
            normalize_case(inputs.actual_output) == normalize_case(&self.value)
        };
        Ok(if equal {
            EvaluationOutput::pass(1.0)
        } else {
            EvaluationOutput::fail(0.0, "actual output does not equal expected value")
        })
    }

    fn to_wire(&self) -> Value {
        let mut map = serde_json::Map::new();
        map.insert("evaluator_type".to_string(), json!("Equals"));
        map.insert("value".to_string(), self.value.clone());
        // Upstream Strands Evals 1.14.0 `Equals` does not accept `case_sensitive`;
        // emitting it causes Python load() to raise TypeError (defect C2).
        Value::Object(map)
    }
}

/// The `Contains` evaluator: passes when the actual output contains the
/// expected value. Wire kwargs: `value` (required), `case_sensitive`
/// (default `true`).
#[derive(Debug, Clone)]
pub struct Contains {
    /// The value that must be contained.
    pub value: Value,
    /// Whether the search is case-sensitive (default `true`).
    pub case_sensitive: bool,
}

impl Contains {
    /// Build a `Contains` evaluator.
    pub fn new(value: impl Into<Value>, case_sensitive: bool) -> Self {
        Self {
            value: value.into(),
            case_sensitive,
        }
    }
}

#[async_trait]
impl Evaluator for Contains {
    fn evaluator_type(&self) -> &'static str {
        "Contains"
    }

    async fn evaluate(&self, inputs: EvaluationInputs<'_>) -> Result<EvaluationOutput, EvalsError> {
        let needle_owned = match &self.value {
            Value::String(s) => s.clone(),
            other => match py_str(other) {
                Some(s) => s,
                None => {
                    return Ok(EvaluationOutput::could_not_evaluate(
                        "unsupported_value_type",
                    ))
                }
            },
        };
        let haystack = match py_str(inputs.actual_output) {
            Some(s) => s,
            None => {
                return Ok(EvaluationOutput::could_not_evaluate(
                    "unsupported_actual_output_type",
                ))
            }
        };
        let contains = if self.case_sensitive {
            haystack.contains(needle_owned.as_str())
        } else {
            haystack
                .to_lowercase()
                .contains(&needle_owned.to_lowercase())
        };
        Ok(if contains {
            EvaluationOutput::pass(1.0)
        } else {
            EvaluationOutput::fail(0.0, "actual output does not contain expected value")
        })
    }

    fn to_wire(&self) -> Value {
        let mut map = serde_json::Map::new();
        map.insert("evaluator_type".to_string(), json!("Contains"));
        map.insert("value".to_string(), self.value.clone());
        // `case_sensitive` defaults to true; write only when false.
        if !self.case_sensitive {
            map.insert("case_sensitive".to_string(), json!(false));
        }
        Value::Object(map)
    }
}

/// Lowercase a value's string representations for case-insensitive
/// comparison. Non-string values are returned unchanged.
fn normalize_case(value: &Value) -> Value {
    match value {
        Value::String(s) => Value::String(s.to_lowercase()),
        other => other.clone(),
    }
}

/// Format a JSON value matching Python's `str(value)` for `Contains` parity (C3).
/// Returns `None` for floats or unsupported values so callers emit `could_not_evaluate`.
fn py_str(value: &Value) -> Option<String> {
    match value {
        Value::String(s) => Some(s.clone()),
        Value::Null => Some("None".to_string()),
        Value::Bool(true) => Some("True".to_string()),
        Value::Bool(false) => Some("False".to_string()),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Some(i.to_string())
            } else {
                // Floats are rejected for cross-language determinism.
                n.as_u64().map(|u| u.to_string())
            }
        }
        Value::Array(items) => {
            let mut parts = Vec::with_capacity(items.len());
            for item in items {
                parts.push(py_repr(item)?);
            }
            Some(format!("[{}]", parts.join(", ")))
        }
        Value::Object(map) => {
            let mut parts = Vec::with_capacity(map.len());
            for (k, v) in map {
                parts.push(format!("{}: {}", py_repr_str(k), py_repr(v)?));
            }
            Some(format!("{{{}}}", parts.join(", ")))
        }
    }
}

fn py_repr(value: &Value) -> Option<String> {
    match value {
        Value::String(s) => Some(py_repr_str(s)),
        other => py_str(other),
    }
}

fn py_repr_str(s: &str) -> String {
    let quote = if s.contains('\'') && !s.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::with_capacity(s.len() + 2);
    out.push(quote);
    for ch in s.chars() {
        if ch == '\\' {
            out.push_str("\\\\");
        } else if ch == quote {
            out.push('\\');
            out.push(quote);
        } else if ch == '\n' {
            out.push_str("\\n");
        } else if ch == '\r' {
            out.push_str("\\r");
        } else if ch == '\t' {
            out.push_str("\\t");
        } else {
            out.push(ch);
        }
    }
    out.push(quote);
    out
}
