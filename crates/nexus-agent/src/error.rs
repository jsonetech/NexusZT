//! Typed error surface for the agent engine.
//!
//! Every failure mode is reported as a typed value; no production path unwraps,
//! expects, panics, or uses `unsafe`. Both error types implement
//! `std::error::Error` (via `thiserror`), so they convert into
//! `strands::ToolError` with `?` inside a tool body.

/// Errors produced while building or running the NEXUS-ZT agent.
#[derive(Debug, thiserror::Error)]
pub enum AgentError {
    /// The underlying Strands agent, context manager, or context strategy failed.
    ///
    /// Strands reports every build-time and run-time failure through its own
    /// [`strands::Error`]; it is wrapped here so callers depend on a single,
    /// stable error type from this crate.
    #[error("strands error: {0}")]
    Strands(#[from] strands::Error),

    /// Per-user token budget was exceeded.
    #[error("token budget exceeded: max {max}, requested {requested}")]
    BudgetExceeded {
        /// Configured maximum tokens for the user.
        max: u64,
        /// Cumulative tokens requested.
        requested: u64,
        /// Seconds until the user's allowance resets, when waiting would help;
        /// `None` when the budget never resets or the request alone is larger
        /// than the whole allowance.
        retry_after_secs: Option<u64>,
    },

    /// All users together reached the token ceiling of the `[budget]` section.
    ///
    /// Unlike [`BudgetExceeded`](Self::BudgetExceeded) it carries no token
    /// counts: they would tell every caller how much all the others have used.
    #[error("the token budget for all users is used up")]
    TotalBudgetExceeded {
        /// Seconds until the ceiling's window ends, when waiting would help;
        /// `None` when the ceiling never resets or the request alone is larger
        /// than the whole ceiling.
        retry_after_secs: Option<u64>,
    },

    /// An agent receipt payload could not be built (serialization or
    /// zero-float canonicalization failed). Fails closed: the tool call is
    /// not executed without its sealed receipt.
    #[error("agent receipt: {0}")]
    Receipt(String),
}

/// Errors produced by the session-inspection tool.
#[derive(Debug, thiserror::Error)]
pub enum SessionToolError {
    /// No [`UserId`](crate::UserId) was present in the invocation state.
    ///
    /// The user id is supplied by the caller through the invocation state and
    /// never read from the model prompt, so a missing value is a caller bug
    /// surfaced as a typed error rather than a default.
    #[error("missing user id in invocation state")]
    MissingUserId,

    /// A credential could not be resolved through the secret broker.
    ///
    /// When no broker is reachable the underlying
    /// [`SecretsError`](nexus_secrets::SecretsError) is propagated unchanged
    /// (for example `UnsupportedPlatform` on Windows or `SocketNotFound` when
    /// no local broker is running); the secret is never exposed to the model.
    #[error("secret resolution failed: {0}")]
    Secrets(#[from] nexus_secrets::SecretsError),
}
