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
//!
//! The connection to the broker is made once and shared by every request and every clone of
//! the provider (see [`BasilSecretProvider`]); it is not dialled per request.

use std::future::Future;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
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
///
/// The connection is dialled once, by `connect` or by the first request of a `lazy` provider,
/// and kept: every later request, from this provider or from any clone of it, reuses it. A request
/// that fails (a broker error, a timeout) drops it, so the next request dials a fresh one
/// instead of trusting a connection that may be the reason for the failure.
#[derive(Clone)]
pub struct BasilSecretProvider {
    socket_path: PathBuf,
    credential_names: CredentialNames,
    timeout_secs: u64,
    channel: Arc<ChannelCache<Channel>>,
}

/// The broker connection, shared by every clone of a [`BasilSecretProvider`].
///
/// A `lazy` provider used to dial the broker for every request: each request ran on a clone of
/// the provider, and the connection it made lived and died with that clone. Keeping the cache
/// behind an [`Arc`] lets one request's connection serve the next.
///
/// Generic over the channel type so that the rules below can be tested without a broker.
struct ChannelCache<C> {
    slot: Mutex<Option<C>>,
}

impl<C: Clone> ChannelCache<C> {
    fn new(channel: Option<C>) -> Self {
        Self {
            slot: Mutex::new(channel),
        }
    }

    /// The lock is only ever held for a clone or an assignment, never across an `.await`, and a
    /// panic in either leaves the slot in a valid state, so a poisoned lock is simply used.
    fn slot(&self) -> MutexGuard<'_, Option<C>> {
        self.slot.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn is_connected(&self) -> bool {
        self.slot().is_some()
    }

    /// Drop the channel: the next request dials a new one.
    fn forget(&self) {
        *self.slot() = None;
    }

    /// The cached channel, or else the one `dial` makes, which is cached from then on.
    ///
    /// Requests that arrive together before any channel exists each dial their own, and the
    /// last to finish stays cached. Nobody waits for somebody else's dial, so a broker that is
    /// slow to answer cannot queue the requests behind it. A failed dial caches nothing.
    async fn get_or_dial<F, Fut>(&self, dial: F) -> SecretsResult<C>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = SecretsResult<C>>,
    {
        let cached = self.slot().clone();
        if let Some(channel) = cached {
            return Ok(channel);
        }
        let channel = dial().await?;
        *self.slot() = Some(channel.clone());
        Ok(channel)
    }
}

impl std::fmt::Debug for BasilSecretProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BasilSecretProvider")
            .field("socket_path", &self.socket_path)
            .field("credential_names", &self.credential_names)
            .field("timeout_secs", &self.timeout_secs)
            .field("connected", &self.channel.is_connected())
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
            channel: Arc::new(ChannelCache::new(Some(channel))),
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
            channel: Arc::new(ChannelCache::new(None)),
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

    /// Whether a transport channel is currently held. It is `false` for a `lazy` provider until
    /// its first request, and again after a request has failed.
    #[must_use]
    pub fn is_connected(&self) -> bool {
        self.channel.is_connected()
    }

    /// Resolve the underlying secret id and fetch its raw bytes.
    ///
    /// Uses the shared connection, dialling it first if there is none. When the request fails
    /// the connection is dropped (see [`BasilSecretProvider`]).
    async fn fetch(&self, secret_id: String) -> SecretsResult<Vec<u8>> {
        let channel = self
            .channel
            .get_or_dial(|| connect_channel(&self.socket_path, self.timeout_secs))
            .await?;
        let mut client = SecretServiceClient::new(channel);
        let outcome = tokio::time::timeout(
            Duration::from_secs(self.timeout_secs),
            client.get_secret(GetSecretRequest {
                secret_id,
                version: None,
            }),
        )
        .await;
        let response = match outcome {
            Ok(Ok(response)) => response,
            Ok(Err(status)) => {
                self.channel.forget();
                return Err(SecretsError::BrokerStatus {
                    code: status.code(),
                    message: status.message().to_string(),
                });
            }
            Err(_elapsed) => {
                self.channel.forget();
                return Err(SecretsError::Timeout {
                    timeout_secs: self.timeout_secs,
                });
            }
        };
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
        self.fetch(secret_id).await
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
        let bytes = self.fetch(secret_id).await?;
        String::from_utf8(bytes).map_err(|_| SecretsError::InvalidUtf8)
    }

    async fn audit_signing_key(&self) -> SecretsResult<Vec<u8>> {
        let secret_id = self.credential_names.audit_signing_key.clone();
        self.fetch(secret_id).await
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

    /// Stands in for a channel: remembers which dial made it.
    #[derive(Clone, Debug, PartialEq, Eq)]
    struct FakeChannel(usize);

    /// Counts its dials; the nth successful one yields `FakeChannel(n)`.
    #[derive(Default)]
    struct Dialer(std::sync::atomic::AtomicUsize);

    impl Dialer {
        fn dials(&self) -> usize {
            self.0.load(std::sync::atomic::Ordering::SeqCst)
        }

        fn dial(&self) -> std::future::Ready<SecretsResult<FakeChannel>> {
            let nth = self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
            std::future::ready(Ok(FakeChannel(nth)))
        }

        fn fail(&self) -> std::future::Ready<SecretsResult<FakeChannel>> {
            self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            std::future::ready(Err(SecretsError::SocketNotFound {
                path: PathBuf::from("/no/broker.sock"),
            }))
        }
    }

    #[tokio::test]
    async fn the_first_request_dials_and_every_later_one_reuses_the_channel() {
        let (cache, dialer) = (ChannelCache::new(None), Dialer::default());
        assert!(!cache.is_connected());

        for _ in 0..5 {
            let channel = cache.get_or_dial(|| dialer.dial()).await.expect("dials");
            assert_eq!(channel, FakeChannel(1));
        }
        assert_eq!(dialer.dials(), 1, "one connection for five requests");
        assert!(cache.is_connected());
    }

    #[tokio::test]
    async fn a_channel_made_at_construction_is_used_without_dialing() {
        let (cache, dialer) = (ChannelCache::new(Some(FakeChannel(7))), Dialer::default());
        assert!(cache.is_connected());
        let channel = cache.get_or_dial(|| dialer.dial()).await.expect("cached");
        assert_eq!(channel, FakeChannel(7));
        assert_eq!(dialer.dials(), 0);
    }

    #[tokio::test]
    async fn a_failed_dial_caches_nothing_and_the_next_request_tries_again() {
        let (cache, dialer) = (ChannelCache::new(None), Dialer::default());
        let err = cache
            .get_or_dial(|| dialer.fail())
            .await
            .expect_err("no broker");
        assert!(matches!(err, SecretsError::SocketNotFound { .. }), "{err}");
        assert!(!cache.is_connected());

        // The broker has come up in the meantime.
        let channel = cache.get_or_dial(|| dialer.dial()).await.expect("dials");
        assert_eq!(channel, FakeChannel(2));
        assert_eq!(dialer.dials(), 2);
    }

    #[tokio::test]
    async fn forgetting_the_channel_makes_the_next_request_dial_a_new_one() {
        let (cache, dialer) = (ChannelCache::new(None), Dialer::default());
        cache.get_or_dial(|| dialer.dial()).await.expect("dials");

        cache.forget();
        assert!(!cache.is_connected());
        let second = cache.get_or_dial(|| dialer.dial()).await.expect("dials");
        assert_eq!(second, FakeChannel(2));

        // And the new one is kept in turn.
        let third = cache.get_or_dial(|| dialer.dial()).await.expect("cached");
        assert_eq!(third, FakeChannel(2));
        assert_eq!(dialer.dials(), 2);
    }

    #[tokio::test]
    async fn the_cache_is_shared_by_everything_that_holds_it() {
        // This is what makes a `lazy` provider and its clones one connection: they hold the
        // same `Arc<ChannelCache>`.
        let (first, dialer) = (Arc::new(ChannelCache::new(None)), Dialer::default());
        let second = Arc::clone(&first);

        first.get_or_dial(|| dialer.dial()).await.expect("dials");
        let seen = second.get_or_dial(|| dialer.dial()).await.expect("cached");
        assert_eq!(seen, FakeChannel(1));
        assert_eq!(dialer.dials(), 1);

        // A failure noticed through one handle is seen through the other.
        second.forget();
        assert!(!first.is_connected());
    }

    #[tokio::test]
    async fn requests_that_start_together_do_not_wait_for_each_others_dial() {
        // Each dial parks until every caller has started one. If the cache made callers wait
        // for the first dial to finish, they would never all get there and this would hang.
        let cache = ChannelCache::new(None);
        let started = tokio::sync::Barrier::new(3);
        let dial = || async {
            started.wait().await;
            Ok::<_, SecretsError>(FakeChannel(0))
        };
        let all = tokio::time::timeout(Duration::from_secs(10), async {
            tokio::join!(
                cache.get_or_dial(dial),
                cache.get_or_dial(dial),
                cache.get_or_dial(dial)
            )
        })
        .await
        .expect("no request waited for another one's dial");
        assert!(all.0.is_ok() && all.1.is_ok() && all.2.is_ok());
        assert!(cache.is_connected());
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
