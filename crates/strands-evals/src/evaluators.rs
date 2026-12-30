// SPDX-License-Identifier: Apache-2.0

//! LLM-based judge evaluators (Strands Evals wire compatibility).
//!
//! [`OutputEvaluator`] is the rubric-driven judge (upstream
//! `output_evaluator.OutputEvaluator`); [`HelpfulnessEvaluator`] is the
//! versioned-metric example (upstream `helpfulness_evaluator.HelpfulnessEvaluator`)
//! demonstrating the categorical score-mapping + label pattern.
//!
//! Both call the crate's [`Judge`] seam instead of a concrete model SDK, so
//! this crate keeps zero strands/Bedrock dependencies.

use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{json, Map, Value};

use crate::error::EvalsError;
use crate::evaluator::{EvaluationInputs, Evaluator};
use crate::judge::{parse_judge_output, Judge};
use crate::prompt::{
    compose_test_prompt, helpfulness_system_prompt, helpfulness_user_prompt, JUDGE_OUTPUT_TEMPLATE,
};
use crate::report::EvaluationOutput;

/// Rubric-driven LLM judge: assesses the actual output against a user rubric.
///
/// Wire form (upstream `to_dict` parity — non-default public attributes only,
/// `model_id` omitted when the judge resolves the default at runtime):
///
/// ```json
/// {"evaluator_type": "OutputEvaluator", "rubric": "...", "model_id": "...", "system_prompt": "...", "include_inputs": false, "name": "..."}
/// ```
///
/// `uses_environment_state` is intentionally absent: the upstream flag only
/// matters when the case carries environment-state data, which
/// [`EvaluationInputs`] does not carry yet.
pub struct OutputEvaluator {
    rubric: String,
    system_prompt: Option<String>,
    include_inputs: bool,
    name: Option<String>,
    judge: Arc<dyn Judge>,
}

impl OutputEvaluator {
    /// Build a rubric judge around a [`Judge`] backend.
    pub fn new(rubric: impl Into<String>, judge: Arc<dyn Judge>) -> Self {
        Self {
            rubric: rubric.into(),
            system_prompt: None,
            include_inputs: true,
            name: None,
            judge,
        }
    }

    /// Override the judge system prompt (default: [`JUDGE_OUTPUT_TEMPLATE`]).
    #[must_use]
    pub fn with_system_prompt(mut self, system_prompt: impl Into<String>) -> Self {
        self.system_prompt = Some(system_prompt.into());
        self
    }

    /// Omit the case `<Input>` section from the judge prompt (default: include).
    #[must_use]
    pub fn with_include_inputs(mut self, include_inputs: bool) -> Self {
        self.include_inputs = include_inputs;
        self
    }

    /// Set the instance name (report evaluator tag; default: class name).
    #[must_use]
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
}

#[async_trait]
impl Evaluator for OutputEvaluator {
    fn evaluator_type(&self) -> &'static str {
        "OutputEvaluator"
    }

    fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    async fn evaluate(&self, inputs: EvaluationInputs<'_>) -> Result<EvaluationOutput, EvalsError> {
        let user_prompt = compose_test_prompt(&inputs, &self.rubric, self.include_inputs)?;
        let system_prompt = self
            .system_prompt
            .as_deref()
            .unwrap_or(JUDGE_OUTPUT_TEMPLATE);
        let raw = self.judge.complete(system_prompt, &user_prompt).await?;
        parse_judge_output(&raw)
    }

    fn to_wire(&self) -> Value {
        let mut map = Map::new();
        map.insert("evaluator_type".to_string(), json!("OutputEvaluator"));
        map.insert("rubric".to_string(), json!(self.rubric));
        if let Some(model_id) = self.judge.model_id() {
            map.insert("model_id".to_string(), json!(model_id));
        }
        if let Some(system_prompt) = &self.system_prompt {
            map.insert("system_prompt".to_string(), json!(system_prompt));
        }
        if !self.include_inputs {
            map.insert("include_inputs".to_string(), json!(false));
        }
        if let Some(name) = &self.name {
            map.insert("name".to_string(), json!(name));
        }
        Value::Object(map)
    }
}

/// Categorical helpfulness score, wire-compatible with the upstream
/// `HelpfulnessScore` string enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelpfulnessScore {
    NotHelpfulAtAll,
    VeryUnhelpful,
    SomewhatUnhelpful,
    NeutralMixed,
    SomewhatHelpful,
    VeryHelpful,
    AboveAndBeyond,
}

impl HelpfulnessScore {
    /// All variants in scale order (1..7).
    pub const ALL: [HelpfulnessScore; 7] = [
        HelpfulnessScore::NotHelpfulAtAll,
        HelpfulnessScore::VeryUnhelpful,
        HelpfulnessScore::SomewhatUnhelpful,
        HelpfulnessScore::NeutralMixed,
        HelpfulnessScore::SomewhatHelpful,
        HelpfulnessScore::VeryHelpful,
        HelpfulnessScore::AboveAndBeyond,
    ];

    /// The exact categorical wire string.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            HelpfulnessScore::NotHelpfulAtAll => "Not helpful at all",
            HelpfulnessScore::VeryUnhelpful => "Very unhelpful",
            HelpfulnessScore::SomewhatUnhelpful => "Somewhat unhelpful",
            HelpfulnessScore::NeutralMixed => "Neutral/Mixed",
            HelpfulnessScore::SomewhatHelpful => "Somewhat helpful",
            HelpfulnessScore::VeryHelpful => "Very helpful",
            HelpfulnessScore::AboveAndBeyond => "Above and beyond",
        }
    }

    /// The normalized score for this category (upstream `_score_mapping`).
    #[must_use]
    pub fn score(self) -> f64 {
        match self {
            HelpfulnessScore::NotHelpfulAtAll => 0.0,
            HelpfulnessScore::VeryUnhelpful => 0.167,
            HelpfulnessScore::SomewhatUnhelpful => 0.333,
            HelpfulnessScore::NeutralMixed => 0.5,
            HelpfulnessScore::SomewhatHelpful => 0.667,
            HelpfulnessScore::VeryHelpful => 0.833,
            HelpfulnessScore::AboveAndBeyond => 1.0,
        }
    }

    /// Reverse-map a categorical wire string.
    #[must_use]
    pub fn from_label(label: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|score| score.label() == label)
    }
}

/// Versioned helpfulness judge: maps a categorical rating to a normalized
/// score with a 0.5 pass threshold and the category as the row label.
///
/// Wire form mirrors the upstream versioned-metric pattern: `version` is
/// written only when it differs from the `v0` default; other keys follow the
/// same non-default-only rules as [`OutputEvaluator`].
pub struct HelpfulnessEvaluator {
    version: String,
    system_prompt: Option<String>,
    include_inputs: bool,
    name: Option<String>,
    judge: Arc<dyn Judge>,
}

impl HelpfulnessEvaluator {
    /// Build a helpfulness judge around a [`Judge`] backend (template `v0`).
    pub fn new(judge: Arc<dyn Judge>) -> Self {
        Self {
            version: "v0".to_string(),
            system_prompt: None,
            include_inputs: true,
            name: None,
            judge,
        }
    }

    /// Select the prompt template version (default: `v0`).
    #[must_use]
    pub fn with_version(mut self, version: impl Into<String>) -> Self {
        self.version = version.into();
        self
    }

    /// Override the judge system prompt (default: the version's template).
    #[must_use]
    pub fn with_system_prompt(mut self, system_prompt: impl Into<String>) -> Self {
        self.system_prompt = Some(system_prompt.into());
        self
    }

    /// Omit the case `<Input>` section from the judge prompt (default: include).
    #[must_use]
    pub fn with_include_inputs(mut self, include_inputs: bool) -> Self {
        self.include_inputs = include_inputs;
        self
    }

    /// Set the instance name (report evaluator tag; default: class name).
    #[must_use]
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
}

#[async_trait]
impl Evaluator for HelpfulnessEvaluator {
    fn evaluator_type(&self) -> &'static str {
        "HelpfulnessEvaluator"
    }

    fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    async fn evaluate(&self, inputs: EvaluationInputs<'_>) -> Result<EvaluationOutput, EvalsError> {
        let system_prompt = match &self.system_prompt {
            Some(custom) => custom.as_str(),
            None => helpfulness_system_prompt(&self.version).ok_or_else(|| {
                EvalsError::InvalidDocument(format!(
                    "unknown helpfulness template version: {}",
                    self.version
                ))
            })?,
        };
        let user_prompt = helpfulness_user_prompt(&inputs);
        let raw = self.judge.complete(system_prompt, &user_prompt).await?;
        let obj = raw.as_object().ok_or_else(|| {
            EvalsError::Serialization("judge response must be a JSON object".to_string())
        })?;
        let reasoning = obj
            .get("reasoning")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                EvalsError::Serialization("judge response missing 'reasoning'".to_string())
            })?;
        let score_label = obj.get("score").and_then(Value::as_str).ok_or_else(|| {
            EvalsError::Serialization("judge response missing 'score'".to_string())
        })?;
        let score = HelpfulnessScore::from_label(score_label).ok_or_else(|| {
            EvalsError::Serialization(format!("unknown helpfulness score label: {score_label}"))
        })?;
        let normalized = score.score();
        Ok(EvaluationOutput {
            score: normalized,
            test_pass: normalized >= 0.5,
            reason: Some(reasoning.to_string()),
            label: Some(score.label().to_string()),
            metadata: None,
        })
    }

    fn to_wire(&self) -> Value {
        let mut map = Map::new();
        map.insert("evaluator_type".to_string(), json!("HelpfulnessEvaluator"));
        if self.version != "v0" {
            map.insert("version".to_string(), json!(self.version));
        }
        if let Some(model_id) = self.judge.model_id() {
            map.insert("model_id".to_string(), json!(model_id));
        }
        if let Some(system_prompt) = &self.system_prompt {
            map.insert("system_prompt".to_string(), json!(system_prompt));
        }
        if !self.include_inputs {
            map.insert("include_inputs".to_string(), json!(false));
        }
        if let Some(name) = &self.name {
            map.insert("name".to_string(), json!(name));
        }
        Value::Object(map)
    }
}
