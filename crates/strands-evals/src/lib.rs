// SPDX-License-Identifier: Apache-2.0

//! Wire-compatible Rust evaluation primitives for Strands agents.
//!
//! This crate mirrors the Strands Evals Python data model
//! (`strands_evals`) so that `experiment.json` files, cases, evaluation
//! outputs, and reports are interchangeable between the Python and Rust
//! ecosystems. It is intentionally dependency-light: it does not depend
//! on the `strands` agent runtime, only on serde / serde_json /
//! thiserror / async-trait / uuid.
//!
//! # Wire compatibility
//!
//! - `experiment.json` has exactly two top-level keys: `cases` and
//!   `evaluators`.
//! - Struct field declaration order equals the JSON key order.
//! - Serialization uses 2-space indentation, UTF-8, LF, and no trailing
//!   newline; non-finite floats are rejected.
//!
//! # Scope
//!
//! Core types, the `experiment.json` wire format, an async [`Evaluator`]
//! trait, the deterministic [`Equals`] / [`Contains`] evaluators, the
//! LLM-based judge evaluators ([`OutputEvaluator`], [`HelpfulnessEvaluator`])
//! behind the model-SDK-free [`Judge`] seam, and the [`Runner`] experiment
//! runner with bounded concurrency, error isolation, and throttling retry.
//! The CLI and the attestation layer are layered on top in later phases.

#![forbid(unsafe_code)]

pub mod case;
pub mod error;
pub mod evaluator;
pub mod evaluators;
pub mod experiment;
pub mod judge;
pub mod prompt;
pub mod report;
pub mod runner;
pub mod trace;

pub use case::{Case, EnvironmentState, Interaction};
pub use error::EvalsError;
pub use evaluator::{
    is_builtin_evaluator, Contains, Equals, EvaluationInputs, Evaluator, BUILTIN_EVALUATOR_TYPES,
};
pub use evaluators::{HelpfulnessEvaluator, HelpfulnessScore, OutputEvaluator};
pub use experiment::Experiment;
pub use judge::{parse_judge_output, Judge, DEFAULT_JUDGE_MODEL_ID};
pub use prompt::{
    compose_test_prompt, helpfulness_system_prompt, helpfulness_user_prompt,
    HELPFULNESS_V0_SYSTEM_PROMPT, JUDGE_OUTPUT_TEMPLATE,
};
pub use report::{
    all_could_not_evaluate, mean_scorable, EvaluationOutput, EvaluationReport, COULD_NOT_EVALUATE,
    NOT_APPLICABLE,
};
pub use runner::{
    is_retryable, resolve_evaluator, RetryPolicy, Runner, RunnerOptions, Task, TaskOutcome,
};
pub use trace::{
    AgentInvocationSpan, ContentType, InferenceSpan, Message, MessagePart, Role, Session, SpanInfo,
    SpanType, ToolCall, ToolConfig, ToolExecutionSpan, ToolResult, Trace,
};
