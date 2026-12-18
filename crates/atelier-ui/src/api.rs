//! HTTP API client port of the workspace views.
//!
//! The views never call `fetch` themselves: they read and write through
//! [`ApiClient`], which has two adapters:
//!
//! - [`fetch::FetchApiClient`] (feature `hydrate`) performs real requests with
//!   `web-sys`, sends the bearer token of the [`Config`] context, and caches
//!   responses in memory. The trait is synchronous while `fetch` is not, so a
//!   read returns [`ApiError::Pending`] on the first call, starts the request,
//!   and re-renders the reading view when the cached response arrives; a write
//!   reports only that the request was dispatched.
//! - [`MockApiClient`] (feature `ssr`) is the in-memory double used by server
//!   rendering and tests. It never invents records: every collection starts
//!   empty and a view shows its explicit empty state until data is seeded.
//!
//! Errors crossing this boundary are reduced to [`ApiError`]: raw server
//! bodies, status text, and transport diagnostics never reach the UI.

use std::collections::HashMap;
use std::sync::Arc;

use atelier_core::model::freelancer::{CalendarEventItem, ClientContact, HabitItem, KanbanTask};
use atelier_core::model::growth::{GrowthRange, GrowthReportSummary, GrowthTrafficQuality};
use atelier_core::model::studio::{BrandKitDna, SavedStudioProject};
use atelier_core::ports::{CollectedEvent, Favorites, GrowthEventInput, GrowthSite};
use leptos::prelude::*;

#[cfg(feature = "ssr")]
use std::sync::{Mutex, MutexGuard};

/// Path of the saved-project collection.
pub const PROJECTS_PATH: &str = "/api/atelier/projects";
/// Path of the brand DNA document.
pub const BRAND_DNA_PATH: &str = "/api/atelier/brand-dna";
/// Path of the favorite product and style identifiers.
pub const FAVORITES_PATH: &str = "/api/atelier/favorites";
/// Path of the library backup document.
pub const BACKUP_PATH: &str = "/api/atelier/library/backup";
/// Path of the library backup import.
pub const IMPORT_PATH: &str = "/api/atelier/library/import";
/// Path of the CRM client collection.
pub const CLIENTS_PATH: &str = "/api/atelier/freelancer/clients";
/// Path of the kanban task collection.
pub const TASKS_PATH: &str = "/api/atelier/freelancer/tasks";
/// Path of the habit collection.
pub const HABITS_PATH: &str = "/api/atelier/freelancer/habits";
/// Path of the calendar event collection.
pub const CALENDAR_PATH: &str = "/api/atelier/freelancer/calendar";
/// Path of the owner-scoped growth site collection.
pub const SITES_PATH: &str = "/api/growth/sites";
/// Path of the owner-scoped growth report.
pub const REPORT_PATH: &str = "/api/growth/report";
/// Path of the owner-scoped growth event collection.
pub const EVENTS_PATH: &str = "/api/growth/events";
/// Path of the public growth collector.
pub const COLLECT_PATH: &str = "/api/growth/collect";
/// Path of the public growth tracker script.
pub const TRACKER_PATH: &str = "/api/growth/tracker.js";
/// Local-storage key the browser entry point reads the bearer token from.
pub const API_TOKEN_STORAGE_KEY: &str = "atelier.api-token";

/// Where the browser or desktop host points the API client.
///
/// The token is supplied by the host, never compiled in: the browser entry
/// point reads it from [`API_TOKEN_STORAGE_KEY`], and the Tauri shell can
/// provide its own value through [`provide_config`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Config {
    api_base: String,
    bearer_token: String,
}

impl Config {
    /// Creates a configuration from a base URL and a bearer token.
    pub fn new(api_base: impl Into<String>, bearer_token: impl Into<String>) -> Self {
        Self {
            api_base: api_base.into(),
            bearer_token: bearer_token.into(),
        }
    }

    /// Base URL prefixed to every relative request path.
    pub fn api_base(&self) -> &str {
        &self.api_base
    }

    /// Bearer token sent with every request, empty when the host has none.
    pub fn bearer_token(&self) -> &str {
        &self.bearer_token
    }

    /// Joins `path` to the base URL.
    ///
    /// An empty base keeps the path relative, which is what a same-origin
    /// browser build wants; the path always starts with `/`.
    pub fn endpoint(&self, path: &str) -> String {
        let path = if path.starts_with('/') {
            path.to_string()
        } else {
            format!("/{path}")
        };
        let base = self.api_base.trim_end_matches('/');
        if base.is_empty() {
            path
        } else {
            format!("{base}{path}")
        }
    }

    /// `Authorization` header value, or `None` when no token is configured.
    pub fn authorization(&self) -> Option<String> {
        if self.bearer_token.is_empty() {
            None
        } else {
            Some(format!("Bearer {}", self.bearer_token))
        }
    }
}

#[cfg(feature = "hydrate")]
impl Config {
    /// Reads the configuration of the hosting page.
    ///
    /// The API base is the page origin (requests stay same-origin) and the
    /// token comes from [`API_TOKEN_STORAGE_KEY`] in `localStorage`. A page
    /// without a window, a storage that throws, or a missing key yields an
    /// empty piece instead of a panic, so the caller can still render.
    pub fn from_window() -> Self {
        let Some(window) = web_sys::window() else {
            return Self::default();
        };
        let api_base = window.location().origin().unwrap_or_default();
        let bearer_token = window
            .local_storage()
            .ok()
            .flatten()
            .and_then(|storage| storage.get_item(API_TOKEN_STORAGE_KEY).ok().flatten())
            .unwrap_or_default();
        Self {
            api_base,
            bearer_token,
        }
    }
}

/// Provides the host configuration to the component tree.
pub fn provide_config(config: Config) {
    provide_context(config);
}

/// Reads the host configuration, if one was provided.
pub fn use_config() -> Option<Config> {
    use_context::<Config>()
}

/// Failure of one API call, already reduced to a UI-safe category.
///
/// The variants deliberately carry no server body, path, or status text. The
/// display message is what the views show to the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiError {
    /// The workspace service could not be reached.
    Transport,
    /// The workspace service answered with a non-success status.
    Status,
    /// The response body was not the expected JSON.
    Parse,
    /// The response has not arrived yet.
    Pending,
    /// The requested item does not exist.
    NotFound,
}

impl ApiError {
    /// Short message safe to show in the UI.
    pub fn user_message(self) -> &'static str {
        match self {
            Self::Transport => "The workspace service is unreachable.",
            Self::Status => "The workspace service returned an error.",
            Self::Parse => "The workspace response could not be read.",
            Self::Pending => "The request is still in flight.",
            Self::NotFound => "The requested item was not found.",
        }
    }

    /// Whether the call only has to be retried once its response arrives.
    pub fn is_pending(self) -> bool {
        matches!(self, Self::Pending)
    }
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.user_message())
    }
}

/// In-memory response cache keyed by request path.
///
/// The cache stores raw response bodies as `Result`, so a failure is cached
/// too and is retried only after the entry is invalidated by a write.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ApiCache {
    entries: HashMap<String, Result<String, ApiError>>,
}

impl ApiCache {
    /// Returns the cached outcome of `key`, if any.
    pub fn get(&self, key: &str) -> Option<Result<String, ApiError>> {
        self.entries.get(key).cloned()
    }

    /// Stores the outcome of `key`.
    pub fn store(&mut self, key: &str, result: Result<String, ApiError>) {
        self.entries.insert(key.to_string(), result);
    }

    /// Drops one entry, returning whether it was present.
    pub fn invalidate(&mut self, key: &str) -> bool {
        self.entries.remove(key).is_some()
    }

    /// Drops every entry whose key starts with `prefix`, returning how many.
    pub fn invalidate_prefix(&mut self, prefix: &str) -> usize {
        let before = self.entries.len();
        self.entries.retain(|key, _| !key.starts_with(prefix));
        before - self.entries.len()
    }

    /// Number of cached entries.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the cache is empty.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Read and write operations the workspace views need from their host.
///
/// Every method is synchronous and `Send + Sync`, like the `atelier-core`
/// ports: an adapter decides how to schedule the real I/O. A browser adapter
/// reports [`ApiError::Pending`] while its request is in flight.
pub trait ApiClient: Send + Sync {
    // ── Studio library ────────────────────────────────────────────────
    /// Lists the saved projects.
    fn list_projects(&self) -> Result<Vec<SavedStudioProject>, ApiError>;
    /// Inserts or updates one project.
    fn save_project(&self, project: SavedStudioProject) -> Result<SavedStudioProject, ApiError>;
    /// Deletes one project by identifier.
    fn delete_project(&self, project_id: &str) -> Result<(), ApiError>;
    /// Loads the active brand DNA.
    fn brand_dna(&self) -> Result<BrandKitDna, ApiError>;
    /// Stores the active brand DNA.
    fn save_brand_dna(&self, brand_dna: BrandKitDna) -> Result<(), ApiError>;
    /// Loads the favorite product and style identifiers.
    fn favorites(&self) -> Result<Favorites, ApiError>;
    /// Stores the favorite product and style identifiers.
    fn save_favorites(&self, favorites: Favorites) -> Result<(), ApiError>;
    /// Serializes the library as a backup document.
    fn backup(&self) -> Result<String, ApiError>;
    /// Restores a backup document produced by [`Self::backup`].
    fn import_backup(&self, raw_json: &str) -> Result<(), ApiError>;

    // ── Freelancer workspace ─────────────────────────────────────────
    /// Loads the CRM clients.
    fn clients(&self) -> Result<Vec<ClientContact>, ApiError>;
    /// Stores the CRM clients.
    fn save_clients(&self, clients: Vec<ClientContact>) -> Result<(), ApiError>;
    /// Loads the kanban tasks.
    fn tasks(&self) -> Result<Vec<KanbanTask>, ApiError>;
    /// Stores the kanban tasks.
    fn save_tasks(&self, tasks: Vec<KanbanTask>) -> Result<(), ApiError>;
    /// Loads the habits.
    fn habits(&self) -> Result<Vec<HabitItem>, ApiError>;
    /// Stores the habits.
    fn save_habits(&self, habits: Vec<HabitItem>) -> Result<(), ApiError>;
    /// Loads the calendar events.
    fn calendar(&self) -> Result<Vec<CalendarEventItem>, ApiError>;
    /// Stores the calendar events.
    fn save_calendar(&self, events: Vec<CalendarEventItem>) -> Result<(), ApiError>;

    // ── Growth ───────────────────────────────────────────────────────
    /// Lists the growth sites of the authenticated owner.
    fn growth_sites(&self) -> Result<Vec<GrowthSite>, ApiError>;
    /// Registers a growth site for the authenticated owner.
    fn register_growth_site(&self, site_id: &str, label: &str) -> Result<(), ApiError>;
    /// Deletes one growth site and its stored events.
    fn delete_growth_site(&self, site_id: &str) -> Result<(), ApiError>;
    /// Aggregates the report of one site for a range and quality filter.
    fn growth_report(
        &self,
        site_id: &str,
        range: GrowthRange,
        quality: GrowthTrafficQuality,
    ) -> Result<GrowthReportSummary, ApiError>;
    /// Sends one event to the public collector.
    fn collect_growth_event(&self, event: GrowthEventInput) -> Result<CollectedEvent, ApiError>;
    /// Returns the tracker script of one site.
    fn growth_tracker(&self, site_id: &str) -> Result<String, ApiError>;
    /// Deletes every stored event of one site.
    fn clear_growth_events(&self, site_id: &str) -> Result<(), ApiError>;
}

/// Shared handle stored in Leptos context.
pub type SharedApiClient = Arc<dyn ApiClient>;

/// Provides an API client to the component tree.
pub fn provide_api_client(client: SharedApiClient) {
    provide_context(client);
}

/// Reads the API client from context.
///
/// # Panics
///
/// Panics when no [`ApiClient`] was provided, which is a wiring bug.
pub fn use_api_client() -> SharedApiClient {
    expect_context::<SharedApiClient>()
}

/// Builds the API client of the current render mode.
///
/// The browser build reads the [`Config`] context and dispatches real
/// requests; the server build starts with the empty [`MockApiClient`] so every
/// view renders its explicit empty state until a host injects real data or a
/// server-side adapter.
///
/// The browser variant creates a reactive signal, so it must run under a
/// Leptos owner (a component or a mounted closure).
pub fn default_api_client() -> SharedApiClient {
    #[cfg(feature = "hydrate")]
    {
        Arc::new(fetch::FetchApiClient::new(use_config().unwrap_or_default()))
    }
    #[cfg(feature = "ssr")]
    {
        Arc::new(MockApiClient::default())
    }
}

// ── Mock adapter ─────────────────────────────────────────────────────

/// In-memory [`ApiClient`] used by server rendering and tests.
///
/// Reads return exactly what was seeded or written before; nothing is
/// invented. Registering a site, collecting an event, and reporting reuse the
/// `atelier-core` growth helpers, so the mock behaves like the server for
/// those flows. The backup import keeps the imported document as the next
/// backup instead of rehydrating the seeded collections.
#[cfg(feature = "ssr")]
#[derive(Default)]
pub struct MockApiClient {
    state: Mutex<MockState>,
}

#[cfg(feature = "ssr")]
impl MockApiClient {
    /// Creates an empty client.
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> MutexGuard<'_, MockState> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Seeds one saved project.
    pub fn with_project(self, project: SavedStudioProject) -> Self {
        self.lock().projects.push(project);
        self
    }

    /// Seeds the brand DNA.
    pub fn with_brand_dna(self, brand_dna: BrandKitDna) -> Self {
        self.lock().brand_dna = Some(brand_dna);
        self
    }

    /// Seeds the favorites.
    pub fn with_favorites(self, favorites: Favorites) -> Self {
        self.lock().favorites = favorites;
        self
    }

    /// Seeds the backup document returned by [`ApiClient::backup`].
    pub fn with_backup(self, backup: impl Into<String>) -> Self {
        self.lock().backup = Some(backup.into());
        self
    }

    /// Seeds the CRM clients.
    pub fn with_clients(self, clients: Vec<ClientContact>) -> Self {
        self.lock().clients = clients;
        self
    }

    /// Seeds the kanban tasks.
    pub fn with_tasks(self, tasks: Vec<KanbanTask>) -> Self {
        self.lock().tasks = tasks;
        self
    }

    /// Seeds the habits.
    pub fn with_habits(self, habits: Vec<HabitItem>) -> Self {
        self.lock().habits = habits;
        self
    }

    /// Seeds the calendar events.
    pub fn with_calendar(self, events: Vec<CalendarEventItem>) -> Self {
        self.lock().calendar = events;
        self
    }

    /// Seeds one growth site.
    pub fn with_site(self, site: GrowthSite) -> Self {
        self.lock().sites.push(site);
        self
    }

    /// Seeds one aggregated growth report.
    pub fn with_report(self, report: GrowthReportSummary) -> Self {
        let key = (report.site_id.clone(), report.range, report.quality);
        self.lock().reports.insert(key, report);
        self
    }

    /// Makes `operation` fail with `error`.
    ///
    /// Operation names are the trait method names, for example `clients` or
    /// `growth_report`.
    pub fn with_failure(self, operation: &str, error: ApiError) -> Self {
        self.lock().failures.insert(operation.to_string(), error);
        self
    }

    /// Operations called so far, in order.
    pub fn calls(&self) -> Vec<String> {
        self.lock().calls.clone()
    }
}

#[cfg(feature = "ssr")]
#[derive(Default)]
struct MockState {
    projects: Vec<SavedStudioProject>,
    brand_dna: Option<BrandKitDna>,
    favorites: Favorites,
    backup: Option<String>,
    clients: Vec<ClientContact>,
    tasks: Vec<KanbanTask>,
    habits: Vec<HabitItem>,
    calendar: Vec<CalendarEventItem>,
    sites: Vec<GrowthSite>,
    reports: HashMap<(String, GrowthRange, GrowthTrafficQuality), GrowthReportSummary>,
    events: Vec<atelier_core::model::growth::GrowthEventRecord>,
    next_id: u64,
    calls: Vec<String>,
    failures: HashMap<String, ApiError>,
}

#[cfg(feature = "ssr")]
impl MockState {
    fn enter(&mut self, operation: &str) -> Result<(), ApiError> {
        self.calls.push(operation.to_string());
        match self.failures.get(operation).copied() {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }
}

#[cfg(feature = "ssr")]
impl ApiClient for MockApiClient {
    fn list_projects(&self) -> Result<Vec<SavedStudioProject>, ApiError> {
        let mut state = self.lock();
        state.enter("list_projects")?;
        Ok(state.projects.clone())
    }

    fn save_project(&self, project: SavedStudioProject) -> Result<SavedStudioProject, ApiError> {
        let mut state = self.lock();
        state.enter("save_project")?;
        match state
            .projects
            .iter_mut()
            .find(|existing| existing.id == project.id)
        {
            Some(existing) => *existing = project.clone(),
            None => state.projects.push(project.clone()),
        }
        Ok(project)
    }

    fn delete_project(&self, project_id: &str) -> Result<(), ApiError> {
        let mut state = self.lock();
        state.enter("delete_project")?;
        let before = state.projects.len();
        state.projects.retain(|project| project.id != project_id);
        if state.projects.len() == before {
            return Err(ApiError::NotFound);
        }
        Ok(())
    }

    fn brand_dna(&self) -> Result<BrandKitDna, ApiError> {
        let mut state = self.lock();
        state.enter("brand_dna")?;
        state.brand_dna.clone().ok_or(ApiError::NotFound)
    }

    fn save_brand_dna(&self, brand_dna: BrandKitDna) -> Result<(), ApiError> {
        let mut state = self.lock();
        state.enter("save_brand_dna")?;
        state.brand_dna = Some(brand_dna);
        Ok(())
    }

    fn favorites(&self) -> Result<Favorites, ApiError> {
        let mut state = self.lock();
        state.enter("favorites")?;
        Ok(state.favorites.clone())
    }

    fn save_favorites(&self, favorites: Favorites) -> Result<(), ApiError> {
        let mut state = self.lock();
        state.enter("save_favorites")?;
        state.favorites = favorites;
        Ok(())
    }

    fn backup(&self) -> Result<String, ApiError> {
        let mut state = self.lock();
        state.enter("backup")?;
        Ok(state.backup.clone().unwrap_or_else(|| "{}".to_string()))
    }

    fn import_backup(&self, raw_json: &str) -> Result<(), ApiError> {
        let mut state = self.lock();
        state.enter("import_backup")?;
        if serde_json::from_str::<serde_json::Value>(raw_json).is_err() {
            return Err(ApiError::Parse);
        }
        state.backup = Some(raw_json.to_string());
        Ok(())
    }

    fn clients(&self) -> Result<Vec<ClientContact>, ApiError> {
        let mut state = self.lock();
        state.enter("clients")?;
        Ok(state.clients.clone())
    }

    fn save_clients(&self, clients: Vec<ClientContact>) -> Result<(), ApiError> {
        let mut state = self.lock();
        state.enter("save_clients")?;
        state.clients = clients;
        Ok(())
    }

    fn tasks(&self) -> Result<Vec<KanbanTask>, ApiError> {
        let mut state = self.lock();
        state.enter("tasks")?;
        Ok(state.tasks.clone())
    }

    fn save_tasks(&self, tasks: Vec<KanbanTask>) -> Result<(), ApiError> {
        let mut state = self.lock();
        state.enter("save_tasks")?;
        state.tasks = tasks;
        Ok(())
    }

    fn habits(&self) -> Result<Vec<HabitItem>, ApiError> {
        let mut state = self.lock();
        state.enter("habits")?;
        Ok(state.habits.clone())
    }

    fn save_habits(&self, habits: Vec<HabitItem>) -> Result<(), ApiError> {
        let mut state = self.lock();
        state.enter("save_habits")?;
        state.habits = habits;
        Ok(())
    }

    fn calendar(&self) -> Result<Vec<CalendarEventItem>, ApiError> {
        let mut state = self.lock();
        state.enter("calendar")?;
        Ok(state.calendar.clone())
    }

    fn save_calendar(&self, events: Vec<CalendarEventItem>) -> Result<(), ApiError> {
        let mut state = self.lock();
        state.enter("save_calendar")?;
        state.calendar = events;
        Ok(())
    }

    fn growth_sites(&self) -> Result<Vec<GrowthSite>, ApiError> {
        let mut state = self.lock();
        state.enter("growth_sites")?;
        Ok(state.sites.clone())
    }

    fn register_growth_site(&self, site_id: &str, label: &str) -> Result<(), ApiError> {
        let mut state = self.lock();
        state.enter("register_growth_site")?;
        let site_id = site_id.trim();
        if site_id.is_empty() || state.sites.iter().any(|site| site.site_id == site_id) {
            return Err(ApiError::Status);
        }
        let owner_id =
            atelier_core::ports::GrowthOwnerId::new("mock-owner").map_err(|_| ApiError::Status)?;
        state.sites.push(GrowthSite {
            site_id: site_id.to_string(),
            owner_id,
            label: label.trim().to_string(),
            created_at: "mock-timestamp".to_string(),
        });
        Ok(())
    }

    fn delete_growth_site(&self, site_id: &str) -> Result<(), ApiError> {
        let mut state = self.lock();
        state.enter("delete_growth_site")?;
        let before = state.sites.len();
        state.sites.retain(|site| site.site_id != site_id);
        state.events.retain(|event| event.site_id != site_id);
        if state.sites.len() == before {
            return Err(ApiError::NotFound);
        }
        Ok(())
    }

    fn growth_report(
        &self,
        site_id: &str,
        range: GrowthRange,
        quality: GrowthTrafficQuality,
    ) -> Result<GrowthReportSummary, ApiError> {
        let mut state = self.lock();
        state.enter("growth_report")?;
        if !state.sites.iter().any(|site| site.site_id == site_id) {
            return Err(ApiError::NotFound);
        }
        if let Some(report) = state.reports.get(&(site_id.to_string(), range, quality)) {
            return Ok(report.clone());
        }
        Ok(atelier_core::growth::aggregate_report(
            &state.events,
            site_id,
            range,
            quality,
        ))
    }

    fn collect_growth_event(&self, event: GrowthEventInput) -> Result<CollectedEvent, ApiError> {
        let mut state = self.lock();
        state.enter("collect_growth_event")?;
        let sanitized = atelier_core::growth::sanitize_event(&event);
        if !state
            .sites
            .iter()
            .any(|site| site.site_id == sanitized.site_id)
        {
            return Err(ApiError::NotFound);
        }
        state.next_id += 1;
        let id = format!("evt-{}", state.next_id);
        let record = sanitized.into_record(id.clone(), "mock-timestamp".to_string());
        let quality = record.traffic_quality;
        state.events.push(record);
        Ok(CollectedEvent { id, quality })
    }

    fn growth_tracker(&self, site_id: &str) -> Result<String, ApiError> {
        let mut state = self.lock();
        state.enter("growth_tracker")?;
        if !state.sites.iter().any(|site| site.site_id == site_id) {
            return Err(ApiError::NotFound);
        }
        Ok(atelier_core::growth::tracker_script(site_id, ""))
    }

    fn clear_growth_events(&self, site_id: &str) -> Result<(), ApiError> {
        let mut state = self.lock();
        state.enter("clear_growth_events")?;
        if !state.sites.iter().any(|site| site.site_id == site_id) {
            return Err(ApiError::NotFound);
        }
        state.events.retain(|event| event.site_id != site_id);
        Ok(())
    }
}

// ── Browser adapter ─────────────────────────────────────────────────

/// `fetch`-backed [`ApiClient`] of the browser build.
#[cfg(feature = "hydrate")]
pub mod fetch {
    use std::collections::HashSet;
    use std::sync::{Arc, Mutex, MutexGuard};

    use atelier_core::model::freelancer::{
        CalendarEventItem, ClientContact, HabitItem, KanbanTask,
    };
    use atelier_core::model::growth::{GrowthRange, GrowthReportSummary, GrowthTrafficQuality};
    use atelier_core::model::studio::{BrandKitDna, SavedStudioProject};
    use atelier_core::ports::{CollectedEvent, Favorites, GrowthEventInput, GrowthSite};
    use leptos::prelude::{Get, RwSignal, Update};
    use serde::de::DeserializeOwned;
    use serde::Serialize;
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_futures::{spawn_local, JsFuture};

    use crate::catalog::encode_query;

    use super::{
        quality_param, range_param, ApiCache, ApiClient, ApiError, Config, BACKUP_PATH,
        BRAND_DNA_PATH, CALENDAR_PATH, CLIENTS_PATH, COLLECT_PATH, EVENTS_PATH, FAVORITES_PATH,
        HABITS_PATH, IMPORT_PATH, PROJECTS_PATH, REPORT_PATH, SITES_PATH, TASKS_PATH, TRACKER_PATH,
    };

    /// Browser [`ApiClient`] over `window.fetch`.
    ///
    /// Responses are cached in a reactive [`ApiCache`]: reading a path inside a
    /// view subscribes that view to the cache, so a completed request
    /// re-renders it. A write dispatches its request, invalidates the affected
    /// cached paths, and leaves a marker in the cache so reading views re-run
    /// and fetch fresh data.
    pub struct FetchApiClient {
        config: Config,
        cache: RwSignal<ApiCache>,
        in_flight: Arc<Mutex<HashSet<String>>>,
    }

    impl FetchApiClient {
        /// Creates a client over `config`.
        ///
        /// Must run under a Leptos owner because the cache is a reactive
        /// signal.
        pub fn new(config: Config) -> Self {
            Self {
                config,
                cache: RwSignal::new(ApiCache::default()),
                in_flight: Arc::new(Mutex::new(HashSet::new())),
            }
        }

        /// Configuration the client sends with every request.
        pub fn config(&self) -> &Config {
            &self.config
        }

        fn cached(&self, path: &str) -> Option<Result<String, ApiError>> {
            self.cache.get().get(path)
        }

        fn read_text(&self, path: &str) -> Result<String, ApiError> {
            match self.cached(path) {
                Some(result) => result,
                None => {
                    self.spawn("GET", path, None, vec![path.to_string()]);
                    Err(ApiError::Pending)
                }
            }
        }

        fn read<T: DeserializeOwned>(&self, path: &str) -> Result<T, ApiError> {
            let body = self.read_text(path)?;
            serde_json::from_str(&body).map_err(|_| ApiError::Parse)
        }

        /// Dispatches a write and reports the dispatch outcome.
        ///
        /// The response can never be returned by the synchronous trait, so a
        /// successful dispatch is reported as [`ApiError::Pending`]; the cache
        /// marker tells the reading views to refresh once it completes.
        fn write<T: Serialize>(&self, method: &'static str, path: &str, body: &T) -> ApiError {
            self.write_invalidating(method, path, body, vec![path.to_string()])
        }

        fn write_invalidating<T: Serialize>(
            &self,
            method: &'static str,
            path: &str,
            body: &T,
            invalidate: Vec<String>,
        ) -> ApiError {
            match serde_json::to_string(body) {
                Ok(body) => {
                    self.spawn(method, path, Some(body), invalidate);
                    ApiError::Pending
                }
                Err(_) => ApiError::Parse,
            }
        }

        fn write_raw(&self, method: &'static str, path: &str, body: String) -> ApiError {
            self.spawn(method, path, Some(body), vec![path.to_string()]);
            ApiError::Pending
        }

        fn write_no_body(
            &self,
            method: &'static str,
            path: &str,
            invalidate: Vec<String>,
        ) -> ApiError {
            self.spawn(method, path, None, invalidate);
            ApiError::Pending
        }

        fn spawn(
            &self,
            method: &'static str,
            path: &str,
            body: Option<String>,
            invalidate: Vec<String>,
        ) {
            let key = format!("{method} {path}");
            {
                let mut in_flight = lock_set(&self.in_flight);
                if !in_flight.insert(key.clone()) {
                    return;
                }
            }
            let config = self.config.clone();
            let cache = self.cache;
            let in_flight = self.in_flight.clone();
            let path = path.to_string();
            spawn_local(async move {
                let result = fetch_text(&config, method, &path, body).await;
                lock_set(&in_flight).remove(&key);
                cache.update(|cache| match &result {
                    Ok(body) if method == "GET" => cache.store(&path, Ok(body.clone())),
                    Ok(_) => {
                        for target in &invalidate {
                            cache.invalidate_prefix(target);
                        }
                        // The marker guarantees a cache change, so views re-run
                        // even when nothing was cached before the write.
                        cache.store(&format!("WRITE {method} {path}"), Ok(String::new()));
                    }
                    Err(error) => {
                        for target in &invalidate {
                            cache.invalidate_prefix(target);
                        }
                        cache.store(&format!("WRITE {method} {path}"), Err(*error));
                    }
                });
            });
        }
    }

    impl ApiClient for FetchApiClient {
        fn list_projects(&self) -> Result<Vec<SavedStudioProject>, ApiError> {
            self.read(PROJECTS_PATH)
        }

        fn save_project(
            &self,
            project: SavedStudioProject,
        ) -> Result<SavedStudioProject, ApiError> {
            Err(self.write("POST", PROJECTS_PATH, &project))
        }

        fn delete_project(&self, project_id: &str) -> Result<(), ApiError> {
            Err(self.write_no_body(
                "DELETE",
                &format!("{PROJECTS_PATH}/{project_id}"),
                vec![PROJECTS_PATH.to_string()],
            ))
        }

        fn brand_dna(&self) -> Result<BrandKitDna, ApiError> {
            self.read(BRAND_DNA_PATH)
        }

        fn save_brand_dna(&self, brand_dna: BrandKitDna) -> Result<(), ApiError> {
            Err(self.write("PUT", BRAND_DNA_PATH, &brand_dna))
        }

        fn favorites(&self) -> Result<Favorites, ApiError> {
            self.read(FAVORITES_PATH)
        }

        fn save_favorites(&self, favorites: Favorites) -> Result<(), ApiError> {
            Err(self.write("PUT", FAVORITES_PATH, &favorites))
        }

        fn backup(&self) -> Result<String, ApiError> {
            self.read_text(BACKUP_PATH)
        }

        fn import_backup(&self, raw_json: &str) -> Result<(), ApiError> {
            Err(self.write_raw("POST", IMPORT_PATH, raw_json.to_string()))
        }

        fn clients(&self) -> Result<Vec<ClientContact>, ApiError> {
            self.read(CLIENTS_PATH)
        }

        fn save_clients(&self, clients: Vec<ClientContact>) -> Result<(), ApiError> {
            Err(self.write("PUT", CLIENTS_PATH, &clients))
        }

        fn tasks(&self) -> Result<Vec<KanbanTask>, ApiError> {
            self.read(TASKS_PATH)
        }

        fn save_tasks(&self, tasks: Vec<KanbanTask>) -> Result<(), ApiError> {
            Err(self.write("PUT", TASKS_PATH, &tasks))
        }

        fn habits(&self) -> Result<Vec<HabitItem>, ApiError> {
            self.read(HABITS_PATH)
        }

        fn save_habits(&self, habits: Vec<HabitItem>) -> Result<(), ApiError> {
            Err(self.write("PUT", HABITS_PATH, &habits))
        }

        fn calendar(&self) -> Result<Vec<CalendarEventItem>, ApiError> {
            self.read(CALENDAR_PATH)
        }

        fn save_calendar(&self, events: Vec<CalendarEventItem>) -> Result<(), ApiError> {
            Err(self.write("PUT", CALENDAR_PATH, &events))
        }

        fn growth_sites(&self) -> Result<Vec<GrowthSite>, ApiError> {
            self.read(SITES_PATH)
        }

        fn register_growth_site(&self, site_id: &str, label: &str) -> Result<(), ApiError> {
            let body = serde_json::json!({ "siteId": site_id, "label": label });
            Err(self.write("POST", SITES_PATH, &body))
        }

        fn delete_growth_site(&self, site_id: &str) -> Result<(), ApiError> {
            Err(self.write_no_body(
                "DELETE",
                &format!("{SITES_PATH}/{}", encode_query(site_id)),
                vec![SITES_PATH.to_string(), REPORT_PATH.to_string()],
            ))
        }

        fn growth_report(
            &self,
            site_id: &str,
            range: GrowthRange,
            quality: GrowthTrafficQuality,
        ) -> Result<GrowthReportSummary, ApiError> {
            let path = format!(
                "{REPORT_PATH}?siteId={}&range={}&quality={}",
                encode_query(site_id),
                range_param(range),
                quality_param(quality),
            );
            self.read(&path)
        }

        fn collect_growth_event(
            &self,
            event: GrowthEventInput,
        ) -> Result<CollectedEvent, ApiError> {
            Err(self.write_invalidating(
                "POST",
                COLLECT_PATH,
                &event,
                vec![REPORT_PATH.to_string()],
            ))
        }

        fn growth_tracker(&self, site_id: &str) -> Result<String, ApiError> {
            self.read_text(&format!("{TRACKER_PATH}?siteId={}", encode_query(site_id)))
        }

        fn clear_growth_events(&self, site_id: &str) -> Result<(), ApiError> {
            Err(self.write_no_body(
                "DELETE",
                &format!("{EVENTS_PATH}?siteId={}", encode_query(site_id)),
                vec![REPORT_PATH.to_string()],
            ))
        }
    }

    /// Sends one request and returns the response body on success.
    async fn fetch_text(
        config: &Config,
        method: &str,
        path: &str,
        body: Option<String>,
    ) -> Result<String, ApiError> {
        let window = web_sys::window().ok_or(ApiError::Transport)?;
        let init = web_sys::RequestInit::new();
        init.set_method(method);
        let headers = web_sys::Headers::new().map_err(|_| ApiError::Transport)?;
        headers
            .set("Accept", "application/json")
            .map_err(|_| ApiError::Transport)?;
        if body.is_some() {
            headers
                .set("Content-Type", "application/json")
                .map_err(|_| ApiError::Transport)?;
        }
        if let Some(authorization) = config.authorization() {
            headers
                .set("Authorization", &authorization)
                .map_err(|_| ApiError::Transport)?;
        }
        init.set_headers(&headers);
        if let Some(body) = body.as_deref() {
            init.set_body(&JsValue::from_str(body));
        }
        let request = web_sys::Request::new_with_str_and_init(&config.endpoint(path), &init)
            .map_err(|_| ApiError::Transport)?;
        let promise = window.fetch_with_request(&request);
        let response = JsFuture::from(promise)
            .await
            .map_err(|_| ApiError::Transport)?;
        let response: web_sys::Response = response.dyn_into().map_err(|_| ApiError::Transport)?;
        if response.status() == 404 {
            return Err(ApiError::NotFound);
        }
        if !response.ok() {
            return Err(ApiError::Status);
        }
        let text = response.text().map_err(|_| ApiError::Transport)?;
        let text = JsFuture::from(text)
            .await
            .map_err(|_| ApiError::Transport)?;
        text.as_string().ok_or(ApiError::Parse)
    }

    fn lock_set(set: &Arc<Mutex<HashSet<String>>>) -> MutexGuard<'_, HashSet<String>> {
        set.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

// ── Query parameter values ──────────────────────────────────────────

/// Wire value of a growth range, matching the server's parser.
pub fn range_param(range: GrowthRange) -> &'static str {
    match range {
        GrowthRange::Hours24 => "24h",
        GrowthRange::Days7 => "7d",
        GrowthRange::Days30 => "30d",
        GrowthRange::All => "all",
    }
}

/// Wire value of a traffic-quality filter, matching the server's parser.
pub fn quality_param(quality: GrowthTrafficQuality) -> &'static str {
    match quality {
        GrowthTrafficQuality::All => "all",
        GrowthTrafficQuality::Human => "human",
        GrowthTrafficQuality::Bot => "bot",
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use atelier_core::model::freelancer::{
        CalendarEventItem, CalendarEventType, ClientContact, ClientStage, HabitCategory, HabitItem,
        KanbanColumnId, KanbanPriority, KanbanTask,
    };
    use atelier_core::model::growth::{GrowthRange, GrowthTrafficQuality};
    use atelier_core::ports::{Favorites, GrowthEventInput};

    use super::{ApiCache, ApiClient, ApiError, Config, MockApiClient};

    fn sample_project() -> atelier_core::model::studio::SavedStudioProject {
        atelier_core::model::studio::SavedStudioProject {
            id: "project-1".to_string(),
            name: "Launch kit".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
            product_id: "demo-product".to_string(),
            style_id: "demo-style-a".to_string(),
            format: atelier_core::LiveTemplateArchetype::Brandkit,
            marketing_sub_format: None,
            text_effect: None,
            text_tracking: None,
            vector_asset_id: None,
            font_collection_id: None,
            project_notes: Some("Review before delivery.".to_string()),
            brand_name: "Demo Brand".to_string(),
            badge: "Demo".to_string(),
            headline: "Headline".to_string(),
            subheadline: "Subheadline".to_string(),
            cta_primary: "Primary".to_string(),
            cta_secondary: "Secondary".to_string(),
            author: "Author".to_string(),
            module_titles: vec!["Module".to_string()],
            custom_accent: "#5E6AD2".to_string(),
            custom_radius_px: None,
            checked_qa_ids: vec!["qa-1".to_string()],
        }
    }

    fn sample_client() -> ClientContact {
        ClientContact {
            id: "client-1".to_string(),
            name: "Ada".to_string(),
            company: "Analytical Engines".to_string(),
            email: "ada@example.com".to_string(),
            phone: "+34 600 000 000".to_string(),
            stage: ClientStage::Lead,
            deal_value_eur: 1500.0,
            service_interest: "Brand kit".to_string(),
            notes: "First contact.".to_string(),
            last_contact_date: "2026-01-01".to_string(),
        }
    }

    fn sample_task() -> KanbanTask {
        KanbanTask {
            id: "task-1".to_string(),
            title: "Draft".to_string(),
            description: "Draft the proposal".to_string(),
            column_id: KanbanColumnId::Backlog,
            priority: KanbanPriority::Medium,
            client_name: "Ada".to_string(),
            due_date: "2026-01-10".to_string(),
            estimated_hours: 4.0,
        }
    }

    fn sample_habit() -> HabitItem {
        HabitItem {
            id: "habit-1".to_string(),
            title: "Deep work".to_string(),
            category: HabitCategory::DeepWork,
            streak_count: 3.0,
            completed_dates: vec!["2026-01-01".to_string()],
            target_days_per_week: 5.0,
        }
    }

    fn sample_event() -> CalendarEventItem {
        CalendarEventItem {
            id: "event-1".to_string(),
            title: "Kickoff".to_string(),
            date: "2026-01-02".to_string(),
            time: "10:00".to_string(),
            event_type: CalendarEventType::Meeting,
            client_name: "Ada".to_string(),
            completed: false,
        }
    }

    #[test]
    fn config_joins_the_base_url_and_builds_the_authorization_header() {
        let config = Config::new("https://studio.example/", "secret-token");
        assert_eq!(
            config.endpoint("/api/growth/sites"),
            "https://studio.example/api/growth/sites"
        );
        assert_eq!(
            config.endpoint("api/growth/sites"),
            config.endpoint("/api/growth/sites")
        );
        assert_eq!(
            config.authorization().as_deref(),
            Some("Bearer secret-token")
        );

        let relative = Config::default();
        assert_eq!(relative.endpoint("/api/health"), "/api/health");
        assert_eq!(relative.authorization(), None);
    }

    #[test]
    fn api_cache_stores_reads_and_invalidates_by_key_and_prefix() {
        let mut cache = ApiCache::default();
        assert!(cache.is_empty());
        cache.store("/api/atelier/projects", Ok("[1]".to_string()));
        cache.store("/api/growth/report?siteId=a", Err(ApiError::Status));

        assert_eq!(
            cache.get("/api/atelier/projects"),
            Some(Ok("[1]".to_string()))
        );
        assert_eq!(
            cache.get("/api/growth/report?siteId=a"),
            Some(Err(ApiError::Status))
        );
        assert!(cache.invalidate("/api/atelier/projects"));
        assert!(!cache.invalidate("/api/atelier/projects"));
        assert_eq!(cache.invalidate_prefix("/api/growth/report"), 1);
        assert_eq!(cache.len(), 0);
    }

    #[test]
    fn error_messages_never_expose_server_details() {
        for error in [
            ApiError::Transport,
            ApiError::Status,
            ApiError::Parse,
            ApiError::Pending,
            ApiError::NotFound,
        ] {
            let message = error.user_message();
            assert!(!message.contains("http"), "{message}");
            assert!(!message.contains('/'), "{message}");
            assert!(!message.contains("500"), "{message}");
        }
    }

    #[test]
    fn mock_maps_injected_failures_to_the_same_ui_safe_error() {
        let api = MockApiClient::default().with_failure("clients", ApiError::Status);
        assert_eq!(api.clients(), Err(ApiError::Status));
        assert_eq!(api.calls(), ["clients"]);

        let pending = MockApiClient::default().with_failure("growth_sites", ApiError::Pending);
        assert_eq!(pending.growth_sites(), Err(ApiError::Pending));
    }

    #[test]
    fn freelancer_collections_round_trip_through_the_mock() {
        let api = MockApiClient::default();
        api.save_clients(vec![sample_client()]).unwrap();
        api.save_tasks(vec![sample_task()]).unwrap();
        api.save_habits(vec![sample_habit()]).unwrap();
        api.save_calendar(vec![sample_event()]).unwrap();

        assert_eq!(api.clients().unwrap(), vec![sample_client()]);
        assert_eq!(api.tasks().unwrap(), vec![sample_task()]);
        assert_eq!(api.habits().unwrap(), vec![sample_habit()]);
        assert_eq!(api.calendar().unwrap(), vec![sample_event()]);
    }

    #[test]
    fn library_projects_favorites_and_backup_round_trip_through_the_mock() {
        let api = MockApiClient::default();
        assert!(api.list_projects().unwrap().is_empty());
        assert_eq!(api.backup().unwrap(), "{}");

        api.save_project(sample_project()).unwrap();
        assert_eq!(api.list_projects().unwrap(), vec![sample_project()]);
        api.delete_project("project-1").unwrap();
        assert!(api.list_projects().unwrap().is_empty());
        assert_eq!(api.delete_project("project-1"), Err(ApiError::NotFound));

        let favorites = Favorites {
            product_ids: vec!["demo-product".to_string()],
            style_ids: vec!["demo-style-a".to_string()],
        };
        api.save_favorites(favorites.clone()).unwrap();
        assert_eq!(api.favorites().unwrap(), favorites);

        let backup = r#"{"projects":[]}"#;
        api.import_backup(backup).unwrap();
        assert_eq!(api.backup().unwrap(), backup);
        assert_eq!(api.import_backup("{ not json"), Err(ApiError::Parse));
    }

    #[test]
    fn growth_collect_then_report_round_trips_through_the_mock() {
        let site = atelier_core::ports::GrowthSite {
            site_id: "atelier-demo".to_string(),
            owner_id: atelier_core::ports::GrowthOwnerId::new("owner").unwrap(),
            label: "Demo".to_string(),
            created_at: "2026-01-01".to_string(),
        };
        let api = MockApiClient::default().with_site(site);

        let collected = api
            .collect_growth_event(GrowthEventInput {
                site_id: "atelier-demo".to_string(),
                event_name: "page_view".to_string(),
                ..GrowthEventInput::default()
            })
            .unwrap();
        assert_eq!(collected.id, "evt-1");

        let report = api
            .growth_report("atelier-demo", GrowthRange::All, GrowthTrafficQuality::All)
            .unwrap();
        assert_eq!(report.total_events, 1.0);
        assert_eq!(report.human_events, 1.0);

        let tracker = api.growth_tracker("atelier-demo").unwrap();
        assert!(tracker.contains("atelier-demo"));

        api.clear_growth_events("atelier-demo").unwrap();
        let cleared = api
            .growth_report("atelier-demo", GrowthRange::All, GrowthTrafficQuality::All)
            .unwrap();
        assert_eq!(cleared.total_events, 0.0);
    }

    #[test]
    fn growth_writes_reject_unknown_sites_like_the_server() {
        let api = MockApiClient::default();
        assert_eq!(
            api.growth_report("missing", GrowthRange::All, GrowthTrafficQuality::All),
            Err(ApiError::NotFound)
        );
        assert_eq!(api.clear_growth_events("missing"), Err(ApiError::NotFound));
        assert_eq!(api.growth_tracker("missing"), Err(ApiError::NotFound));
        assert_eq!(api.delete_growth_site("missing"), Err(ApiError::NotFound));
    }

    #[test]
    fn registering_a_site_appends_it_and_rejects_duplicates() {
        let api = MockApiClient::default();
        api.register_growth_site("atelier-demo", "Demo").unwrap();
        assert_eq!(api.growth_sites().unwrap().len(), 1);
        assert_eq!(
            api.register_growth_site("atelier-demo", "Again"),
            Err(ApiError::Status)
        );
        assert_eq!(
            api.register_growth_site("  ", "Empty"),
            Err(ApiError::Status)
        );
    }

    #[test]
    fn range_and_quality_wire_values_match_the_server_parser() {
        assert_eq!(super::range_param(GrowthRange::Hours24), "24h");
        assert_eq!(super::range_param(GrowthRange::Days7), "7d");
        assert_eq!(super::range_param(GrowthRange::Days30), "30d");
        assert_eq!(super::range_param(GrowthRange::All), "all");
        assert_eq!(super::quality_param(GrowthTrafficQuality::All), "all");
        assert_eq!(super::quality_param(GrowthTrafficQuality::Human), "human");
        assert_eq!(super::quality_param(GrowthTrafficQuality::Bot), "bot");
    }
}
