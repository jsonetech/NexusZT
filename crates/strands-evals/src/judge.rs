// SPDX-License-Identifier: Apache-2.0

//! The judge seam: the port LLM-based evaluators call instead of a concrete
//! model SDK.
//!
//! The upstream Python evaluators build a `strands.Agent` around a Bedrock
//! model and ask it for a structured [`crate::report::EvaluationOutput`]. This
//! crate keeps zero model-SDK dependencies, so the same call is expressed as
//! the [`Judge`] trait: downstream crates (for example the NexusZT strands
//! adapter) implement it with a real model, and tests implement it with a mock.

use async_trait::async_trait;
use serde_json::Value;

use crate::error::EvalsError;
use crate::report::EvaluationOutput;

/// Wire-compatible default judge model id.
///
/// Mirrors the upstream `DEFAULT_BEDROCK_MODEL_ID` constant. A judge whose
/// [`Judge::model_id`] returns `None` is serialized without a `model_id` key,
/// which means "resolve the default at runtime" (upstream `to_dict` parity).
pub const DEFAULT_JUDGE_MODEL_ID: &str = "global.anthropic.claude-sonnet-4-6";

/// An LLM judge backend that structured evaluators can call.
///
/// Implementations own the transport (Bedrock, strands, HTTP, a test double)
/// and are responsible for returning the structured JSON response the
/// evaluator parses. Returning [`Err`] models a transport or schema failure;
/// the experiment runner maps that to a failing evaluation row rather than
/// aborting the whole experiment.
#[async_trait]
pub trait Judge: Send + Sync {
    /// Wire-facing model identifier (`model_id` in the serialized evaluator).
    ///
    /// `None` means the runtime resolves the default judge model, so the key
    /// is omitted from [`crate::evaluator::Evaluator::to_wire`] output.
    fn model_id(&self) -> Option<&str> {
        None
    }

    /// Send one judge request and return the structured JSON response.
    async fn complete(&self, system_prompt: &str, user_prompt: &str) -> Result<Value, EvalsError>;
}

/// Parse a judge structured-output JSON object into an [`EvaluationOutput`].
///
/// Lenient about the verdict key on purpose: the upstream prompt templates
/// inconsistently show `test_pass` and `pass` in their worked examples, so
/// `test_pass` wins and `pass` is the fallback. `score` is required and must
/// be finite; `reason` is optional.
pub fn parse_judge_output(value: &Value) -> Result<EvaluationOutput, EvalsError> {
    let obj = value.as_object().ok_or_else(|| {
        EvalsError::Serialization("judge response must be a JSON object".to_string())
    })?;
    let score = obj.get("score").and_then(Value::as_f64).ok_or_else(|| {
        EvalsError::Serialization("judge response missing numeric 'score'".to_string())
    })?;
    if !score.is_finite() {
        return Err(EvalsError::NonFiniteNumber(
            "judge response score".to_string(),
        ));
    }
    let test_pass = obj
        .get("test_pass")
        .or_else(|| obj.get("pass"))
        .and_then(Value::as_bool)
        .ok_or_else(|| {
            EvalsError::Serialization(
                "judge response missing boolean 'test_pass' (or 'pass')".to_string(),
            )
        })?;
    let reason = obj
        .get("reason")
        .and_then(Value::as_str)
        .map(str::to_string);
    Ok(EvaluationOutput {
        score,
        test_pass,
        reason,
        label: None,
        metadata: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parse_judge_output_accepts_test_pass_key() {
        let out = parse_judge_output(&json!({"reason": "good", "test_pass": true, "score": 1.0}))
            .unwrap();
        assert_eq!(out.score, 1.0);
        assert!(out.test_pass);
        assert_eq!(out.reason.as_deref(), Some("good"));
        assert!(out.label.is_none());
        assert!(out.metadata.is_none());
    }

    #[test]
    fn parse_judge_output_falls_back_to_pass_key() {
        let out =
            parse_judge_output(&json!({"reason": "bad", "pass": false, "score": 0.0})).unwrap();
        assert_eq!(out.score, 0.0);
        assert!(!out.test_pass);
    }

    #[test]
    fn parse_judge_output_rejects_non_object() {
        assert!(parse_judge_output(&json!("text")).is_err());
        assert!(parse_judge_output(&json!([])).is_err());
    }

    #[test]
    fn parse_judge_output_requires_score_and_verdict() {
        assert!(parse_judge_output(&json!({"reason": "x", "test_pass": true})).is_err());
        assert!(parse_judge_output(&json!({"score": 0.5})).is_err());
    }

    #[test]
    fn parse_judge_output_reason_is_optional() {
        let out = parse_judge_output(&json!({"test_pass": true, "score": 0.5})).unwrap();
        assert!(out.reason.is_none());
    }
}
