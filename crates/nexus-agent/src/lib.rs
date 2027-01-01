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
//! - Fase 4 wires the Tool Interceptor into the session loop:
//!   [`NexusAgent::new_with_interceptor`] intercepts every tool call before
//!   execution, seals a receipt for the attempt through the
//!   [`ToolInterceptorPort`], and blocks high-risk calls on the
//!   [`OversightGatePort`] until a human approves (Art. 14). [`SelfAuditor`]
//!   lets the agent verify its own sealed receipts offline through
//!   `nexus-verify`.
//!
//! All failures are typed ([`AgentError`], [`SessionToolError`],
//! [`InterceptorError`]); production paths contain no `unwrap`, `expect`,
//! `panic!`, or `unsafe`.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod acp_budget;
mod agent;
mod budget;
mod context;
mod error;
mod interceptor;
mod noa_adapter;
mod receipts;
mod self_audit;
mod session_injector;
mod tools;
mod toon;
mod nx_core_adapter;

pub use acp_budget::BudgetGuardView;
pub use agent::{AgentPorts, NexusAgent};
pub use budget::{BudgetGuard, Reservation};
pub use context::context_manager_for;
pub use error::{AgentError, SessionToolError};
pub use interceptor::{
    resolve_decision, AgentRiskTier, AgentToolCall, InterceptDecision, InterceptorError,
    OversightGatePort, OversightOutcome, ReceiptArchivePort, ToolCallAction, ToolInterceptorPort,
    ToolRiskClassifier,
};
pub use receipts::{
    build_agent_receipt_payload, intent_hash, AgentReceiptOutcome, AgentToolReceipt, INTENT_DOMAIN,
};
pub use self_audit::{
    audit_envelopes, audit_inclusion_proof, CheckpointAudit, SelfAuditFailureItem, SelfAuditReport,
    SelfAuditor,
};
pub use session_injector::{
    value_depth, Injection, InjectionError, InjectionLimits, InjectionMode, SessionInjector,
};
pub use tools::{SessionTools, UserId};
pub use toon::{FormattedContext, Representation, ToonContextFormatter, ToonFormatError};
pub use nx_core_adapter::{CoreAgentError, CoreAgentResult, CoreSessionId, NexusAgentCoreLoop};
pub use noa_adapter::{
    compact_tool_output, BlockKind as NoaBlockKind, ContextBlock as NoaContextBlock,
    NoaError, RecoveryReport as NoaRecoveryReport, Tier as NoaTier,
};
