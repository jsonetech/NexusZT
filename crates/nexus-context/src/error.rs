//! Typed errors for the `nexus-context` crate.

/// Errors produced while preprocessing prompts and estimating token savings.
///
/// The preprocessor itself never surfaces these for a recoverable block: a JSON
/// parse failure or a TOON round-trip mismatch is handled by keeping the
/// original block. The variants here cover the genuinely exceptional paths
/// (compact-JSON serialization failure and an unavailable tokenizer backend).
#[derive(Debug, thiserror::Error)]
pub enum ContextError {
    /// Compact-JSON serialization of a value failed.
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),

    /// A real tokenizer backend could not be loaded for the requested provider.
    #[error("tokenizer unavailable for provider '{provider}': {detail}")]
    TokenizerUnavailable {
        /// Provider label that requested the tokenizer.
        provider: String,
        /// Human-readable reason the tokenizer could not be loaded.
        detail: String,
    },
}
