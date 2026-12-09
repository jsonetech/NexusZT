//! Shared application state for the gateway.
//!
//! [`AppState`] is cheaply cloneable: the configuration is cloned, while the
//! agent, durable backend, and secret provider are shared behind [`Arc`]. The
//! agent is behind an async mutex because [`NexusAgent::invoke`] takes
//! `&mut self` and the guard must be held across an `.await` in a `Send`
//! handler future.

use std::sync::Arc;

use crate::response_cache::ResponseCache;
use crate::session_queue::SessionQueueManager;
use nexus_agent::{BudgetGuard, NexusAgent};
use nexus_auth::SessionStore;
use nexus_browser::{ChromiumPool, ContextManager};
use nexus_context::{CacheMetrics, FormatArbiter};
use nexus_core::config::Config;
use nexus_desk::{
    CmeClient, CmeConfig, DeskConfig, DeskEngine, FinraClient, FinraConfig, TastytradeClient,
    TastytradeConfig,
};
use nexus_durable::DurableBackend;
use nexus_network::NetworkManager;
use nexus_providers::NvidiaKimiClient;
use nexus_secrets::{CaptureStore, SecretProvider};
use prometheus::Registry;
use tokio::sync::Mutex;

/// Readiness of one subsystem, reported by [`AppState::is_ready`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubsystemState {
    /// The subsystem is present and usable.
    Ready,
    /// The subsystem is present but not fully usable.
    Degraded,
    /// The subsystem is not wired in.
    Absent,
}

impl SubsystemState {
    /// Stable lowercase label for serialization.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ready => "ready",
            Self::Degraded => "degraded",
            Self::Absent => "absent",
        }
    }
}

/// A point-in-time readiness snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Readiness {
    /// Whether the gateway is ready to serve traffic.
    pub ready: bool,
    /// Cryptographic provider state (process-wide rustls provider).
    pub crypto: SubsystemState,
    /// Durable backend state.
    pub durable: SubsystemState,
    /// Secret broker state (optional in the self-hosted profile).
    pub secrets: SubsystemState,
    /// Agent engine state.
    pub agent: SubsystemState,
}

/// Immutable, cloneable state shared by every handler and middleware layer.
#[derive(Clone)]
pub struct AppState {
    /// Loaded gateway configuration.
    pub config: Config,
    /// Secret provider shared by the agent and handlers, if configured.
    pub secrets: Option<Arc<dyn SecretProvider>>,
    /// The agent engine, if configured.
    pub agent: Option<Arc<Mutex<NexusAgent>>>,
    /// The durable backend, if configured.
    pub durable: Option<Arc<dyn DurableBackend>>,
    /// The Kimi/NVIDIA provider client, if configured.
    pub provider: Option<Arc<NvidiaKimiClient>>,
    /// Native Chromium CDP pool, if configured and at least one instance launched.
    pub browser: Option<Arc<ChromiumPool>>,
    /// Per-user browser context manager (always present; tracks context metadata).
    pub contexts: Arc<ContextManager>,
    /// Encrypted on-disk capture store, if a master key source is available.
    pub capture: Option<Arc<CaptureStore>>,
    /// Encrypted SQLite session store, if configured.
    pub auth: Option<Arc<SessionStore>>,
    /// Outbound network / tunnel manager.
    pub network: Arc<NetworkManager>,
    /// Per-user token budget guard.
    pub budget: Arc<BudgetGuard>,
    /// Shared format arbiter (carries persistent TtlCache, AuditLog, and RecentErrorsRing).
    pub arbiter: Arc<FormatArbiter>,
    /// Prometheus metrics registry exposed at `/metrics`.
    pub metrics_registry: Arc<Registry>,
    /// FormatArbiter cache metrics registered into `metrics_registry`.
    pub cache_metrics: Option<Arc<CacheMetrics>>,
    /// Per-session concurrency queue & in-flight coalescer.
    pub session_queue: Arc<SessionQueueManager>,
    /// SQLite-backed exact + semantic response cache.
    pub response_cache: Option<Arc<ResponseCache>>,
    /// Pure-Rust autonomous trading & fundamental intelligence core.
    pub desk: Arc<DeskEngine>,
    /// Optional first-class tastytrade OAuth2 client (loaded from env vars).
    pub tastytrade: Option<Arc<TastytradeClient>>,
    /// Optional FINRA Developer API client (loaded from env vars).
    pub finra: Option<Arc<FinraClient>>,
    /// Optional CME Group REST API client (loaded from env vars).
    pub cme: Option<Arc<CmeClient>>,
}

impl std::fmt::Debug for AppState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppState")
            .field("config", &self.config)
            .field("secrets", &self.secrets.is_some())
            .field("agent", &self.agent.is_some())
            .field("durable", &self.durable.is_some())
            .field("provider", &self.provider.is_some())
            .field("browser", &self.browser.as_ref().map(|p| p.len()))
            .field("contexts", &self.contexts.max_per_user())
            .field("capture", &self.capture.as_ref().map(|c| c.path()))
            .finish()
    }
}

impl AppState {
    /// Create the shared state from a loaded configuration.
    ///
    /// The agent, durable backend, and secret provider start absent; attach them
    /// with the `with_*` builders. A state built this way reports not-ready.
    #[must_use]
    pub fn new(config: Config) -> Self {
        let contexts = Arc::new(ContextManager::new(
            config.browser.max_contexts_per_user,
            config.browser.ephemeral,
        ));
        let network = Arc::new(NetworkManager::from_config(&config.network).unwrap_or_default());
        let metrics_registry = Arc::new(Registry::new());
        let cache_metrics = CacheMetrics::new(&metrics_registry).ok().map(Arc::new);
        let session_queue = Arc::new(SessionQueueManager::new(
            config.routing.max_in_flight_per_session,
            config.routing.coalesce_in_flight,
        ));
        let desk = Arc::new(
            DeskEngine::open_in_memory(DeskConfig::default())
                .expect("in-memory DeskEngine initialization"),
        );
        let tastytrade = TastytradeConfig::from_env()
            .ok()
            .and_then(|cfg| TastytradeClient::new(cfg).ok())
            .map(Arc::new);
        let finra = FinraConfig::from_env()
            .ok()
            .and_then(|cfg| FinraClient::new(cfg).ok())
            .map(Arc::new);
        let cme = CmeConfig::from_env()
            .ok()
            .and_then(|cfg| CmeClient::new(cfg).ok())
            .map(Arc::new);
        Self {
            config,
            secrets: None,
            agent: None,
            durable: None,
            provider: None,
            browser: None,
            contexts,
            capture: None,
            auth: None,
            network,
            budget: Arc::new(BudgetGuard::new(1_000_000)),
            arbiter: Arc::new(FormatArbiter::default()),
            metrics_registry,
            cache_metrics,
            session_queue,
            response_cache: None,
            desk,
            tastytrade,
            finra,
            cme,
        }
    }

    /// Attach the encrypted SQLite session store.
    #[must_use]
    pub fn with_auth(mut self, auth: Arc<SessionStore>) -> Self {
        self.auth = Some(auth);
        self
    }

    /// Attach the SQLite response cache.
    #[must_use]
    pub fn with_response_cache(mut self, response_cache: Arc<ResponseCache>) -> Self {
        self.response_cache = Some(response_cache);
        self
    }

    /// Attach a custom network manager.
    #[must_use]
    pub fn with_network(mut self, network: Arc<NetworkManager>) -> Self {
        self.network = network;
        self
    }

    /// Attach the secret provider.
    #[must_use]
    pub fn with_secrets(mut self, secrets: Arc<dyn SecretProvider>) -> Self {
        self.secrets = Some(secrets);
        self
    }

    /// Attach the agent engine.
    #[must_use]
    pub fn with_agent(mut self, agent: Arc<Mutex<NexusAgent>>) -> Self {
        self.agent = Some(agent);
        self
    }

    /// Attach the durable backend.
    #[must_use]
    pub fn with_durable(mut self, durable: Arc<dyn DurableBackend>) -> Self {
        self.durable = Some(durable);
        self
    }

    /// Attach the Kimi/NVIDIA provider client.
    #[must_use]
    pub fn with_provider(mut self, provider: Arc<NvidiaKimiClient>) -> Self {
        self.provider = Some(provider);
        self
    }

    /// Attach the native Chromium CDP pool.
    #[must_use]
    pub fn with_browser(mut self, browser: Arc<ChromiumPool>) -> Self {
        self.browser = Some(browser);
        self
    }

    /// Attach the encrypted capture store.
    #[must_use]
    pub fn with_capture(mut self, capture: Arc<CaptureStore>) -> Self {
        self.capture = Some(capture);
        self
    }

    /// Compute a real readiness snapshot.
    ///
    /// Readiness requires the process-wide crypto provider to be installed and
    /// the durable backend to be present. The secret broker and agent are
    /// reported but not required: the broker is optional in the self-hosted
    /// profile, and a missing agent degrades chat (typed 5xx) rather than making
    /// the whole gateway unready. This method never panics when a subsystem is
    /// absent.
    #[must_use]
    pub fn is_ready(&self) -> Readiness {
        let crypto = if rustls::crypto::CryptoProvider::get_default().is_some() {
            SubsystemState::Ready
        } else {
            SubsystemState::Absent
        };
        let durable = if self.durable.is_some() {
            SubsystemState::Ready
        } else {
            SubsystemState::Absent
        };
        let secrets = if self.secrets.is_some() {
            SubsystemState::Ready
        } else {
            SubsystemState::Absent
        };
        let agent = if self.agent.is_some() {
            SubsystemState::Ready
        } else {
            SubsystemState::Absent
        };

        let ready = crypto == SubsystemState::Ready && durable == SubsystemState::Ready;
        Readiness {
            ready,
            crypto,
            durable,
            secrets,
            agent,
        }
    }
}
