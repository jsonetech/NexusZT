//! The NEXUS-ZT agent loop built on the real Strands 0.1.0 APIs.
//!
//! [`NexusAgent`] wraps a `strands::Agent` configured with the F1 [`AgentConfig`]
//! (`max_iterations` and the context strategy), the session-inspection tool, and
//! observability hooks. `max_iterations` is applied per invocation as
//! [`InvokeLimits::turns`], the real Strands mechanism that bounds the loop; the
//! roadmap's `AgentBuilder::max_iterations(..)` does not exist in the preview
//! crate and is not used.
//!
//! # Tool Interceptor (Fase 4, F4-6)
//!
//! [`NexusAgent::new_with_interceptor`] additionally registers an async
//! `BeforeToolCall` hook: every tool call is intercepted **before** execution,
//! classified, and sent to the [`ToolInterceptorPort`] (the gateway adapts the
//! tenant policy engine and the Evidence Plane seal path to it). A sealed
//! receipt is produced for the attempt before the call runs; blocked calls are
//! cancelled, and calls pending human oversight wait on the
//! [`OversightGatePort`] — no oversight gate means the call is cancelled
//! (fail closed). Only an authorized (or human-approved) call executes.

use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use tokio::sync::Mutex as AsyncMutex;

use nexus_core::config::AgentConfig;
use nexus_secrets::SecretProvider;
use strands::hooks::{AfterToolCallEvent, BeforeModelCallEvent, BeforeToolCallEvent};
use strands::{Agent, InvocationState, InvokeLimits, InvokeOptions, ModelSource};

use crate::context::context_manager_for;
use crate::error::AgentError;
use crate::interceptor::{
    resolve_decision, AgentRiskTier, AgentToolCall, InterceptDecision, OversightGatePort,
    ToolInterceptorPort, ToolRiskClassifier,
};
use crate::receipts::intent_hash;
use crate::tools::{SessionTools, UserId};

/// Unix seconds now, saturating to 0 before the epoch (never panics).
fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}

/// The ports and identities the Tool Interceptor hook needs (F4-6).
///
/// The gateway builds these from the tenant policy engine, the Evidence Plane
/// seal path, and the Art. 14 oversight queue; tests build them from fakes.
pub struct AgentPorts {
    /// Tenant the agent acts for.
    pub tenant_id: String,
    /// Agent identity; doubles as the tenant policy role key.
    pub agent_id: String,
    /// Agent session id recorded in every sealed receipt.
    pub session_id: String,
    /// The interceptor consulted before every tool call.
    pub interceptor: Arc<dyn ToolInterceptorPort>,
    /// The human-oversight gate awaited for pending decisions. `None` means
    /// pending calls are cancelled (fail closed).
    pub oversight: Option<Arc<dyn OversightGatePort>>,
    /// Optional risk classifier; the default classification is
    /// [`AgentRiskTier::Minimal`], which the tenant policy can still block.
    pub risk_classifier: Option<Arc<dyn ToolRiskClassifier>>,
}

/// A configured Strands agent with NEXUS-ZT tools, hooks, and context management.
///
/// The inner Strands [`Agent`] is held behind an async mutex so that
/// [`invoke`](Self::invoke) can take `&self` and still mutate the agent across
/// `.await` points. This removes the need for callers to wrap the whole agent
/// in an `Arc<Mutex<NexusAgent>>`, enabling per-session agents without a
/// global lock bottleneck.
pub struct NexusAgent {
    agent: AsyncMutex<Agent>,
    max_iterations: u64,
    /// Last receipt id sealed in this agent's session (the chain link carried
    /// into the next receipt payload). Shared with the interceptor hook.
    chain: Arc<Mutex<Option<String>>>,
}

impl NexusAgent {
    /// Build an agent from `cfg`, resolving secrets through `secrets`.
    ///
    /// `model` is anything convertible into a Strands [`ModelSource`]: a model
    /// instance (such as [`strands::testing::MockModel`] in tests), a
    /// [`ModelRouter`](strands::ModelRouter), or a Bedrock model id.
    ///
    /// The context strategy is mapped onto the real Strands context manager by
    /// [`context_manager_for`], and a [`check_session_status`](SessionTools) tool
    /// is registered so the model can inspect provider sessions without ever
    /// seeing the underlying secret.
    ///
    /// # Errors
    ///
    /// Returns [`AgentError::Strands`] if the context strategy or the agent
    /// cannot be built.
    pub fn new(
        cfg: &AgentConfig,
        secrets: Arc<dyn SecretProvider>,
        model: impl Into<ModelSource>,
    ) -> Result<Self, AgentError> {
        let (agent, max_iterations) = build_agent(cfg, secrets, model)?;
        Ok(Self {
            agent: AsyncMutex::new(agent),
            max_iterations,
            chain: Arc::new(Mutex::new(None)),
        })
    }

    /// Build an agent with the Tool Interceptor wired into the session loop
    /// (F4-6).
    ///
    /// Identical to [`NexusAgent::new`] plus an async `BeforeToolCall` hook
    /// that intercepts every tool call before execution: the call is
    /// classified, sent to `ports.interceptor`, and a receipt is sealed for
    /// the attempt. Blocked calls are cancelled; pending calls wait on
    /// `ports.oversight` and are cancelled without a gate, a gate error, a
    /// rejection, or an expiry (fail closed).
    ///
    /// # Errors
    ///
    /// Returns [`AgentError::Strands`] if the context strategy or the agent
    /// cannot be built.
    pub fn new_with_interceptor(
        cfg: &AgentConfig,
        secrets: Arc<dyn SecretProvider>,
        model: impl Into<ModelSource>,
        ports: AgentPorts,
    ) -> Result<Self, AgentError> {
        let (agent, max_iterations) = build_agent(cfg, secrets, model)?;
        let chain = Arc::new(Mutex::new(None));
        register_interceptor_hook(&agent, ports, Arc::clone(&chain));
        Ok(Self {
            agent: AsyncMutex::new(agent),
            max_iterations,
            chain,
        })
    }

    /// The last receipt id sealed in this agent's session, when any call has
    /// been sealed (the chain link of the next receipt payload).
    #[must_use]
    pub fn last_receipt_id(&self) -> Option<String> {
        self.chain
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_else(|poisoned| poisoned.into_inner().clone())
    }

    /// Run one prompt on behalf of `user_id` and return the model's final text.
    ///
    /// The user id is placed in the invocation state (not the prompt), so the
    /// session tool resolves credentials for the correct user. `max_iterations`
    /// bounds the number of agent turns for this call.
    ///
    /// Every call starts from an empty conversation. A Strands agent keeps its
    /// messages from one invocation to the next, and the gateway shares one agent
    /// between all its callers: a kept conversation would put one caller's prompts
    /// and replies in front of the model while it answers another, and would let a
    /// request that was abandoned half way (its client left) leave its leftovers
    /// behind. A caller that wants earlier turns in context sends them in `prompt`,
    /// as the gateway does with the messages of a chat request.
    ///
    /// # Errors
    ///
    /// Returns [`AgentError::Strands`] if the invocation fails.
    pub async fn invoke(&self, prompt: &str, user_id: &str) -> Result<String, AgentError> {
        let mut agent = self.agent.lock().await;
        agent.messages_mut().clear();

        let state = InvocationState::new();
        let _ = state.insert(UserId(user_id.to_owned()));

        let options = InvokeOptions {
            limits: Some(InvokeLimits {
                turns: Some(self.max_iterations),
                ..InvokeLimits::default()
            }),
            invocation_state: Some(state),
            ..InvokeOptions::default()
        };

        let result = agent.invoke_with(prompt, options).await?;
        Ok(result.to_string())
    }
}

/// Builds the underlying Strands agent shared by both constructors: the
/// configured context manager, the session tool, and the observability hooks.
fn build_agent(
    cfg: &AgentConfig,
    secrets: Arc<dyn SecretProvider>,
    model: impl Into<ModelSource>,
) -> Result<(Agent, u64), AgentError> {
    let context_manager = context_manager_for(cfg.context_manager.clone())?;
    let tools = Arc::new(SessionTools::new(secrets)).tools();

    let agent = Agent::builder()
        .model(model)
        .context_manager(context_manager)
        .printer(false)
        .tools(tools)
        .build()?;

    // Observability hooks: log every model call and every tool execution.
    // Dropping the returned `HookCleanup` keeps each hook registered.
    agent.add_hook(|event: &mut BeforeModelCallEvent<'_>| {
        tracing::info!(model = ?event.model().model_id(), "model call");
    });
    agent.add_hook(|event: &mut AfterToolCallEvent| {
        tracing::info!(tool = %event.tool_use().name, "tool executed");
    });

    let max_iterations = u64::try_from(cfg.max_iterations).unwrap_or(u64::MAX);
    Ok((agent, max_iterations))
}

/// Records a sealed receipt id as the chain link carried into the next
/// receipt payload. An empty id (a seal that failed) never breaks the chain.
fn record_sealed(chain: &Mutex<Option<String>>, receipt_id: &str) {
    if receipt_id.is_empty() {
        return;
    }
    let owned = receipt_id.to_owned();
    match chain.lock() {
        Ok(mut guard) => *guard = Some(owned),
        Err(poisoned) => *poisoned.into_inner() = Some(owned),
    }
}

/// Registers the async `BeforeToolCall` Tool Interceptor hook (F4-6).
///
/// The hook intercepts every tool call before execution, builds the
/// [`AgentToolCall`], classifies its risk, seals the attempt receipt through
/// the port, and applies the decision: authorized calls proceed; blocked,
/// un-gated, rejected, expired, or failed calls are cancelled (fail closed).
fn register_interceptor_hook(agent: &Agent, ports: AgentPorts, chain: Arc<Mutex<Option<String>>>) {
    let AgentPorts {
        tenant_id,
        agent_id,
        session_id,
        interceptor,
        oversight,
        risk_classifier,
    } = ports;
    let tenant_id = Arc::new(tenant_id);
    let agent_id = Arc::new(agent_id);
    let session_id = Arc::new(session_id);

    agent.add_async_hook::<BeforeToolCallEvent>(move |event: &mut BeforeToolCallEvent| {
        let interceptor = Arc::clone(&interceptor);
        let oversight = oversight.clone();
        let risk_classifier = risk_classifier.clone();
        let tenant_id = Arc::clone(&tenant_id);
        let agent_id = Arc::clone(&agent_id);
        let session_id = Arc::clone(&session_id);
        let chain = Arc::clone(&chain);
        Box::pin(async move {
            let tool_use = event.tool_use();
            let now = unix_now();
            // The user id comes from the invocation state, never the prompt.
            let user_id = event
                .invocation_state()
                .get::<UserId>()
                .map(|user| user.0.clone())
                .unwrap_or_default();
            let previous_receipt_id = chain
                .lock()
                .map(|guard| guard.clone())
                .unwrap_or_else(|poisoned| poisoned.into_inner().clone());
            let mut call = AgentToolCall {
                tool_use_id: tool_use.tool_use_id.clone(),
                tool_name: tool_use.name.clone(),
                args: tool_use.input.clone(),
                action_type: tool_use.name.clone(),
                session_id: (*session_id).clone(),
                agent_id: (*agent_id).clone(),
                tenant_id: (*tenant_id).clone(),
                user_id,
                risk_tier: AgentRiskTier::Minimal,
                requires_human_oversight: false,
                timestamp_unix: now,
                intent_hash: String::new(),
                previous_receipt_id,
            };
            if let Some(classifier) = risk_classifier.as_deref() {
                call.risk_tier = classifier.classify(&call);
            }
            // Red line: high-risk agent actions never skip human oversight.
            call.requires_human_oversight = call.risk_tier.requires_human_oversight();
            match intent_hash(&call) {
                Ok(hash) => call.intent_hash = hash,
                Err(err) => {
                    event.set_cancel(format!("tool call refused: intent hash failed: {err}"));
                    return;
                }
            }

            let decision = match interceptor.intercept(&call).await {
                Ok(decision) => decision,
                Err(err) => {
                    // Fail closed: without a sealed receipt the tool never runs.
                    event.set_cancel(format!(
                        "tool call refused: interceptor failed closed: {err}"
                    ));
                    return;
                }
            };

            // Chain the session: every sealed attempt (authorized, blocked, or
            // pending) becomes the previous_receipt_id of the next receipt.
            let receipt_id = match &decision {
                InterceptDecision::Authorized { receipt_id, .. }
                | InterceptDecision::Blocked { receipt_id, .. }
                | InterceptDecision::PendingHumanOversight { receipt_id, .. } => receipt_id.clone(),
            };
            record_sealed(&chain, &receipt_id);

            match resolve_decision(&decision, oversight.as_ref(), &call.tenant_id, now).await {
                Ok(crate::interceptor::ToolCallAction::Proceed) => {
                    tracing::info!(
                        tool = %call.tool_name,
                        receipt_id = %receipt_id,
                        "tool call authorized and sealed"
                    );
                }
                Ok(crate::interceptor::ToolCallAction::Cancel(reason)) => {
                    event.set_cancel(reason);
                }
                Err(err) => {
                    event.set_cancel(format!(
                        "tool call refused: human oversight failed closed: {err}"
                    ));
                }
            }
        })
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interceptor::InterceptorError;
    use nexus_core::config::ContextStrategy;
    use nexus_secrets::StaticSecretProvider;
    use strands::testing::{MockModel, MockTurn};
    use strands::types::{ContentBlock, ToolUseBlock};

    /// A model turn that asks for the session tool.
    fn tool_turn() -> MockTurn {
        MockTurn::content([ContentBlock::ToolUse(ToolUseBlock::new(
            "check_session_status",
            "call-1",
            serde_json::json!({ "provider": "deepseek" }),
        ))])
    }

    /// An interceptor that blocks every call (the policy engine's refusal).
    struct BlockedInterceptor;

    #[async_trait::async_trait]
    impl ToolInterceptorPort for BlockedInterceptor {
        async fn intercept(
            &self,
            _call: &AgentToolCall,
        ) -> Result<InterceptDecision, InterceptorError> {
            Ok(InterceptDecision::Blocked {
                reason: "action_not_allowed_for_role".to_owned(),
                receipt_id: "rcpt-blocked".to_owned(),
            })
        }
    }

    /// An interceptor that authorizes every call and records what it saw.
    #[derive(Default)]
    struct AuthorizingInterceptor {
        calls: std::sync::Mutex<Vec<AgentToolCall>>,
    }

    #[async_trait::async_trait]
    impl ToolInterceptorPort for AuthorizingInterceptor {
        async fn intercept(
            &self,
            call: &AgentToolCall,
        ) -> Result<InterceptDecision, InterceptorError> {
            self.calls
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .push(call.clone());
            Ok(InterceptDecision::Authorized {
                receipt_id: "rcpt-ok".to_owned(),
                receipt_kind: 9,
                leaf_index: Some(0),
                tree_size: Some(1),
            })
        }
    }

    fn config(strategy: ContextStrategy) -> AgentConfig {
        AgentConfig {
            max_iterations: 7,
            context_manager: strategy,
        }
    }

    fn static_secrets() -> Arc<dyn SecretProvider> {
        Arc::new(StaticSecretProvider::new(
            b"cookie-jar".to_vec(),
            "token-123",
            b"audit-key",
        ))
    }

    #[test]
    fn builds_with_the_summarize_strategy() {
        let agent = NexusAgent::new(
            &config(ContextStrategy::Summarize),
            static_secrets(),
            MockModel::new(),
        );
        assert!(agent.is_ok());
        assert_eq!(agent.expect("agent should build").max_iterations, 7);
    }

    #[test]
    fn builds_with_the_offload_strategy() {
        let agent = NexusAgent::new(
            &config(ContextStrategy::Offload),
            static_secrets(),
            MockModel::new(),
        );
        assert!(agent.is_ok());
    }

    #[test]
    fn builds_with_the_emergency_truncate_strategy() {
        let agent = NexusAgent::new(
            &config(ContextStrategy::EmergencyTruncate),
            static_secrets(),
            MockModel::new(),
        );
        assert!(agent.is_ok());
    }

    #[tokio::test]
    async fn invokes_the_model_and_returns_its_text() {
        let model = MockModel::from_turns(["Hello from Strands"]);
        let mut agent =
            NexusAgent::new(&config(ContextStrategy::Summarize), static_secrets(), model)
                .expect("agent should build");

        let text = agent
            .invoke("Say hello", "user-1")
            .await
            .expect("invocation should succeed");

        assert_eq!(text, "Hello from Strands");
    }

    #[tokio::test]
    async fn a_callers_conversation_is_not_carried_into_the_next_call() {
        let model = MockModel::from_turns(["first reply", "second reply"]);
        let mut agent =
            NexusAgent::new(&config(ContextStrategy::Summarize), static_secrets(), model)
                .expect("agent should build");

        agent
            .invoke("the first caller's question", "user-1")
            .await
            .expect("first call");
        assert_eq!(agent.agent.messages().len(), 2, "a question and its reply");

        let text = agent
            .invoke("the second caller's question", "user-2")
            .await
            .expect("second call");
        assert_eq!(text, "second reply");
        assert_eq!(
            agent.agent.messages().len(),
            2,
            "only the second caller's exchange is in the conversation"
        );
    }

    // -----------------------------------------------------------------------
    // F4-6: the Tool Interceptor hook in the session loop
    // -----------------------------------------------------------------------

    #[tokio::test]
    async fn a_blocked_tool_call_is_cancelled_before_execution() {
        let model = MockModel::from_turns([tool_turn(), MockTurn::text("done")]);
        let mut agent = NexusAgent::new_with_interceptor(
            &config(ContextStrategy::Summarize),
            static_secrets(),
            model,
            AgentPorts {
                tenant_id: "acme".to_owned(),
                agent_id: "deployer".to_owned(),
                session_id: "session-1".to_owned(),
                interceptor: Arc::new(BlockedInterceptor),
                oversight: None,
                risk_classifier: None,
            },
        )
        .expect("agent should build");

        let text = agent
            .invoke("call the tool", "user-1")
            .await
            .expect("invocation should succeed");
        assert_eq!(text, "done");

        // The call was intercepted and cancelled before execution: the tool
        // result the model saw carries the block reason, and the session chain
        // recorded the sealed blocked attempt.
        let transcript = format!("{:?}", agent.agent.messages());
        assert!(
            transcript.contains("blocked by tenant policy"),
            "the cancel reason never reached the model: {transcript}"
        );
        assert!(!transcript.contains("active"), "the tool executed anyway");
        assert_eq!(agent.last_receipt_id().as_deref(), Some("rcpt-blocked"));
    }

    #[tokio::test]
    async fn an_authorized_tool_call_executes_and_chains() {
        let model = MockModel::from_turns([tool_turn(), MockTurn::text("done")]);
        let concrete = Arc::new(AuthorizingInterceptor::default());
        let interceptor: Arc<dyn ToolInterceptorPort> = concrete.clone();
        let mut agent = NexusAgent::new_with_interceptor(
            &config(ContextStrategy::Summarize),
            static_secrets(),
            model,
            AgentPorts {
                tenant_id: "acme".to_owned(),
                agent_id: "deployer".to_owned(),
                session_id: "session-1".to_owned(),
                interceptor,
                oversight: None,
                risk_classifier: None,
            },
        )
        .expect("agent should build");

        let text = agent
            .invoke("call the tool", "user-1")
            .await
            .expect("invocation should succeed");
        assert_eq!(text, "done");

        // The interceptor saw exactly one call, built from the invocation
        // state and the agent identities — never from the prompt.
        let calls = concrete
            .calls
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        assert_eq!(calls.len(), 1, "one tool call, one interception");
        let call = &calls[0];
        assert_eq!(call.tool_name, "check_session_status");
        assert_eq!(call.tenant_id, "acme");
        assert_eq!(call.agent_id, "deployer");
        assert_eq!(call.session_id, "session-1");
        assert_eq!(call.user_id, "user-1");
        assert!(!call.intent_hash.is_empty(), "the intent hash is sealed");
        assert_eq!(call.previous_receipt_id, None, "first call of the session");
        drop(calls);

        // The tool executed: the transcript holds its real result, not a cancel.
        let transcript = format!("{:?}", agent.agent.messages());
        assert!(
            transcript.contains("active"),
            "the tool never ran: {transcript}"
        );
        assert_eq!(agent.last_receipt_id().as_deref(), Some("rcpt-ok"));
    }
}
