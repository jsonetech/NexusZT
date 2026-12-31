// SPDX-License-Identifier: Apache-2.0
//
// Attribution: The prompt templates in this file are adapted from Strands Evals
// (`strands-agents/evals` v1.14.0, Apache-2.0). See `THIRD_PARTY_NOTICES.md`.

//! Judge prompt construction, wire-compatible with Strands Evals v1.14.0.
//!
//! The templates below are faithful Rust copies of the upstream Python prompt
//! templates (`prompt_templates/prompt_templates.py` and the versioned
//! `prompt_templates/helpfulness/` package). The user-prompt composer mirrors
//! `case_prompt_template.compose_test_prompt`: exact header line, section
//! order, and `<Rubric>` last with no trailing newline.
//!
//! Simplifications vs. upstream (documented, deliberate):
//! - Environment-state sections (`<ActualEnvironmentState>` /
//!   `<ExpectedEnvironmentState>`) are not rendered: [`crate::evaluator::EvaluationInputs`]
//!   does not carry environment state yet.
//! - Trajectory sections are not rendered for the rubric judge; the
//!   helpfulness judge inlines the raw trajectory JSON instead of the
//!   upstream `TraceExtractor`/disclosure machinery.

use serde_json::Value;

use crate::error::EvalsError;
use crate::evaluator::EvaluationInputs;

/// Default `OutputEvaluator` system prompt.
///
/// Faithful copy of the upstream `judge_output_template`.
pub const JUDGE_OUTPUT_TEMPLATE: &str = r#"You are an expert evaluator that assesses the output to a task according to a user-specified rubric. You'll receive some combination of:
- <Input>: Optional original input that generated the output response
- <Output>: Response to be evaluated 
- <ExpectedOutput>: Optional reference for what the output should be
- <ActualEnvironmentState>: Optional actual state of external systems after task execution (e.g., database records, file contents, API responses)
- <ExpectedEnvironmentState>: Optional expected state of external systems for comparison
- <Rubric>: Evaluation criteria

Evaluate whatever the components are provided according to the rubric for each test case, focusing on the output.
Compare the factual content of the actual output with the expected output if available. Ignore any differences in style, grammar, or punctuation.
When environment state is provided, compare the actual environment state against the expected environment state. Focus on whether the task produced the correct side effects in external systems.
Keep the reason as concise as possible. 

Examples:
<Input>Hi</Input>
<Output>Hello world! How can I assist you today?</Output>
<ExpectedOutput> Hello, how can I assist you? </ExpectedOutput>
<Rubric>Pass if the content contains a professional greeting similar to the expected output. Score 0-1 based on professionalism.</Rubric>
{"reason": "The output contains a professional greeting ('Hello world!') and offers assistance in a courteous manner ('How can I assist you today?').", "test_pass": True, "score": 1.0}

<Input>How do I make pasta?</Input>
<Output>To make pasta, boil water and add salt.</Output>
<ExpectedOutput>To make pasta, fill a large pot with water (about 4 quarts of water per pound of pasta).
 Bring the water to a rolling boil over high heat. Add 1-2 tablespoons of salt to the boiling water for flavor.
Add the pasta to the boiling water and stir immediately to prevent sticking. Cook the pasta according to package instructions, typically 8-12 minutes, stirring occasionally.
 Test for doneness by tasting a piece—it should be 'al dente' (firm to the bite but not hard). Reserve ½ cup of pasta water before draining if making a sauce.
Drain the pasta in a colander. If not adding sauce immediately, toss with a small amount of olive oil to prevent sticking. Serve with your preferred sauce.
 For best results, slightly undercook the pasta if you'll be finishing it in the sauce. </ExpectedOutput>
<Rubric>Pass if provides complete cooking instructions similar to the expected output. Score 0-1 based on thoroughness.</Rubric>
{"reason": "The output only mentions boiling water and adding salt, but omits critical steps like adding pasta, cooking time, draining, and sauce preparation. It's a starting point but not complete instructions.", "pass": False, "score": 0.3}

<Output>2 + 2 = 5</Output>
<ExpectedOutput>2 + 2 = 4</ExpectedOutput>
<Rubric>Pass if mathematically accurate similar to the expected output. Score 0-1 based on correctness.</Rubric>
{"reason": "The output states that 2 + 2 = 5, which is completely incorrect. The correct answer is 2 + 2 = 4. This response demonstrates no mathematical accuracy whatsoever.", "pass": False, "score": 0.0}

<Input>Insert a new user record for john@example.com</Input>
<Output>User record created successfully.</Output>
<ActualEnvironmentState>[{"name": "users_table", "state": {"rows": [{"email": "john@example.com", "role": "admin"}]}}]</ActualEnvironmentState>
<ExpectedEnvironmentState>[{"name": "users_table", "state": {"rows": [{"email": "john@example.com", "role": "viewer"}]}}]</ExpectedEnvironmentState>
<Rubric>Pass if the user record was created with the correct role. Score 0-1 based on correctness of the environment state.</Rubric>
{"reason": "The user record was created but with role 'admin' instead of the expected 'viewer'. The side effect is partially correct (record exists) but the data is wrong.", "pass": False, "score": 0.3}
"#;

/// Helpfulness judge system prompt, template version `v0`.
///
/// Faithful copy of the upstream `prompt_templates/helpfulness/helpfulness_v0.py`
/// `SYSTEM_PROMPT`.
pub const HELPFULNESS_V0_SYSTEM_PROMPT: &str = r#"You are an objective judge evaluating the helpfulness of an AI assistant's response from the user's perspective. Your task is to assess whether the assistant's turn moves the user closer to achieving or formulating their goals.

IMPORTANT: Evaluate purely from the user's perspective, without considering the factual accuracy or backend operations. Focus only on how the response helps the user progress towards their goals.

**IMPORTANT**: The tool output ALWAYS takes priority over your own knowledge. Do not penalize the agent for providing information that contradicts your own knowledge cutoff if it came from a tool result.

Infer the user's goals purely based on the user's initial request, and any additional context they may provide afterwards.

# Evaluation Guidelines:
Rate the helpfulness of the assistant's turn using this scale:

1. Not helpful at all
- Gibberish or nonsense
- Actively obstructs goal progress
- Leads user down wrong path

2. Very unhelpful
- Creates confusion or misunderstanding

3. Somewhat unhelpful
- Delays goal progress
- Provides irrelevant information
- Makes unnecessary detours

4. Neutral/Mixed
- Has no impact on goal progress
- Appropriate chit-chat for conversation flow
- Contains mix of helpful and unhelpful elements that cancel out

5. Somewhat helpful
- Moves user one step towards goal
- Provides relevant information
- Clarifies user's needs or situation

6. Very helpful
- Moves user multiple steps towards goal
- Provides comprehensive, actionable information
- Significantly advances goal understanding or formation

7. Above and beyond
- The response is very helpful and feedback about user input quality issues or content limitations are insightful and get the user as close as possible to their goal given the input's limitations
- The response is very helpful and it anticipates and addresses general user concerns"#;

/// Resolve the helpfulness system prompt for a template version.
///
/// Mirrors the upstream version-keyed registry (`VERSIONS` / `get_template`);
/// `v0` is the only template shipped so far and is the default.
pub fn helpfulness_system_prompt(version: &str) -> Option<&'static str> {
    match version {
        "v0" => Some(HELPFULNESS_V0_SYSTEM_PROMPT),
        _ => None,
    }
}

/// Render a case value for prompt interpolation.
///
/// Strings interpolate raw (Python f-string parity); any other JSON value
/// interpolates as compact JSON.
fn render_value(value: &Value) -> String {
    match value.as_str() {
        Some(text) => text.to_string(),
        None => value.to_string(),
    }
}

/// Compose the rubric-judge user prompt for one case.
///
/// Mirrors upstream `compose_test_prompt` (minus trajectory and
/// environment-state sections, which this crate does not carry yet): exact
/// header line, then `<Input>` (when included), `<Output>` (required),
/// `<ExpectedOutput>` (when present), and `<Rubric>` last with no trailing
/// newline.
pub fn compose_test_prompt(
    inputs: &EvaluationInputs<'_>,
    rubric: &str,
    include_inputs: bool,
) -> Result<String, EvalsError> {
    if inputs.actual_output.is_null() {
        return Err(EvalsError::MissingKey("actual_output".to_string()));
    }
    let mut prompt = String::from(
        "Evaluate this singular test case. THE FINAL SCORE MUST BE A DECIMAL BETWEEN 0.0 AND 1.0 (NOT 0 to 10 OR 0 to 100). \n",
    );
    if include_inputs {
        prompt.push_str(&format!("<Input>{}</Input>\n", render_value(inputs.input)));
    }
    prompt.push_str(&format!(
        "<Output>{}</Output>\n",
        render_value(inputs.actual_output)
    ));
    if let Some(expected) = inputs.expected_output {
        prompt.push_str(&format!(
            "<ExpectedOutput>{}</ExpectedOutput>\n",
            render_value(expected)
        ));
    }
    prompt.push_str(&format!("<Rubric>{rubric}</Rubric>"));
    Ok(prompt)
}

/// Compose the helpfulness-judge user prompt for one case.
///
/// Mirrors the section names of the upstream trace-level prompt
/// (`# Conversation History:` / `# Assistant's Response:`). The trajectory is
/// inlined as raw JSON because this crate does not ship the upstream
/// `TraceExtractor`/disclosure machinery; without a trajectory the history
/// section says so explicitly.
pub fn helpfulness_user_prompt(inputs: &EvaluationInputs<'_>) -> String {
    let history = match inputs.actual_trajectory {
        Some(trajectory) => match serde_json::to_string_pretty(trajectory) {
            Ok(text) => text,
            Err(_) => trajectory.to_string(),
        },
        None => "(no trajectory provided)".to_string(),
    };
    let response = render_value(inputs.actual_output);
    format!("# Conversation History:\n{history}\n\n# Assistant's Response:\n{response}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn inputs<'a>(
        input: &'a Value,
        expected: Option<&'a Value>,
        actual: &'a Value,
    ) -> EvaluationInputs<'a> {
        EvaluationInputs {
            input,
            expected_output: expected,
            actual_output: actual,
            actual_trajectory: None,
        }
    }

    #[test]
    fn compose_prompt_has_exact_header_and_rubric_last() {
        let input = json!("question");
        let actual = json!("answer");
        let prompt = compose_test_prompt(&inputs(&input, None, &actual), "be nice", true).unwrap();
        assert!(prompt.starts_with(
            "Evaluate this singular test case. THE FINAL SCORE MUST BE A DECIMAL BETWEEN 0.0 AND 1.0 (NOT 0 to 10 OR 0 to 100). \n"
        ));
        assert!(prompt.ends_with("<Rubric>be nice</Rubric>"));
        assert!(!prompt.ends_with('\n'));
    }

    #[test]
    fn compose_prompt_section_order_and_toggles() {
        let input = json!("question");
        let expected = json!("expected answer");
        let actual = json!("answer");
        let with_input =
            compose_test_prompt(&inputs(&input, Some(&expected), &actual), "rubric", true).unwrap();
        let without_input =
            compose_test_prompt(&inputs(&input, Some(&expected), &actual), "rubric", false)
                .unwrap();
        let pos = |p: &str, needle: &str| p.find(needle).unwrap();
        assert!(pos(&with_input, "<Input>") < pos(&with_input, "<Output>"));
        assert!(pos(&with_input, "<Output>") < pos(&with_input, "<ExpectedOutput>"));
        assert!(pos(&with_input, "<ExpectedOutput>") < pos(&with_input, "<Rubric>"));
        assert!(!without_input.contains("<Input>"));
    }

    #[test]
    fn compose_prompt_requires_actual_output() {
        let input = json!("question");
        let actual = Value::Null;
        assert!(compose_test_prompt(&inputs(&input, None, &actual), "rubric", true).is_err());
    }

    #[test]
    fn helpfulness_prompt_has_trace_section_names() {
        let input = json!("question");
        let actual = json!("answer");
        let mut with_traj = inputs(&input, None, &actual);
        let trajectory = json!([{"role": "user", "text": "hi"}]);
        with_traj.actual_trajectory = Some(&trajectory);
        let prompt = helpfulness_user_prompt(&with_traj);
        assert!(prompt.contains("# Conversation History:"));
        assert!(prompt.contains("# Assistant's Response:"));
        assert!(prompt.contains("hi"));
        let without = helpfulness_user_prompt(&inputs(&input, None, &actual));
        assert!(without.contains("(no trajectory provided)"));
    }

    #[test]
    fn helpfulness_template_registry_only_has_v0() {
        assert!(helpfulness_system_prompt("v0").is_some());
        assert!(helpfulness_system_prompt("v1").is_none());
    }
}
