//! The [`SecretProvider`] abstraction and a static in-memory implementation.
//!
//! Callers depend on this trait, never on a concrete broker. The Basil-backed
//! provider lives in [`crate::BasilSecretProvider`]; a fake implementation is
//! provided here for tests and for local development without a broker.

use async_trait::async_trait;
use nexus_core::config::Redacted;

use crate::error::SecretsResult;

/// Resolves the three credential classes the gateway needs at request time.
///
/// Implementations fetch short-lived credentials from a broker on demand rather
/// than storing them on disk. The trait is object-safe (`async_trait`) so a
/// single `Arc<dyn SecretProvider>` can be shared across the gateway.
#[async_trait]
pub trait SecretProvider: Send + Sync {
    /// Return the browser session-cookie bundle for `user_id`.
    ///
    /// The bytes are the serialized cookie jar the browser pool loads.
    async fn session_cookies(&self, user_id: &str) -> SecretsResult<Vec<u8>>;

    /// Return the upstream provider token for `provider` on behalf of `user_id`.
    async fn provider_token(&self, provider: &str, user_id: &str) -> SecretsResult<String>;

    /// Return the audit signing key used to sign audit-log entries.
    async fn audit_signing_key(&self) -> SecretsResult<Vec<u8>>;
}

/// A [`SecretProvider`] backed by fixed in-memory values.
///
/// Useful for tests and for local development where no broker is available. It
/// never touches the network or the filesystem. `Debug` says which values are
/// set and never what they are.
#[derive(Clone, Default)]
pub struct StaticSecretProvider {
    session_cookies: Vec<u8>,
    provider_token: String,
    audit_signing_key: Vec<u8>,
}

impl std::fmt::Debug for StaticSecretProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Destructured, so that a field added later has to be considered here.
        let Self {
            session_cookies,
            provider_token,
            audit_signing_key,
        } = self;
        f.debug_struct("StaticSecretProvider")
            .field("session_cookies", &Redacted::of(session_cookies))
            .field("provider_token", &Redacted::of(provider_token))
            .field("audit_signing_key", &Redacted::of(audit_signing_key))
            .finish()
    }
}

impl StaticSecretProvider {
    /// Build a static provider from fixed values.
    #[must_use]
    pub fn new(
        session_cookies: impl Into<Vec<u8>>,
        provider_token: impl Into<String>,
        audit_signing_key: impl Into<Vec<u8>>,
    ) -> Self {
        Self {
            session_cookies: session_cookies.into(),
            provider_token: provider_token.into(),
            audit_signing_key: audit_signing_key.into(),
        }
    }
}

#[async_trait]
impl SecretProvider for StaticSecretProvider {
    async fn session_cookies(&self, _user_id: &str) -> SecretsResult<Vec<u8>> {
        Ok(self.session_cookies.clone())
    }

    async fn provider_token(&self, _provider: &str, _user_id: &str) -> SecretsResult<String> {
        Ok(self.provider_token.clone())
    }

    async fn audit_signing_key(&self) -> SecretsResult<Vec<u8>> {
        Ok(self.audit_signing_key.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn static_provider_returns_configured_values() {
        let provider = StaticSecretProvider::new(b"cookie-jar".to_vec(), "token-123", b"audit-key");
        assert_eq!(
            provider.session_cookies("user-1").await.expect("cookies"),
            b"cookie-jar".to_vec()
        );
        assert_eq!(
            provider
                .provider_token("deepseek", "user-1")
                .await
                .expect("token"),
            "token-123"
        );
        assert_eq!(
            provider.audit_signing_key().await.expect("audit key"),
            b"audit-key".to_vec()
        );
    }

    #[test]
    fn debug_says_which_values_are_set_and_never_what_they_are() {
        // Bytes would be listed as numbers by a derived `Debug`, so the whole output is pinned.
        let provider =
            StaticSecretProvider::new(vec![0xAB, 0xCD], "canary-token", vec![0xEF, 0x01, 0x23]);
        assert_eq!(
            format!("{provider:?}"),
            "StaticSecretProvider { session_cookies: <redacted>, provider_token: <redacted>, \
             audit_signing_key: <redacted> }"
        );
        assert!(!format!("{provider:#?}").contains("canary"));

        let unset = StaticSecretProvider::default();
        assert_eq!(
            format!("{unset:?}"),
            "StaticSecretProvider { session_cookies: <empty>, provider_token: <empty>, \
             audit_signing_key: <empty> }"
        );
    }

    #[tokio::test]
    async fn static_provider_is_object_safe() {
        // A `Box<dyn SecretProvider>` must compile: this is the shape the
        // gateway stores in its shared state.
        let provider: Box<dyn SecretProvider> =
            Box::new(StaticSecretProvider::new(vec![1, 2, 3], "t", vec![4, 5, 6]));
        assert_eq!(
            provider.session_cookies("u").await.expect("cookies"),
            vec![1, 2, 3]
        );
    }
}
