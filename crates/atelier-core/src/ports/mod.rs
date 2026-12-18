//! Boundary contracts between the Atelier domain and its infrastructure.
//!
//! This module holds ports only: traits, their request/response DTOs, and the
//! errors they return. There are no I/O implementations and no HTTP here.
//! Adapters (SQLite, the filesystem, the AI provider, the Tauri/browser
//! platform, Axum handlers) implement these traits in their own crates.
//!
//! Every trait is `Send + Sync` and object-safe so the server can hold it as
//! `Arc<dyn Trait>`. Methods are synchronous: an adapter decides how to
//! schedule blocking work (for example `spawn_blocking`) or how to bridge an
//! async client, and the domain stays independent of any runtime.

pub mod dto;
pub mod error;

pub use dto::{
    BrandExtractRequest, BrandExtractResult, BrandStyleEntry, CollectedEvent, ComposeCatalogEntry,
    ComposeRequest, ComposeStyleEntry, Favorites, FontCollectionRef, GrowthEventInput,
    GrowthOwnerId, GrowthSite,
};
pub use error::{AiError, BrandFetchError, GrowthError, ResourceError, StorageError, StoreError};

use crate::model::freelancer::{CalendarEventItem, ClientContact, HabitItem, KanbanTask};
use crate::model::growth::{GrowthRange, GrowthReportSummary, GrowthTrafficQuality};
use crate::model::resource::{ResourceBundlePayload, ResourceCatalogPayload, StyleSnippetResult};
use crate::model::studio::{BrandKitDna, CreativeAgentResult, SavedStudioProject};
use crate::net_policy::HttpUrl;

/// Access to the design-system resource catalog.
pub trait ResourceCatalogPort: Send + Sync {
    /// Lists the available themes, patterns, and core layers.
    fn catalog(&self) -> Result<ResourceCatalogPayload, ResourceError>;

    /// Resolves the CSS bundle for one theme and pattern pair.
    ///
    /// When `include_core` is `true`, the core layer CSS is concatenated into
    /// the payload's `core_css`; otherwise it is empty.
    fn bundle(
        &self,
        theme_id: &str,
        pattern_id: &str,
        include_core: bool,
    ) -> Result<ResourceBundlePayload, ResourceError>;

    /// Resolves the component snippet of one visual style.
    fn snippet(&self, style_id: &str) -> Result<StyleSnippetResult, ResourceError>;
}

/// Persistence of studio projects, brand DNA, favorites, and backups.
pub trait ProjectRepository: Send + Sync {
    /// Lists the saved projects.
    fn list(&self) -> Result<Vec<SavedStudioProject>, StoreError>;

    /// Inserts or updates one project.
    fn save(&self, project: SavedStudioProject) -> Result<(), StoreError>;

    /// Deletes one project by identifier.
    fn delete(&self, project_id: &str) -> Result<(), StoreError>;

    /// Loads the active brand DNA.
    fn brand_dna(&self) -> Result<BrandKitDna, StoreError>;

    /// Stores the active brand DNA.
    fn save_brand_dna(&self, brand_dna: BrandKitDna) -> Result<(), StoreError>;

    /// Loads the favorite product and style identifiers.
    fn favorites(&self) -> Result<Favorites, StoreError>;

    /// Stores the favorite product and style identifiers.
    fn save_favorites(&self, favorites: Favorites) -> Result<(), StoreError>;

    /// Serializes the whole library as a backup document.
    fn export_backup(&self) -> Result<String, StoreError>;

    /// Restores a backup document produced by [`Self::export_backup`].
    fn import_backup(&self, raw_json: &str) -> Result<(), StoreError>;
}

/// Storage and aggregation of first-party growth events.
///
/// Sites are registered per owner before events are collected: an event for an
/// unknown site is rejected with [`GrowthError::SiteNotFound`] and never
/// registers the site implicitly. Every read or destructive operation is
/// scoped to the [`GrowthOwnerId`] supplied by the caller, and a site owned by
/// somebody else behaves exactly like a missing one.
pub trait GrowthRepository: Send + Sync {
    /// Stores one event and returns its assigned identifier and quality.
    ///
    /// The event is rejected with [`GrowthError::SiteNotFound`] when its site
    /// is not registered.
    fn collect(&self, event: GrowthEventInput) -> Result<CollectedEvent, GrowthError>;

    /// Registers a site for an owner and returns the stored record.
    ///
    /// Fails with [`GrowthError::SiteAlreadyExists`] when the site identifier
    /// is already taken, even by another owner.
    fn register_site(
        &self,
        owner: &GrowthOwnerId,
        site_id: &str,
        label: &str,
    ) -> Result<GrowthSite, GrowthError>;

    /// Lists the sites owned by `owner`, newest first.
    fn list_sites(&self, owner: &GrowthOwnerId) -> Result<Vec<GrowthSite>, GrowthError>;

    /// Returns the owner of a site, or `None` when it is not registered.
    ///
    /// The server compares it with the authenticated owner and answers `404`
    /// on mismatch, so ownership never leaks to the client.
    fn owner_of(&self, site_id: &str) -> Result<Option<GrowthOwnerId>, GrowthError>;

    /// Deletes one owned site and, by cascade, every stored event of it.
    ///
    /// A missing or non-owned site is [`GrowthError::SiteNotFound`].
    fn delete_site(&self, owner: &GrowthOwnerId, site_id: &str) -> Result<(), GrowthError>;

    /// Builds the aggregate report of one owned site for a range and quality
    /// filter.
    ///
    /// A missing or non-owned site is [`GrowthError::SiteNotFound`].
    fn report(
        &self,
        owner: &GrowthOwnerId,
        site_id: &str,
        range: GrowthRange,
        quality: GrowthTrafficQuality,
    ) -> Result<GrowthReportSummary, GrowthError>;

    /// Deletes every stored event of one owned site.
    ///
    /// A missing or non-owned site is [`GrowthError::SiteNotFound`].
    fn clear(&self, owner: &GrowthOwnerId, site_id: &str) -> Result<(), GrowthError>;

    /// Returns the tracker JavaScript of one site, or `None` when the site is
    /// not registered.
    ///
    /// The script only embeds the public site identifier, so this stays
    /// owner-agnostic; `None` lets the server answer `404`.
    fn tracker_script(&self, site_id: &str) -> Result<Option<String>, GrowthError>;
}

/// Persistence of the freelancer workspace: CRM, kanban, habits, and calendar.
pub trait FreelancerRepository: Send + Sync {
    /// Loads the CRM clients.
    fn clients(&self) -> Result<Vec<ClientContact>, StoreError>;

    /// Stores the CRM clients.
    fn save_clients(&self, clients: Vec<ClientContact>) -> Result<(), StoreError>;

    /// Loads the kanban tasks.
    fn tasks(&self) -> Result<Vec<KanbanTask>, StoreError>;

    /// Stores the kanban tasks.
    fn save_tasks(&self, tasks: Vec<KanbanTask>) -> Result<(), StoreError>;

    /// Loads the habits.
    fn habits(&self) -> Result<Vec<HabitItem>, StoreError>;

    /// Stores the habits.
    fn save_habits(&self, habits: Vec<HabitItem>) -> Result<(), StoreError>;

    /// Loads the calendar events.
    fn calendar(&self) -> Result<Vec<CalendarEventItem>, StoreError>;

    /// Stores the calendar events.
    fn save_calendar(&self, events: Vec<CalendarEventItem>) -> Result<(), StoreError>;
}

/// Access to the generative AI provider behind the creative agent and the brand
/// extractor.
pub trait AiGateway: Send + Sync {
    /// Composes a full creative direction from a brief and the offered
    /// catalog, styles, and vectors.
    fn compose(&self, request: ComposeRequest) -> Result<CreativeAgentResult, AiError>;

    /// Extracts a brand identity from a URL or a free-form description.
    fn extract_brand(&self, request: BrandExtractRequest) -> Result<BrandExtractResult, AiError>;
}

/// One fetched brand page, already bounded by the adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchedBrandPage {
    /// URL that was requested (redirects are not followed).
    pub url: String,
    /// Essence of the response content type, for example `text/html`.
    pub content_type: String,
    /// Response body, decoded as UTF-8 (lossily) and capped by the adapter.
    pub body: String,
}

/// Fetches the public page of a brand URL for the brand extractor.
///
/// Implementations must re-check every resolved address against
/// [`crate::net_policy::is_forbidden_ip`] before connecting, must not follow
/// redirects, must send no credentials or cookies, and must bound the response
/// size and content type. The HTTP surface stays generic: a failure is a
/// [`BrandFetchError`], never a raw transport error.
pub trait BrandPageFetcher: Send + Sync {
    /// Fetches the validated public URL.
    fn fetch(&self, url: &HttpUrl) -> Result<FetchedBrandPage, BrandFetchError>;
}

/// Platform capabilities the UI and desktop shell provide: key-value storage,
/// clipboard, file download, and printing.
pub trait PlatformStorage: Send + Sync {
    /// Reads a key, returning `None` when it is absent.
    fn get(&self, key: &str) -> Result<Option<String>, StorageError>;

    /// Writes a key.
    fn set(&self, key: &str, value: &str) -> Result<(), StorageError>;

    /// Removes a key.
    fn remove(&self, key: &str) -> Result<(), StorageError>;

    /// Copies text to the clipboard.
    fn clipboard_write(&self, text: &str) -> Result<(), StorageError>;

    /// Offers a text payload as a file download.
    fn download(&self, filename: &str, mime_type: &str, content: &str) -> Result<(), StorageError>;

    /// Sends HTML to the platform print dialog.
    fn print_html(&self, html: &str) -> Result<(), StorageError>;
}
