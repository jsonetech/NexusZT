//! Basil-backed [`SecretProvider`] implementation.
//!
//! Connects to the local Basil broker over its Unix domain socket and resolves
//! credentials through the broker's `SecretService.GetSecret` RPC. The broker
//! applies its own authorization policy; this client only transports the
//! request and maps the response.
//!
//! The transport is only available on Unix targets (Basil's socket is a Unix
//! domain socket and `tokio::net::UnixStream` is `cfg(unix)`). On other
//! platforms construction still succeeds but every resolution returns
//! [`SecretsError::UnsupportedPlatform`], so the application compiles and its
//! tests run anywhere.

use std::path::PathBuf;
use std::time::Duration;

use async_trait::async_trait;
use basil_proto::broker::v1::secret_service_client::SecretServiceClient;
use basil_proto::broker::v1::GetSecretRequest;
use nexus_core::config::CredentialNames;
use tonic::transport::Channel;

use crate::error::{SecretsError, SecretsResult};
use crate::ident::{validate_provider, validate_user_id};
use crate::provider::SecretProvider;

/// Default per-request timeout, matching the Basil client default.
const DEFAULT_TIMEOUT_SECS: u64 = 30;

/// A [`SecretProvider`] that resolves credentials from a Basil broker.
///
/// Build one with [`BasilSecretProvider::connect`] (which probes the socket and
/// fails fast with a typed error when no broker is listening) or
/// [`BasilSecretProvider::lazy`] (which defers the connection attempt to the
/// first request). Both are non-blocking: neither panics nor retries forever.
#[derive(Clone)]
pub struct BasilSecretProvider {
    socket_path: PathBuf,
    credential_names: CredentialNames,
    timeout_secs: u64,
    channel: Option<Channel>,
}

impl std::fmt::Debug for BasilSecretProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BasilSecretProvider")
            .field("socket_path", &self.socket_path)
            .field("credential_names", &self.credential_names)
            .field("timeout_secs", &self.timeout_secs)
            .field("connected", &self.channel.is_some())
            .finish()
    }
}

impl BasilSecretProvider {
    /// Build a provider that connects immediately, returning a typed error when
    /// the socket is missing or the connection fails.
    ///
    /// Use this at startup when a broker is expected to be present.
    pub async fn connect(
        socket_path: impl Into<PathBuf>,
        names: CredentialNames,
    ) -> SecretsResult<Self> {
        Self::connect_with_timeout(socket_path, names, DEFAULT_TIMEOUT_SECS).await
    }

    /// Like [`connect`](Self::connect) with an explicit per-request timeout.
    pub async fn connect_with_timeout(
        socket_path: impl Into<PathBuf>,
        names: CredentialNames,
        timeout_secs: u64,
    ) -> SecretsResult<Self> {
        let socket_path = socket_path.into();
        let channel = connect_channel(&socket_path, timeout_secs).await?;
        Ok(Self {
            socket_path,
            credential_names: names,
            timeout_secs,
            channel: Some(channel),
        })
    }

    /// Build a provider that defers connecting until the first request.
    ///
    /// Construction never fails; a missing broker surfaces as a typed error on
    /// the first [`SecretProvider`] call. This is the convenient path for local
    /// development where no broker runs.
    #[must_use]
    pub fn lazy(socket_path: impl Into<PathBuf>, names: CredentialNames) -> Self {
        Self {
            socket_path: socket_path.into(),
            credential_names: names,
            timeout_secs: DEFAULT_TIMEOUT_SECS,
            channel: None,
        }
    }

    /// The socket path this provider targets.
    #[must_use]
    pub fn socket_path(&self) -> &std::path::Path {
        &self.socket_path
    }

    /// The logical credential names this provider resolves.
    #[must_use]
    pub fn credential_names(&self) -> &CredentialNames {
        &self.credential_names
    }

    /// Whether a transport channel has been established.
    #[must_use]
    pub fn is_connected(&self) -> bool {
        self.channel.is_some()
    }

    /// Resolve the underlying secret id and fetch its raw bytes.
    async fn fetch(&mut self, secret_id: String) -> SecretsResult<Vec<u8>> {
        if self.channel.is_none() {
            let channel = connect_channel(&self.socket_path, self.timeout_secs).await?;
            self.channel = Some(channel);
        }
        let channel = self
            .channel
            .clone()
            .ok_or(SecretsError::UnsupportedPlatform)?;
        let mut client = SecretServiceClient::new(channel);
        let response = tokio::time::timeout(
            Duration::from_secs(self.timeout_secs),
            client.get_secret(GetSecretRequest {
                secret_id,
                version: None,
            }),
        )
        .await
        .map_err(|_| SecretsError::Timeout {
            timeout_secs: self.timeout_secs,
        })?
        .map_err(|status| SecretsError::BrokerStatus {
            code: status.code(),
            message: status.message().to_string(),
        })?;
        // `GetSecretResponse` zeroizes its `value` on drop, so the field cannot
        // be moved out; take the bytes instead (mirrors the upstream client).
        let mut body = response.into_inner();
        Ok(std::mem::take(&mut body.value))
    }
}

#[async_trait]
impl SecretProvider for BasilSecretProvider {
    async fn session_cookies(&self, user_id: &str) -> SecretsResult<Vec<u8>> {
        invalid_identifier("user id", validate_user_id(user_id))?;
        let secret_id = format!("{}/{}", self.credential_names.session_cookies, user_id);
        let mut clone = self.clone();
        clone.fetch(secret_id).await
    }

    async fn provider_token(&self, provider: &str, user_id: &str) -> SecretsResult<String> {
        // Both parts come from outside (the caller's `user`, the model's choice of provider):
        // neither may change which secret the id names.
        invalid_identifier("provider", validate_provider(provider))?;
        invalid_identifier("user id", validate_user_id(user_id))?;
        let secret_id = format!(
            "{}/{}/{}",
            self.credential_names.provider_tokens, provider, user_id
        );
        let mut clone = self.clone();
        let bytes = clone.fetch(secret_id).await?;
        String::from_utf8(bytes).map_err(|_| SecretsError::InvalidUtf8)
    }

    async fn audit_signing_key(&self) -> SecretsResult<Vec<u8>> {
        let secret_id = self.credential_names.audit_signing_key.clone();
        let mut clone = self.clone();
        clone.fetch(secret_id).await
    }
}

/// Turns the verdict of an identifier check into a [`SecretsError`].
fn invalid_identifier(what: &'static str, checked: Result<(), &'static str>) -> SecretsResult<()> {
    checked.map_err(|reason| SecretsError::InvalidIdentifier { what, reason })
}

/// Establish a tonic [`Channel`] over the broker's Unix socket.
///
/// On Unix this connects a `UnixStream` to `path`. On other platforms it
/// returns [`SecretsError::UnsupportedPlatform`] without attempting I/O.
async fn connect_channel(path: &std::path::Path, timeout_secs: u64) -> SecretsResult<Channel> {
    #[cfg(unix)]
    {
        use tonic::transport::{Endpoint, Uri};

        if !path.exists() {
            return Err(SecretsError::SocketNotFound {
                path: path.to_path_buf(),
            });
        }
        let socket = path.to_path_buf();
        let endpoint =
            Endpoint::try_from("http://[::]:50051").map_err(|err| SecretsError::Transport {
                path: path.to_path_buf(),
                message: err.to_string(),
            })?;
        let endpoint = endpoint.connect_timeout(Duration::from_secs(timeout_secs));
        endpoint
            .connect_with_connector(tower::service_fn(move |_: Uri| {
                let socket = socket.clone();
                async move {
                    tokio::net::UnixStream::connect(socket)
                        .await
                        .map(hyper_util::rt::TokioIo::new)
                }
            }))
            .await
            .map_err(|err| SecretsError::Transport {
                path: path.to_path_buf(),
                message: err.to_string(),
            })
    }

    #[cfg(not(unix))]
    {
        let _ = (path, timeout_secs);
        Err(SecretsError::UnsupportedPlatform)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names() -> CredentialNames {
        CredentialNames::default()
    }

    #[tokio::test]
    async fn lazy_provider_construction_does_not_connect() {
        let provider = BasilSecretProvider::lazy("/nonexistent/basil/broker.sock", names());
        assert!(!provider.is_connected());
        assert_eq!(
            provider.socket_path(),
            std::path::Path::new("/nonexistent/basil/broker.sock")
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn connect_reports_missing_socket() {
        let path = std::env::temp_dir().join(format!(
            "nexus-secrets-missing-{}-{}.sock",
            std::process::id(),
            uuid_like()
        ));
        let _ = std::fs::remove_file(&path);
        let err = BasilSecretProvider::connect(&path, names())
            .await
            .expect_err("missing socket must fail");
        assert!(matches!(err, SecretsError::SocketNotFound { .. }));
    }

    #[cfg(not(unix))]
    #[tokio::test]
    async fn connect_is_unsupported_on_non_unix() {
        let err = BasilSecretProvider::connect("/tmp/basil-agent.sock", names())
            .await
            .expect_err("non-unix must be unsupported");
        assert!(matches!(err, SecretsError::UnsupportedPlatform));
    }

    #[tokio::test]
    async fn lazy_provider_resolves_to_typed_error_without_broker() {
        // No broker is running in the test environment, so the first request
        // must surface a typed error rather than panic.
        let provider = BasilSecretProvider::lazy(
            std::env::temp_dir().join("nexus-secrets-no-broker.sock"),
            names(),
        );
        let err = provider
            .audit_signing_key()
            .await
            .expect_err("no broker must error");
        // On unix this is SocketNotFound; elsewhere UnsupportedPlatform. Both
        // are typed, non-panicking failures.
        assert!(matches!(
            err,
            SecretsError::SocketNotFound { .. } | SecretsError::UnsupportedPlatform
        ));
    }

    #[tokio::test]
    async fn identifiers_that_would_change_the_secret_id_never_reach_the_broker() {
        // The socket does not exist, so a request that got as far as the broker would fail
        // with SocketNotFound: InvalidIdentifier proves it was stopped before.
        let provider = BasilSecretProvider::lazy("/nonexistent/broker.sock", names());
        let rejected = |err: SecretsError, what: &str| {
            assert!(
                matches!(&err, SecretsError::InvalidIdentifier { what: w, .. } if *w == what),
                "{err:?}"
            );
        };

        let err = provider.provider_token("deepseek", "../alice").await;
        rejected(err.expect_err("path in user id"), "user id");
        let err = provider.provider_token("deepseek/alice", "bob").await;
        rejected(err.expect_err("path in provider"), "provider");
        let err = provider.provider_token("", "bob").await;
        rejected(err.expect_err("empty provider"), "provider");
        let err = provider.session_cookies("a/b").await;
        rejected(err.expect_err("path in user id"), "user id");

        // A well-formed pair gets as far as looking for the broker.
        let err = provider
            .provider_token("deepseek", "alice@example.com")
            .await;
        assert!(!matches!(
            err.expect_err("no broker"),
            SecretsError::InvalidIdentifier { .. }
        ));
    }

    #[tokio::test]
    async fn provider_is_object_safe() {
        let provider: Box<dyn SecretProvider> = Box::new(BasilSecretProvider::lazy(
            "/nonexistent/broker.sock",
            names(),
        ));
        assert!(provider.audit_signing_key().await.is_err());
    }

    /// Small unique suffix without pulling in a uuid dependency.
    #[cfg(unix)]
    fn uuid_like() -> u128 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    }
}
