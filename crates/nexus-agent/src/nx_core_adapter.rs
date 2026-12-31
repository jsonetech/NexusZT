//! Adapter between nx-agent-core and the existing strands-based NexusAgent.
//!
//! This module provides the bridge for NORM-P7: migrating nexus-agent from
//! strands to nx-agent-core. Initially it re-exports nx-agent-core types and
//! provides a thin Loop wrapper; full migration of agent.rs/budget.rs/interceptor.rs
//! to nx-agent-core happens in subsequent steps.
//!
//! # Design constraints
//!
//! - `forbid(unsafe_code)` — no FFI, no unsafe blocks.
//! - Fail-closed: adapter errors surface as nx_agent_core::AgentError.

#![forbid(unsafe_code)]

use nx_agent_core::{AgentResult, Event, LlmProvider, Loop, Options, SessionId, ToolExecutor};
use std::sync::Arc;

// Re-export key nx-agent-core types for use by nexus-agent modules
pub use nx_agent_core::{AgentError as CoreAgentError, AgentResult as CoreAgentResult, SessionId as CoreSessionId};

/// Thin wrapper around nx-agent-core::Loop that can be embedded in NexusAgent.
/// Allows gradual migration: strands-based agent and nx-agent-core loop coexist.
pub struct NexusAgentCoreLoop<E: LlmProvider, T: ToolExecutor> {
    inner: Loop<E, T>,
}

impl<E: LlmProvider, T: ToolExecutor> NexusAgentCoreLoop<E, T> {
    /// Create a new [`NexusAgentCoreLoop`] wrapping an [`nx_agent_core::Loop`].
    ///
    /// The `event_sink` receives every [`Event`] produced by the loop and is
    /// owned by the caller (e.g. UI, receipts, budget accounting).
    pub fn new(
        provider: Arc<E>,
        executor: Arc<T>,
        event_sink: impl Fn(Event) + Send + Sync + 'static,
    ) -> Self {
        Self {
            inner: Loop::new(provider, executor, event_sink),
        }
    }

    /// Create or resume a session with the given [`Options`]. Idempotent:
    /// returns the existing [`SessionId`] if one already exists.
    pub fn ensure_session(&mut self, options: Options) -> SessionId {
        self.inner.ensure_session(options)
    }

    /// Advance a single turn for `session_id`. Returns the [`Event`]s
    /// produced by the loop (completion, tool calls, budget exhaustion, etc.).
    pub async fn run_once(&mut self, session_id: SessionId) -> AgentResult<Vec<Event>> {
        self.inner.run_once(session_id).await
    }
}
