// SPDX-License-Identifier: Apache-2.0

//! Error types for the `strands-evals` crate.

use thiserror::Error;

/// Errors produced while parsing, validating, or serializing the
/// wire-compatible evaluation formats.
#[derive(Debug, Error)]
pub enum EvalsError {
    /// The JSON document could not be parsed, or did not match the
    /// expected wire shape.
    #[error("invalid evaluation document: {0}")]
    InvalidDocument(String),

    /// A numeric value that is not finite (NaN or infinity) was found
    /// where the wire format requires a finite JSON number. The Python
    /// reference rejects these with `allow_nan=False`.
    #[error("non-finite numeric value is not allowed: {0}")]
    NonFiniteNumber(String),

    /// An `evaluator_type` name was not found in the built-in registry.
    #[error("unknown evaluator type: {0}")]
    UnknownEvaluatorType(String),

    /// A required top-level key was missing from an experiment document.
    #[error("missing required key: {0}")]
    MissingKey(String),

    /// Serialization failed for a reason other than non-finite numbers.
    #[error("serialization failed: {0}")]
    Serialization(String),

    /// JSON (de)serialization failed.
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),

    /// The model provider throttled the judge or task request. The runner
    /// retries throttling errors with exponential backoff (see `RetryPolicy`).
    #[error("throttling error: {0}")]
    Throttling(String),
}
