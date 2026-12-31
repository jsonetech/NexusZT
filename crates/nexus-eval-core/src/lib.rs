// SPDX-License-Identifier: Apache-2.0
//! Pure domain contracts, Merkle digests, statistics, and acceptance gates for
//! NexusZT Eval (`WP2.1` + `WP2.2`).
//!
//! No I/O, no network, no LLM dependencies, and `#![forbid(unsafe_code)]`.

#![forbid(unsafe_code)]

pub mod digest;
pub mod gates;
pub mod payloads;
pub mod stats;

use thiserror::Error;

/// Errors returned by `nexus-eval-core`.
#[derive(Debug, Error)]
pub enum EvalCoreError {
    /// A task file path violated canonical safety rules.
    #[error("invalid task path `{path}`: {reason}")]
    InvalidPath { path: String, reason: String },

    /// A digest string was not 64 lowercase hex characters.
    #[error("invalid sha256 hex digest: {0}")]
    InvalidDigest(String),

    /// Canonical strict serialization failed (e.g., float or non-canonical value).
    #[error("canonical serialization failed: {0}")]
    Canonical(String),

    /// JSON serialization or deserialization failed.
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),

    /// Invalid input parameter for statistics or gate evaluation.
    #[error("invalid input: {0}")]
    InvalidInput(String),
}
