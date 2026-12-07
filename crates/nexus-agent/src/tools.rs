//! A tool that resolves a provider session through the F2 [`SecretProvider`].
//!
//! The tool never returns the secret itself to the model: it asks the broker for
//! the provider token and reports only whether a session is active. The
//! `user_id` comes from the invocation state, never from the model prompt, so a
//! caller cannot make the model act on another user's session.

use std::sync::Arc;

use nexus_secrets::SecretProvider;
use strands::ToolContext;

use crate::error::SessionToolError;

/// The caller's user id, taken from the invocation state and never from the prompt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserId(
    /// The raw user id string.
    pub String,
);

/// Session-inspection tools backed by the secret broker.
pub struct SessionTools {
    secrets: Arc<dyn SecretProvider>,
}

impl SessionTools {
    /// Creates the tool set that resolves credentials through `secrets`.
    #[must_use]
    pub fn new(secrets: Arc<dyn SecretProvider>) -> Self {
        Self { secrets }
    }
}

#[strands::tools]
impl SessionTools {
    /// Query the status of a provider session without exposing the secret.
    ///
    /// The provider token is resolved through the broker and only its presence
    /// is reported; the token value is never returned to the model.
    #[strands::tool]
    pub async fn check_session_status(
        &self,
        #[tool(context)] ctx: &ToolContext,
        /// Provider identifier, for example "deepseek".
        provider: String,
    ) -> Result<String, SessionToolError> {
        let user = ctx
            .invocation_state()
            .get::<UserId>()
            .ok_or(SessionToolError::MissingUserId)?;
        // Resolve through the broker; the token itself is never surfaced.
        let token = self.secrets.provider_token(&provider, &user.0).await?;
        let status = if token.is_empty() {
            "inactive"
        } else {
            "active"
        };
        Ok(format!(
            "Session for {provider} (user {}): {status}",
            user.0
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_secrets::StaticSecretProvider;
    use serde_json::json;
    use strands::ToolUse;

    fn context_with_user(user_id: &str) -> ToolContext {
        let context = strands::testing::tool_context(ToolUse::new(
            "check_session_status",
            "tool-1",
            json!({ "provider": "deepseek" }),
        ));
        let _ = context
            .invocation_state()
            .insert(UserId(user_id.to_owned()));
        context
    }

    #[tokio::test]
    async fn reports_an_active_session_from_the_static_provider() {
        let secrets: Arc<dyn SecretProvider> = Arc::new(StaticSecretProvider::new(
            vec![1, 2, 3],
            "token-123",
            vec![4, 5, 6],
        ));
        let tools = SessionTools::new(secrets);
        let context = context_with_user("user-1");

        let status = tools
            .check_session_status(&context, "deepseek".to_owned())
            .await
            .expect("session status should resolve");

        assert_eq!(status, "Session for deepseek (user user-1): active");
    }

    #[tokio::test]
    async fn reports_inactive_when_the_provider_has_no_token() {
        let secrets: Arc<dyn SecretProvider> =
            Arc::new(StaticSecretProvider::new(Vec::new(), "", Vec::new()));
        let tools = SessionTools::new(secrets);
        let context = context_with_user("user-2");

        let status = tools
            .check_session_status(&context, "deepseek".to_owned())
            .await
            .expect("session status should resolve");

        assert_eq!(status, "Session for deepseek (user user-2): inactive");
    }

    #[tokio::test]
    async fn fails_with_a_typed_error_when_the_user_id_is_absent() {
        let secrets: Arc<dyn SecretProvider> =
            Arc::new(StaticSecretProvider::new(vec![1], "token", vec![2]));
        let tools = SessionTools::new(secrets);
        let context = strands::testing::tool_context(ToolUse::new(
            "check_session_status",
            "tool-1",
            json!({}),
        ));

        let error = tools
            .check_session_status(&context, "deepseek".to_owned())
            .await
            .expect_err("missing user id must fail");

        assert!(matches!(error, SessionToolError::MissingUserId));
    }
}
