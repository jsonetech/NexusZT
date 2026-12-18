//! Atelier HTTP surface mounted by the gateway.
//!
//! The gateway is the network/dashboard side of the product, so it is the
//! component that serves the Atelier routers from `atelier-server` over the
//! native adapters of `atelier-adapters`. The invariant and mechanism layers are
//! untouched, and `nexus-sentinel` never links any of this.
//!
//! # Route policy
//!
//! - The public growth collector and tracker are mounted BEFORE the gateway's
//!   Bearer layer: a website beacons events and loads its tracker without a
//!   token. They carry their own exact CORS allowlist, never `*`.
//! - Every other Atelier route is mounted INSIDE that layer.
//! - The gateway authenticates one shared Bearer token and has no principal, so
//!   the growth owner is deployment configuration (`ATELIER_GROWTH_OWNER`,
//!   default [`DEFAULT_OWNER`]), inserted by [`growth_owner_middleware`] after
//!   authentication. It is never derived from a request body or query string.

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::Context as _;
use atelier_adapters::{
    AiProviderConfig, FilesystemResourceCatalog, ProviderAiGateway, ReqwestBrandPageFetcher,
    SqliteFreelancerRepository, SqliteGrowthRepository, SqliteProjectRepository,
};
use atelier_core::ports::{AiGateway, BrandPageFetcher, GrowthOwnerId};
use atelier_server::AtelierState;
use axum::extract::Request;
use axum::middleware::Next;
use axum::response::Response;
use nexus_core::config::ProvidersConfig;

/// Environment variable selecting the growth owner.
pub const OWNER_ENV: &str = "ATELIER_GROWTH_OWNER";
/// Growth owner used when [`OWNER_ENV`] is unset.
pub const DEFAULT_OWNER: &str = "operator";
/// Environment variable overriding the Atelier SQLite database path.
pub const DB_PATH_ENV: &str = "ATELIER_DB_PATH";
/// Environment variable holding the comma-separated public growth origins.
pub const ORIGINS_ENV: &str = "ATELIER_GROWTH_ORIGINS";
/// Environment variable overriding the Atelier AI model id.
pub const AI_MODEL_ENV: &str = "ATELIER_AI_MODEL";
/// Base URL used when the provider configuration has none.
pub const DEFAULT_AI_BASE_URL: &str = "https://integrate.api.nvidia.com/v1";
/// Default asset root of the design-system resource catalog.
///
/// Relative to the working directory, like
/// [`DEFAULT_CONFIG_PATH`](crate::bootstrap::DEFAULT_CONFIG_PATH): the gateway is
/// started from the repository root in development and from its deployment
/// directory in production.
pub const DEFAULT_ASSET_ROOT: &str = "ui/assets/aistudio";

/// AI provider configuration of the Atelier surface.
///
/// Built from the gateway's `[providers]` section, the same source the chat
/// route uses (in the shipped configuration its key expands from
/// `NVIDIA_API_KEY`). The API key is secret: the manual `Debug` redacts it and
/// the key is only handed to the provider client.
#[derive(Clone, PartialEq, Eq)]
pub struct AiProviderSettings {
    api_key: String,
    base_url: String,
    model: Option<String>,
}

impl AiProviderSettings {
    /// Creates the settings with the default model.
    pub fn new(api_key: impl Into<String>, base_url: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            base_url: base_url.into(),
            model: None,
        }
    }

    /// Overrides the model id.
    #[must_use]
    pub fn with_model(mut self, model: impl Into<String>) -> Self {
        self.model = Some(model.into());
        self
    }

    /// Builds the settings from the gateway's provider configuration.
    ///
    /// Returns `None` when no API key is configured, so the gateway still
    /// starts and the AI routes answer `503`. The model comes from
    /// [`AI_MODEL_ENV`] when set.
    pub fn from_providers(providers: &ProvidersConfig) -> Option<Self> {
        let api_key = providers.kimi_api_key.as_deref()?.trim();
        if api_key.is_empty() {
            return None;
        }
        let base_url = providers
            .nvidia_base_url
            .as_deref()
            .map(str::trim)
            .filter(|base| !base.is_empty())
            .unwrap_or(DEFAULT_AI_BASE_URL);
        let model = std::env::var(AI_MODEL_ENV)
            .ok()
            .map(|model| model.trim().to_string())
            .filter(|model| !model.is_empty());
        Some(Self {
            api_key: api_key.to_string(),
            base_url: base_url.to_string(),
            model,
        })
    }
}

impl fmt::Debug for AiProviderSettings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AiProviderSettings")
            .field("api_key", &"<redacted>")
            .field("base_url", &self.base_url)
            .field("model", &self.model)
            .finish()
    }
}

/// Resolved configuration of the Atelier surface.
///
/// Built once at startup from the environment ([`Self::from_env`]) or from
/// explicit values ([`Self::new`]), then opened by [`AtelierRuntime::open`].
#[derive(Debug, Clone)]
pub struct AtelierSettings {
    /// Root directory of the `aistudio` design-system assets.
    pub asset_root: PathBuf,
    /// SQLite database shared by the project library and the growth store.
    pub db_path: PathBuf,
    /// Owner of every authenticated growth request.
    pub owner: GrowthOwnerId,
    /// Exact CORS allowlist of the public growth endpoints.
    pub public_origins: Vec<String>,
    /// AI provider of the compose and brand-extract routes, when configured.
    pub ai: Option<AiProviderSettings>,
}

impl AtelierSettings {
    /// Resolves the settings from the environment.
    ///
    /// - `ATELIER_GROWTH_OWNER` defaults to [`DEFAULT_OWNER`].
    /// - `ATELIER_DB_PATH` defaults to `~/.nexus-zt/atelier/atelier.db`, next to
    ///   the other gateway data under the NEXUS data directory.
    /// - `ATELIER_GROWTH_ORIGINS` is comma-separated and defaults to an empty
    ///   allowlist. Entries are trimmed and empty entries are dropped.
    ///
    /// # Errors
    ///
    /// Returns an error if the home directory cannot be located for the default
    /// database path, or if the configured owner is not a valid
    /// [`GrowthOwnerId`].
    pub fn from_env() -> anyhow::Result<Self> {
        let db_path = match std::env::var_os(DB_PATH_ENV) {
            Some(path) => PathBuf::from(path),
            None => default_db_path()?,
        };
        let owner = std::env::var(OWNER_ENV).unwrap_or_else(|_| DEFAULT_OWNER.to_owned());
        let origins = parse_origins(std::env::var(ORIGINS_ENV).ok().as_deref());
        Self::new(DEFAULT_ASSET_ROOT, db_path, &owner, origins)
    }

    /// Validates explicitly supplied settings.
    ///
    /// # Errors
    ///
    /// Returns an error if `owner` is not a valid [`GrowthOwnerId`]. The asset
    /// root and database are checked by [`AtelierRuntime::open`].
    pub fn new(
        asset_root: impl Into<PathBuf>,
        db_path: impl Into<PathBuf>,
        owner: &str,
        public_origins: Vec<String>,
    ) -> anyhow::Result<Self> {
        let owner = GrowthOwnerId::new(owner)
            .with_context(|| format!("invalid {OWNER_ENV}: the growth owner is rejected"))?;
        Ok(Self {
            asset_root: asset_root.into(),
            db_path: db_path.into(),
            owner,
            public_origins,
            ai: None,
        })
    }

    /// Attaches the AI provider configuration used by the compose and
    /// brand-extract routes.
    ///
    /// Without it those routes still mount and answer `503`; the gateway
    /// itself starts normally.
    #[must_use]
    pub fn with_ai_provider(mut self, ai: AiProviderSettings) -> Self {
        self.ai = Some(ai);
        self
    }
}

/// The Atelier surface as mounted by the gateway.
///
/// Holds the routers' [`AtelierState`] plus the owner every authenticated
/// growth request runs as. Cloning is cheap: both fields are handles.
#[derive(Clone)]
pub struct AtelierRuntime {
    state: AtelierState,
    owner: GrowthOwnerId,
}

impl AtelierRuntime {
    /// Resolves the settings from the environment ([`AtelierSettings::from_env`])
    /// and opens the stores.
    ///
    /// # Errors
    ///
    /// Returns an error if the settings are invalid or a store cannot be
    /// opened; see [`Self::open`].
    pub fn from_env() -> anyhow::Result<Self> {
        Self::open(AtelierSettings::from_env()?)
    }

    /// Opens the resource catalog, the project library, the freelancer
    /// workspace, and the growth store.
    ///
    /// The asset root must be an existing directory, and the database (with its
    /// parent directory) must be creatable. Both failure modes are startup
    /// errors: the gateway refuses to serve a half-configured Atelier surface.
    ///
    /// # Errors
    ///
    /// Returns an error if the asset root is missing or is not a directory, if
    /// the database directory cannot be created, or if the database cannot be
    /// opened by the probe or by one of the repositories.
    pub fn open(settings: AtelierSettings) -> anyhow::Result<Self> {
        ensure_directory(&settings.asset_root, "Atelier asset root")?;
        if let Some(parent) = settings.db_path.parent() {
            fs::create_dir_all(parent).with_context(|| {
                format!(
                    "creating the Atelier database directory {}",
                    parent.display()
                )
            })?;
        }

        // Open the database once so a bad path fails at startup rather than on
        // the first request; each repository then opens its own connection to
        // the same shared file.
        {
            let probe = rusqlite::Connection::open(&settings.db_path).with_context(|| {
                format!(
                    "opening the Atelier database {}",
                    settings.db_path.display()
                )
            })?;
            drop(probe);
        }

        let resources = Arc::new(FilesystemResourceCatalog::new(&settings.asset_root));
        let projects = Arc::new(
            SqliteProjectRepository::open(&settings.db_path).with_context(|| {
                format!(
                    "opening the Atelier project library {}",
                    settings.db_path.display()
                )
            })?,
        );
        let freelancer = Arc::new(
            SqliteFreelancerRepository::open(&settings.db_path).with_context(|| {
                format!(
                    "opening the Atelier freelancer workspace {}",
                    settings.db_path.display()
                )
            })?,
        );
        let growth = Arc::new(
            SqliteGrowthRepository::open(&settings.db_path).with_context(|| {
                format!(
                    "opening the Atelier growth store {}",
                    settings.db_path.display()
                )
            })?,
        );

        let ai = match &settings.ai {
            Some(ai) => Some(build_ai_gateway(ai)?),
            None => None,
        };

        let mut state = AtelierState::new(resources, projects, freelancer)
            .with_growth(growth, settings.public_origins);
        if let Some(ai) = ai {
            state = state.with_ai(ai);
        }
        Ok(Self {
            state,
            owner: settings.owner,
        })
    }

    /// The state shared by the Atelier routers.
    #[must_use]
    pub fn state(&self) -> AtelierState {
        self.state.clone()
    }

    /// The owner inserted into authenticated growth requests.
    #[must_use]
    pub fn owner(&self) -> &GrowthOwnerId {
        &self.owner
    }
}

/// Inserts the configured growth owner into the request extensions.
///
/// Mount it AFTER the gateway's Bearer layer: the gateway has one shared token
/// and no per-request principal, so the owner is configuration, not request
/// input. The growth and AI handlers read it from the extension and never from
/// a body or query string.
pub async fn growth_owner_middleware(
    owner: GrowthOwnerId,
    mut request: Request,
    next: Next,
) -> Response {
    request.extensions_mut().insert(owner);
    next.run(request).await
}

/// Builds the AI gateway: the `nexus-providers` client plus the SSRF-safe
/// brand-page fetcher.
///
/// The synchronous [`AiGateway`] port bridges to the async provider client on
/// the running Tokio runtime, so this must be called from within one (the
/// gateway builds its state inside `#[tokio::main]`).
fn build_ai_gateway(settings: &AiProviderSettings) -> anyhow::Result<Arc<dyn AiGateway>> {
    let handle = tokio::runtime::Handle::try_current()
        .context("the Atelier AI gateway needs a Tokio runtime")?;
    let fetcher: Arc<dyn BrandPageFetcher> = Arc::new(ReqwestBrandPageFetcher::new());
    let mut config = AiProviderConfig::new(settings.api_key.clone(), settings.base_url.clone());
    if let Some(model) = &settings.model {
        config = config.with_model(model.clone());
    }
    Ok(Arc::new(ProviderAiGateway::new(
        config,
        handle,
        Some(fetcher),
    )))
}

/// Default SQLite database of the Atelier stores.
///
/// `~/.nexus-zt/atelier/atelier.db`, under the same NEXUS data directory as the
/// session store and the response cache.
fn default_db_path() -> anyhow::Result<PathBuf> {
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .with_context(|| {
            format!("locating the home directory for the Atelier database (set {DB_PATH_ENV})")
        })?;
    Ok(PathBuf::from(home)
        .join(".nexus-zt")
        .join("atelier")
        .join("atelier.db"))
}

/// Splits a comma-separated origin list, trimming entries and dropping empties.
fn parse_origins(raw: Option<&str>) -> Vec<String> {
    raw.map(|value| {
        value
            .split(',')
            .map(str::trim)
            .filter(|origin| !origin.is_empty())
            .map(str::to_owned)
            .collect()
    })
    .unwrap_or_default()
}

/// Fails unless `path` is an existing directory.
fn ensure_directory(path: &Path, label: &str) -> anyhow::Result<()> {
    let metadata = fs::metadata(path)
        .with_context(|| format!("{label} {} cannot be opened", path.display()))?;
    if !metadata.is_dir() {
        anyhow::bail!("{label} {} is not a directory", path.display());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{to_bytes, Body};
    use axum::extract::Extension;
    use axum::middleware;
    use axum::routing::get;
    use axum::Router;
    use tower::ServiceExt as _;

    #[test]
    fn the_default_db_path_is_under_the_nexus_data_directory() {
        let path = default_db_path().expect("a home directory is set in the test environment");
        assert!(
            path.ends_with(Path::new(".nexus-zt/atelier/atelier.db")),
            "{}",
            path.display()
        );
    }

    #[test]
    fn origins_are_split_trimmed_and_emptied() {
        assert_eq!(parse_origins(None), Vec::<String>::new());
        assert_eq!(parse_origins(Some("")), Vec::<String>::new());
        assert_eq!(
            parse_origins(Some(" https://a.example , ,https://b.example ")),
            vec![
                "https://a.example".to_string(),
                "https://b.example".to_string()
            ]
        );
    }

    #[test]
    fn an_invalid_owner_is_rejected_at_construction() {
        let too_long = "a".repeat(GrowthOwnerId::MAX_LEN + 1);
        for owner in ["", "   ", too_long.as_str()] {
            let err = AtelierSettings::new("assets", "atelier.db", owner, Vec::new())
                .expect_err("owner must be rejected");
            let text = format!("{err:#}");
            assert!(text.contains(OWNER_ENV), "{owner:?}: {text}");
        }
    }

    #[test]
    fn a_valid_owner_is_trimmed() {
        let settings = AtelierSettings::new("assets", "atelier.db", " operator ", Vec::new())
            .expect("valid owner");
        assert_eq!(settings.owner.as_str(), "operator");
    }

    #[test]
    fn a_missing_asset_root_fails_closed() {
        let dir = tempfile::tempdir().expect("temp dir");
        let settings = AtelierSettings::new(
            dir.path().join("missing"),
            dir.path().join("atelier.db"),
            "operator",
            Vec::new(),
        )
        .expect("settings");
        let err = AtelierRuntime::open(settings)
            .err()
            .expect("missing root must fail");
        assert!(format!("{err:#}").contains("Atelier asset root"), "{err:#}");
    }

    #[test]
    fn an_asset_root_that_is_a_file_fails_closed() {
        let dir = tempfile::tempdir().expect("temp dir");
        let file = dir.path().join("aistudio");
        fs::write(&file, b"not a directory").expect("file");
        let settings =
            AtelierSettings::new(&file, dir.path().join("atelier.db"), "operator", Vec::new())
                .expect("settings");
        let err = AtelierRuntime::open(settings)
            .err()
            .expect("file root must fail");
        assert!(format!("{err:#}").contains("is not a directory"), "{err:#}");
    }

    #[test]
    fn the_repository_asset_root_opens() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ui/assets/aistudio");
        let dir = tempfile::tempdir().expect("temp dir");
        let settings =
            AtelierSettings::new(root, dir.path().join("atelier.db"), "operator", Vec::new())
                .expect("settings");
        AtelierRuntime::open(settings).expect("the repository's aistudio root is a directory");
    }

    #[tokio::test]
    async fn the_owner_middleware_inserts_the_configured_owner() {
        async fn echo_owner(Extension(owner): Extension<GrowthOwnerId>) -> String {
            owner.as_str().to_owned()
        }

        let owner = GrowthOwnerId::new("operator").expect("owner");
        let app = Router::new()
            .route("/", get(echo_owner))
            .layer(middleware::from_fn(move |request, next| {
                let owner = owner.clone();
                async move { growth_owner_middleware(owner, request, next).await }
            }));

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), axum::http::StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        assert_eq!(&body[..], b"operator");
    }
}
