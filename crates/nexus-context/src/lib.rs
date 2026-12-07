//! Structured-block prompt preprocessing for the NEXUS-ZT gateway (F11, F12).
//!
//! This crate implements the "TOON for reading, JSON for writing" policy on top
//! of the F10 round-trip guarantee:
//!
//! - [`PromptPreprocessor`] scans a user prompt, detects *embedded* structured
//!   JSON blocks (fenced ```json blocks or standalone `{`/`[` lines), and
//!   compresses **only** those blocks to TOON. Prose is preserved
//!   byte-for-byte. Every conversion is gated by a mandatory
//!   `decode(encode(v)) == v` round-trip; a block that does not survive is kept
//!   as the original JSON (silent fallback, never an error).
//! - [`ToonEncoder`] is the reusable encoder-level primitive behind that
//!   guarantee: it emits TOON only when the value round-trips exactly and
//!   otherwise falls back to compact JSON on any mismatch or error.
//! - [`TokenSavingsEstimator`] estimates token savings per provider. The default
//!   build uses a cheap char/4 heuristic; real tokenizers (tiktoken-rs for
//!   OpenAI, HuggingFace `tokenizers` for open-weight models) are opt-in behind
//!   the `tiktoken` / `tokenizers` / `full` cargo features so the default build
//!   stays light. A tokenizer that cannot be loaded degrades gracefully to a
//!   typed error or the heuristic — never a panic.
//! - [`FormatArbiter`] (F12) is a format-agnostic converter: it detects a
//!   block's format (JSON/YAML/TOON; XML/CSV typed only), parses it safely
//!   under a resource profile, estimates per-provider token savings, runs the
//!   **mandatory** round-trip, and decides — auditable, multiplicative scoring —
//!   whether to convert to TOON. On any mismatch, error, or limit violation it
//!   returns the **original bytes unchanged**. It never panics.
//!
//! All failures are typed ([`ContextError`] / [`ArbiterError`]); production
//! paths contain no `unwrap`, `expect`, `panic!`, or `unsafe`.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod agent_safe;
mod error;
mod format_arbiter;
pub mod lab;
mod prompt_preprocessor;
mod token_estimator;

pub use agent_safe::{EncodedBlock, Representation, ToonEncoder};
pub use error::ContextError;
pub use format_arbiter::{
    content_hash_bytes, exact_integer, fnv1a, index_hash, line_column, ArbiterDecision,
    ArbiterError, ArbiterErrorWithOrigin, ArbiterFactors, ArbiterOutput, AuditConfig, AuditLog,
    AuditRecord, AuditSinks, BlockId, Blocker, CacheKey, CacheMetrics, ChangeDetector, ColumnDef,
    ColumnType, Document, FlatEntry, FlatFrame, FlatValue, Format, FormatArbiter, FrameState,
    KeyError, Node, NodeHandle, NodeKind, NumberNode, RecentErrorEntry, RecentErrorsRing,
    RecoveryAction, RotatingAuditLog, RotationPolicy, Span, ToonBuilder, ToonEnvelope,
    ToonFragment, ToonLimits, TtlCache, DEFAULT_AUDIT_CAPACITY, DEFAULT_AUDIT_WINDOW,
    DEFAULT_CACHE_CAPACITY, DEFAULT_CACHE_TTL, DEFAULT_THRESHOLD,
};
pub use prompt_preprocessor::{
    scan_segments, strip_structured_fence, PreprocessedPrompt, PromptPreprocessor, Segment,
};
pub use token_estimator::{heuristic_token_count, Provider, TokenEstimate, TokenSavingsEstimator};
