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
        // `case_sensitive` is written only when non-default (false).
        if !self.case_sensitive {
            map.insert("case_sensitive".to_string(), json!(false));
        }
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
        let needle = &self.value;
        let contains = match (inputs.actual_output, needle) {
            (Value::String(actual), Value::String(needle)) => {
                if self.case_sensitive {
                    actual.contains(needle.as_str())
                } else {
                    actual.to_lowercase().contains(&needle.to_lowercase())
                }
            }
            (Value::Array(items), _) => items.iter().any(|item| item == needle),
            (actual, _) => actual == needle,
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
