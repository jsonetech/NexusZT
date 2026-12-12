//! The NEXUS-ZT agent loop built on the real Strands 0.1.0 APIs.
//!
//! [`NexusAgent`] wraps a `strands::Agent` configured with the F1 [`AgentConfig`]
//! (`max_iterations` and the context strategy), the session-inspection tool, and
//! observability hooks. `max_iterations` is applied per invocation as
//! [`InvokeLimits::turns`], the real Strands mechanism that bounds the loop; the
//! roadmap's `AgentBuilder::max_iterations(..)` does not exist in the preview
//! crate and is not used.

use std::sync::Arc;

use nexus_core::config::AgentConfig;
use nexus_secrets::SecretProvider;
use strands::hooks::{AfterToolCallEvent, BeforeModelCallEvent};
use strands::{Agent, InvocationState, InvokeLimits, InvokeOptions, ModelSource};

use crate::context::context_manager_for;
use crate::error::AgentError;
use crate::tools::{SessionTools, UserId};

/// A configured Strands agent with NEXUS-ZT tools, hooks, and context management.
pub struct NexusAgent {
    agent: Agent,
    max_iterations: u64,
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
        Ok(Self {
            agent,
            max_iterations,
        })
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
    pub async fn invoke(&mut self, prompt: &str, user_id: &str) -> Result<String, AgentError> {
        self.agent.messages_mut().clear();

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

        let result = self.agent.invoke_with(prompt, options).await?;
        Ok(result.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_core::config::ContextStrategy;
    use nexus_secrets::StaticSecretProvider;
    use strands::testing::MockModel;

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
}
