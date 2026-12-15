//! Agent engine for the NEXUS-ZT gateway.
//!
//! This crate builds the v5.0 agent loop on the real Strands 0.1.0 APIs:
//!
//! - [`NexusAgent`] wraps a `strands::Agent` configured from the F1
//!   [`AgentConfig`](nexus_core::config::AgentConfig), with `max_iterations`
//!   applied as per-invocation turn limits.
//! - The three context strategies (summarize, offload, emergency-truncate) are
//!   all implemented over the real Strands context-manager types by
//!   [`context_manager_for`]; there are no `todo!()` placeholders.
//! - The [`SessionTools::check_session_status`] tool resolves credentials through
//!   the F2 [`SecretProvider`](nexus_secrets::SecretProvider) and reports only
//!   whether a session is active, never the secret itself.
//!
//! All failures are typed ([`AgentError`], [`SessionToolError`]); production
//! paths contain no `unwrap`, `expect`, `panic!`, or `unsafe`.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod acp_budget;
mod agent;
mod budget;
mod context;
mod error;
mod session_injector;
mod tools;
mod toon;

pub use acp_budget::BudgetGuardView;
pub use agent::NexusAgent;
pub use budget::{BudgetGuard, Reservation};
pub use context::context_manager_for;
pub use error::{AgentError, SessionToolError};
pub use session_injector::{
    value_depth, Injection, InjectionError, InjectionLimits, InjectionMode, SessionInjector,
};
pub use tools::{SessionTools, UserId};
pub use toon::{FormattedContext, Representation, ToonContextFormatter, ToonFormatError};
