//! Shared application state for the gateway.
//!
//! [`AppState`] is cheaply cloneable: the configuration is cloned, while the
//! agent, durable backend, and secret provider are shared behind [`Arc`]. The
//! agent is behind an async mutex because [`NexusAgent::invoke`] takes
//! `&mut self` and the guard must be held across an `.await` in a `Send`
//! handler future.

use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use crate::anchor::double_signer::DoubleSigner;
use crate::authn::store::AuthStore;
use crate::rate_limit::VerifyRateLimiter;
use crate::response_cache::ResponseCache;
use crate::session_queue::SessionQueueManager;
use crate::tenant_policy::TenantPolicyEngine;
use nexus_acp::spi::Anchor;
use nexus_agent::{BudgetGuard, NexusAgent};
use nexus_auth::SessionStore;
use nexus_context::{CacheMetrics, FormatArbiter};
use nexus_core::config::{AgentConfig, Config};
use nexus_durable::DurableBackend;
use nexus_network::NetworkManager;
use nexus_providers::NvidiaKimiClient;
use nexus_secrets::SecretProvider;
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
    /// The agent engine template, if configured.
    ///
    /// Callers obtain per-session agents through [`session_agents`](Self::session_agents),
    /// which clones the template configuration for each `user_id`. This removes
    /// the global `Arc<Mutex<NexusAgent>>` bottleneck: each session has its own
    /// agent instance with its own receipt chain.
    pub agent: Option<Arc<NexusAgent>>,

    /// Configuration used to build per-session agents on demand.
    pub agent_cfg: Option<AgentConfig>,
    /// Model id used to build per-session agents on demand.
    pub agent_model_id: Option<String>,
    /// Secret provider used to build per-session agents on demand.
    pub agent_secrets: Option<Arc<dyn SecretProvider>>,

    /// Per-session agent instances, keyed by `user_id`.
    ///
    /// When `agent` is `Some`, this map is populated lazily: the first request
    /// from a `user_id` builds a fresh `NexusAgent` from the stored template
    /// configuration and caches it here. Subsequent requests reuse it.
    pub session_agents: Arc<Mutex<HashMap<String, Arc<NexusAgent>>>>,
    /// The durable backend, if configured.
    pub durable: Option<Arc<dyn DurableBackend>>,
    /// The Kimi/NVIDIA provider client, if configured.
    pub provider: Option<Arc<NvidiaKimiClient>>,
    /// Encrypted SQLite session store, if configured.
    pub auth: Option<Arc<SessionStore>>,
    /// Multi-tenant authentication store (tenants, users, sessions), if it
    /// could be opened. Held behind a mutex because a SQLite connection is
    /// `Send` but not `Sync`.
    pub authn: Option<Arc<Mutex<AuthStore>>>,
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
    /// Per-client-address rate limit of the public verifier (`POST /v1/verify`).
    pub verify_limiter: Arc<VerifyRateLimiter>,
    /// Per-tenant rate limit of the batch seal (`POST /v1/records/batch`).
    pub batch_limiter: Arc<VerifyRateLimiter>,
    /// Optional TSA anchor for external checkpoint anchoring (RFC 3161).
    /// When `None`, checkpoints are published locally only (no TSA).
    pub tsa_anchor: Option<Arc<dyn Anchor>>,
    /// Most recent `POST /v1/anchor` outcome for UI status inspection.
    pub last_anchor: Arc<RwLock<Option<AnchorStatusSnapshot>>>,
    /// Optional double-signer for checkpoint post-quantum migration.
    /// When `Some`, checkpoints are signed with both Ed25519 and ML-DSA-65.
    pub double_signer: Option<Arc<DoubleSigner>>,
    /// Per-tenant verification policies loaded from `<state_dir>/tenants/`.
    /// `None` until `bootstrap` loads them at start-up.
    pub tenant_policy_engine: Option<Arc<TenantPolicyEngine>>,
    /// Compliance maps: regulation ID -> set of trusted receipt kinds.
    pub compliance_maps: Vec<nexus_acp::receipt::ComplianceMap>,
    /// Active-Passive HA leadership state served by `GET /readyz`.
    pub ha_status: Arc<RwLock<crate::ha::HaStatus>>,
    /// Optional PostgreSQL connection pool enabled under `--features postgres`
    /// when `[ha].mode = "active_passive_postgres"`.
    #[cfg(feature = "postgres")]
    pub pg_pool: Option<deadpool_postgres::Pool>,
}

impl std::fmt::Debug for AppState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppState")
            .field("config", &self.config)
            .field("secrets", &self.secrets.is_some())
            .field("agent", &self.agent.is_some())
            .field("durable", &self.durable.is_some())
            .field("provider", &self.provider.is_some())
            .finish()
    }
}

/// Snapshot of the most recent manual TSA anchoring attempt.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnchorStatusSnapshot {
    /// Whether the TSA anchor succeeded and verified.
    pub ok: bool,
    /// Unix timestamp in seconds when the anchor was attempted.
    pub anchored_at: u64,
    /// Tree size covered by the checkpoint.
    pub tree_size: Option<u64>,
    /// Hex-encoded Merkle root of the checkpoint.
    pub root_hex: Option<String>,
    /// Hex-encoded DER RFC 3161 timestamp token when verified.
    pub tsa_token_hex: Option<String>,
    /// Error detail when the attempt failed closed.
    pub error: Option<String>,
}

impl AppState {
    /// Create the shared state from a loaded configuration.
    ///
    /// The agent, durable backend, and secret provider start absent; attach them
    /// with the `with_*` builders. A state built this way reports not-ready.
    #[must_use]
    pub fn new(config: Config) -> Self {
        // `bootstrap::build_state` validates this section and refuses to start with a bad one;
        // a state built directly (tests, embedding) gets no transports, and says why.
        let network = Arc::new(NetworkManager::from_config(&config.network).unwrap_or_else(
            |err| {
                tracing::error!(error = %err, "ignoring an invalid [network] configuration");
                NetworkManager::default()
            },
        ));
        let metrics_registry = Arc::new(Registry::new());
        // Expose the anchor health counter; a failed registration only loses a metric.
        if let Err(err) = crate::anchor::anchor_pending_counter(&metrics_registry) {
            tracing::warn!(error = %err, "could not register the anchor metrics");
        }
        // Expose the four P1 invariant counters (sealer latch, canonical hash,
        // crypto panic, gap receipts). A failed registration only loses metrics.
        if let Err(err) = nx_monitoring::Counters::register(&metrics_registry) {
            tracing::warn!(error = %err, "could not register the P1 monitoring counters");
        }
        let cache_metrics = CacheMetrics::new(&metrics_registry).ok().map(Arc::new);
        let session_queue = Arc::new(SessionQueueManager::new(
            config.routing.max_in_flight_per_session,
            config.routing.coalesce_in_flight,
        ));
        let budget = Arc::new(BudgetGuard::from_config(&config.budget));
        let compliance_maps = config.gateway.compliance_maps.clone();
        let ha_status = Arc::new(RwLock::new(crate::ha::HaStatus::initial(
            config.ha.as_ref(),
        )));
        let authn = open_authn_store(&config);
        let persisted_anchor = nexus_acp::hub::try_default_state_dir()
            .ok()
            .and_then(|dir| {
                crate::ops_store::OpsStore::open(&crate::ops_store::ops_store_path(&dir)).ok()
            })
            .and_then(|store| {
                let pending = store.load_anchor_pending().unwrap_or(0);
                if pending > 0 {
                    crate::anchor::seed_anchor_pending_base(pending);
                }
                store.load_anchor_status().ok().flatten()
            });
        Self {
            config,
            secrets: None,
            agent: None,
            agent_cfg: None,
            agent_model_id: None,
            agent_secrets: None,
            session_agents: Arc::new(Mutex::new(HashMap::new())),
            durable: None,
            provider: None,
            auth: None,
            authn,
            network,
            budget,
            arbiter: Arc::new(FormatArbiter::default()),
            metrics_registry,
            cache_metrics,
            session_queue,
            response_cache: None,
            verify_limiter: Arc::new(VerifyRateLimiter::default()),
            batch_limiter: Arc::new(VerifyRateLimiter::for_batches()),
            tsa_anchor: None,
            last_anchor: Arc::new(RwLock::new(persisted_anchor)),
            double_signer: None,
            tenant_policy_engine: None,
            compliance_maps,
            ha_status,
            #[cfg(feature = "postgres")]
            pg_pool: None,
        }
    }

    /// Attach the PostgreSQL connection pool used by HA-aware stores.
    #[cfg(feature = "postgres")]
    #[must_use]
    pub fn with_pg_pool(mut self, pool: deadpool_postgres::Pool) -> Self {
        self.pg_pool = Some(pool);
        self
    }

    /// Replace the batch-seal limiter (tests choose a small window; a
    /// deployment keeps the documented policy).
    #[must_use]
    pub fn with_batch_limiter(mut self, limiter: Arc<VerifyRateLimiter>) -> Self {
        self.batch_limiter = limiter;
        self
    }

    /// Attach the TSA anchor for external checkpoint anchoring.
    ///
    /// When set, checkpoints are published to the configured RFC 3161 TSA
    /// and fail closed if no valid token is granted.
    #[must_use]
    pub fn with_tsa_anchor(mut self, anchor: Arc<dyn Anchor>) -> Self {
        self.tsa_anchor = Some(anchor);
        self
    }

    /// Attach the double-signer for checkpoint post-quantum migration.
    ///
    /// When set, checkpoints are signed with both Ed25519 and ML-DSA-65,
    /// enabling verifiers to demand either algorithm through `VerifyPolicy`.
    #[must_use]
    pub fn with_double_signer(mut self, signer: Arc<DoubleSigner>) -> Self {
        self.double_signer = Some(signer);
        self
    }

    /// Attach the tenant policy engine loaded from `<state_dir>/tenants/`.
    #[must_use]
    pub fn with_tenant_policy_engine(mut self, engine: Arc<TenantPolicyEngine>) -> Self {
        self.tenant_policy_engine = Some(engine);
        self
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
    ///
    /// Stores the template agent and the parameters needed to build
    /// per-session agents on demand.
    #[must_use]
    pub fn with_agent(
        mut self,
        agent: Arc<NexusAgent>,
        cfg: AgentConfig,
        model_id: String,
        secrets: Arc<dyn SecretProvider>,
    ) -> Self {
        self.agent = Some(agent);
        self.agent_cfg = Some(cfg);
        self.agent_model_id = Some(model_id);
        self.agent_secrets = Some(secrets);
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

    /// Obtain the per-session agent for `user_id`, building it on first use.
    ///
    /// Returns `None` if no agent template was configured. Each `user_id` gets
    /// its own `NexusAgent` instance, so concurrent requests from different
    /// users never contend on a single lock.
    pub async fn agent_for_session(&self, user_id: &str) -> Option<Arc<NexusAgent>> {
        // Fast path: check if a session agent already exists.
        {
            let map = self.session_agents.lock().await;
            if let Some(agent) = map.get(user_id) {
                return Some(Arc::clone(agent));
            }
        }

        // Slow path: build a new agent from the template configuration.
        let (cfg, model_id, secrets) =
            match (&self.agent_cfg, &self.agent_model_id, &self.agent_secrets) {
                (Some(cfg), Some(model_id), Some(secrets)) => {
                    (cfg.clone(), model_id.clone(), Arc::clone(secrets))
                }
                _ => return None,
            };

        let agent = NexusAgent::new(&cfg, secrets, model_id.clone()).ok()?;
        let agent = Arc::new(agent);

        // Insert into the map, racing safely with concurrent callers.
        let mut map = self.session_agents.lock().await;
        if let Some(existing) = map.get(user_id) {
            return Some(Arc::clone(existing));
        }
        map.insert(user_id.to_owned(), Arc::clone(&agent));
        Some(agent)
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

/// Opens the multi-tenant authentication database.
///
/// The path is `[authn] database` when configured, else
/// [`AuthStore::default_path`]. A failure is only a warning: the gateway keeps
/// booting and the authentication routes answer 503, the same way a missing
/// session store or response cache degrades instead of blocking startup.
fn open_authn_store(config: &Config) -> Option<Arc<Mutex<AuthStore>>> {
    let path = match config
        .authn
        .as_ref()
        .and_then(|authn| authn.database.clone())
    {
        Some(path) => path,
        None => match nexus_acp::hub::try_default_state_dir() {
            // `default_path` is the documented location; resolving the state
            // directory first keeps its panic unreachable.
            Ok(_) => AuthStore::default_path(),
            Err(err) => {
                tracing::warn!(error = %err, "authentication store unavailable");
                return None;
            }
        },
    };

    match AuthStore::open(&path) {
        Ok(store) => Some(Arc::new(Mutex::new(store))),
        Err(err) => {
            tracing::warn!(
                error = %err,
                path = %path.display(),
                "authentication store unavailable; the auth routes answer 503"
            );
            None
        }
    }
}
