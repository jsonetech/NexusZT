//! Port contract tests: object safety, thread safety, serde round-trips, and
//! stable error messages.
//!
//! Every trait gets a tiny in-memory mock. Coercing each mock to
//! `Arc<dyn Trait>` is the compile-time object-safety check; the
//! `assert_send_sync` calls prove the trait objects can cross threads.

use std::collections::BTreeMap;
use std::error::Error;
use std::sync::{Arc, Mutex};

use serde::de::DeserializeOwned;
use serde::Serialize;

use atelier_core::model::{
    BrandKitDna, CalendarEventItem, ClientContact, CreativeAgentResult, GrowthRange,
    GrowthReportSummary, GrowthTrafficClass, GrowthTrafficQuality, HabitItem, KanbanTask,
    LiveTemplateArchetype, MarketingSubFormat, ResourceBundlePayload, ResourceCatalogPayload,
    SavedStudioProject, StyleSnippetResult, TextEffectPreset,
};
use atelier_core::ports::{
    AiError, AiGateway, BrandExtractRequest, BrandExtractResult, BrandStyleEntry, CollectedEvent,
    ComposeCatalogEntry, ComposeRequest, ComposeStyleEntry, Favorites, FontCollectionRef,
    FreelancerRepository, GrowthError, GrowthEventInput, GrowthOwnerId, GrowthRepository,
    GrowthSite, PlatformStorage, ProjectRepository, ResourceCatalogPort, ResourceError,
    StorageError, StoreError,
};

// ── Mocks ───────────────────────────────────────────────────────────────────

struct MockResources;

impl ResourceCatalogPort for MockResources {
    fn catalog(&self) -> Result<ResourceCatalogPayload, ResourceError> {
        Ok(ResourceCatalogPayload {
            themes: Vec::new(),
            patterns: Vec::new(),
            core_layers: Vec::new(),
        })
    }

    fn bundle(
        &self,
        theme_id: &str,
        pattern_id: &str,
        include_core: bool,
    ) -> Result<ResourceBundlePayload, ResourceError> {
        if theme_id.is_empty() {
            return Err(ResourceError::InvalidId(theme_id.to_string()));
        }
        Ok(ResourceBundlePayload {
            theme_id: theme_id.to_string(),
            theme_title: "Theme".to_string(),
            theme_css: String::new(),
            pattern_id: pattern_id.to_string(),
            pattern_title: "Pattern".to_string(),
            pattern_css: String::new(),
            core_css: if include_core {
                "core".to_string()
            } else {
                String::new()
            },
        })
    }

    fn snippet(&self, style_id: &str) -> Result<StyleSnippetResult, ResourceError> {
        if style_id.is_empty() {
            return Err(ResourceError::InvalidId(style_id.to_string()));
        }
        Ok(StyleSnippetResult {
            style_id: style_id.to_string(),
            title: "Snippet".to_string(),
            subtitle: "Sub".to_string(),
            category: "Category".to_string(),
            tokens_css: String::new(),
            layout_css: String::new(),
            component_html: "<div></div>".to_string(),
            component_css: String::new(),
            source_block: "Bloque 1".to_string(),
        })
    }
}

#[derive(Default)]
struct MockProjects {
    projects: Mutex<Vec<SavedStudioProject>>,
    brand_dna: Mutex<Option<BrandKitDna>>,
    favorites: Mutex<Favorites>,
    imported: Mutex<Option<String>>,
}

impl ProjectRepository for MockProjects {
    fn list(&self) -> Result<Vec<SavedStudioProject>, StoreError> {
        Ok(self.projects.lock().unwrap().clone())
    }

    fn save(&self, project: SavedStudioProject) -> Result<(), StoreError> {
        let mut projects = self.projects.lock().unwrap();
        projects.retain(|existing| existing.id != project.id);
        projects.push(project);
        Ok(())
    }

    fn delete(&self, project_id: &str) -> Result<(), StoreError> {
        self.projects
            .lock()
            .unwrap()
            .retain(|project| project.id != project_id);
        Ok(())
    }

    fn brand_dna(&self) -> Result<BrandKitDna, StoreError> {
        Ok(self
            .brand_dna
            .lock()
            .unwrap()
            .clone()
            .unwrap_or_else(sample_brand_dna))
    }

    fn save_brand_dna(&self, brand_dna: BrandKitDna) -> Result<(), StoreError> {
        *self.brand_dna.lock().unwrap() = Some(brand_dna);
        Ok(())
    }

    fn favorites(&self) -> Result<Favorites, StoreError> {
        Ok(self.favorites.lock().unwrap().clone())
    }

    fn save_favorites(&self, favorites: Favorites) -> Result<(), StoreError> {
        *self.favorites.lock().unwrap() = favorites;
        Ok(())
    }

    fn export_backup(&self) -> Result<String, StoreError> {
        Ok(serde_json::json!({
            "projects": self.projects.lock().unwrap().clone(),
            "brandKitDna": self.brand_dna.lock().unwrap().clone(),
            "favorites": self.favorites.lock().unwrap().clone(),
        })
        .to_string())
    }

    fn import_backup(&self, raw_json: &str) -> Result<(), StoreError> {
        let value: serde_json::Value = serde_json::from_str(raw_json)
            .map_err(|error| StoreError::InvalidPayload(error.to_string()))?;
        if !value.is_object() {
            return Err(StoreError::InvalidPayload(
                "backup must be an object".to_string(),
            ));
        }
        *self.imported.lock().unwrap() = Some(raw_json.to_string());
        Ok(())
    }
}

#[derive(Default)]
struct MockGrowth {
    sites: Mutex<Vec<GrowthSite>>,
    events: Mutex<Vec<(String, CollectedEvent)>>,
}

impl MockGrowth {
    fn owner_of_site(&self, site_id: &str) -> Option<GrowthOwnerId> {
        self.sites
            .lock()
            .unwrap()
            .iter()
            .find(|site| site.site_id == site_id)
            .map(|site| site.owner_id.clone())
    }

    fn require_owner(&self, owner: &GrowthOwnerId, site_id: &str) -> Result<(), GrowthError> {
        if self.owner_of_site(site_id).as_ref() == Some(owner) {
            Ok(())
        } else {
            Err(GrowthError::SiteNotFound(site_id.to_string()))
        }
    }
}

impl GrowthRepository for MockGrowth {
    fn collect(&self, event: GrowthEventInput) -> Result<CollectedEvent, GrowthError> {
        if self.owner_of_site(&event.site_id).is_none() {
            return Err(GrowthError::SiteNotFound(event.site_id));
        }
        let mut events = self.events.lock().unwrap();
        let collected = CollectedEvent {
            id: format!("ev-{}", events.len() + 1),
            quality: GrowthTrafficClass::Human,
        };
        events.push((event.site_id, collected.clone()));
        Ok(collected)
    }

    fn register_site(
        &self,
        owner: &GrowthOwnerId,
        site_id: &str,
        label: &str,
    ) -> Result<GrowthSite, GrowthError> {
        let mut sites = self.sites.lock().unwrap();
        if sites.iter().any(|site| site.site_id == site_id) {
            return Err(GrowthError::SiteAlreadyExists(site_id.to_string()));
        }
        let site = GrowthSite {
            site_id: site_id.to_string(),
            owner_id: owner.clone(),
            label: label.to_string(),
            created_at: "2026-12-18T00:00:00.000Z".to_string(),
        };
        sites.push(site.clone());
        Ok(site)
    }

    fn list_sites(&self, owner: &GrowthOwnerId) -> Result<Vec<GrowthSite>, GrowthError> {
        Ok(self
            .sites
            .lock()
            .unwrap()
            .iter()
            .filter(|site| &site.owner_id == owner)
            .cloned()
            .collect())
    }

    fn owner_of(&self, site_id: &str) -> Result<Option<GrowthOwnerId>, GrowthError> {
        Ok(self.owner_of_site(site_id))
    }

    fn delete_site(&self, owner: &GrowthOwnerId, site_id: &str) -> Result<(), GrowthError> {
        self.require_owner(owner, site_id)?;
        self.sites
            .lock()
            .unwrap()
            .retain(|site| site.site_id != site_id);
        self.events
            .lock()
            .unwrap()
            .retain(|(stored_site, _)| stored_site != site_id);
        Ok(())
    }

    fn report(
        &self,
        owner: &GrowthOwnerId,
        site_id: &str,
        range: GrowthRange,
        quality: GrowthTrafficQuality,
    ) -> Result<GrowthReportSummary, GrowthError> {
        self.require_owner(owner, site_id)?;
        Ok(empty_report(site_id, range, quality))
    }

    fn clear(&self, owner: &GrowthOwnerId, site_id: &str) -> Result<(), GrowthError> {
        self.require_owner(owner, site_id)?;
        self.events
            .lock()
            .unwrap()
            .retain(|(stored_site, _)| stored_site != site_id);
        Ok(())
    }

    fn tracker_script(&self, site_id: &str) -> Result<Option<String>, GrowthError> {
        if self.owner_of_site(site_id).is_none() {
            return Ok(None);
        }
        Ok(Some(format!(
            "window.AtelierGrowth={{siteId:\"{site_id}\"}};"
        )))
    }
}

#[derive(Default)]
struct MockFreelancer {
    clients: Mutex<Vec<ClientContact>>,
    tasks: Mutex<Vec<KanbanTask>>,
    habits: Mutex<Vec<HabitItem>>,
    calendar: Mutex<Vec<CalendarEventItem>>,
}

impl FreelancerRepository for MockFreelancer {
    fn clients(&self) -> Result<Vec<ClientContact>, StoreError> {
        Ok(self.clients.lock().unwrap().clone())
    }

    fn save_clients(&self, clients: Vec<ClientContact>) -> Result<(), StoreError> {
        *self.clients.lock().unwrap() = clients;
        Ok(())
    }

    fn tasks(&self) -> Result<Vec<KanbanTask>, StoreError> {
        Ok(self.tasks.lock().unwrap().clone())
    }

    fn save_tasks(&self, tasks: Vec<KanbanTask>) -> Result<(), StoreError> {
        *self.tasks.lock().unwrap() = tasks;
        Ok(())
    }

    fn habits(&self) -> Result<Vec<HabitItem>, StoreError> {
        Ok(self.habits.lock().unwrap().clone())
    }

    fn save_habits(&self, habits: Vec<HabitItem>) -> Result<(), StoreError> {
        *self.habits.lock().unwrap() = habits;
        Ok(())
    }

    fn calendar(&self) -> Result<Vec<CalendarEventItem>, StoreError> {
        Ok(self.calendar.lock().unwrap().clone())
    }

    fn save_calendar(&self, events: Vec<CalendarEventItem>) -> Result<(), StoreError> {
        *self.calendar.lock().unwrap() = events;
        Ok(())
    }
}

struct MockAi;

impl AiGateway for MockAi {
    fn compose(&self, _request: ComposeRequest) -> Result<CreativeAgentResult, AiError> {
        Ok(sample_agent_result())
    }

    fn extract_brand(&self, request: BrandExtractRequest) -> Result<BrandExtractResult, AiError> {
        if request.input.trim().is_empty() {
            return Err(AiError::InvalidRequest(
                "input must not be empty".to_string(),
            ));
        }
        Ok(BrandExtractResult {
            brand_name: "Atelier".to_string(),
            tagline: "Systems".to_string(),
            primary_color: "#111111".to_string(),
            secondary_color: "#222222".to_string(),
            font_collection_id: "swiss-grotesk".to_string(),
            recommended_style_id: "001".to_string(),
            vector_asset_id: "vec-atelier-crest".to_string(),
            voice_notes: "Sober".to_string(),
        })
    }
}

#[derive(Default)]
struct MockStorage {
    values: Mutex<BTreeMap<String, String>>,
    log: Mutex<Vec<String>>,
}

impl PlatformStorage for MockStorage {
    fn get(&self, key: &str) -> Result<Option<String>, StorageError> {
        Ok(self.values.lock().unwrap().get(key).cloned())
    }

    fn set(&self, key: &str, value: &str) -> Result<(), StorageError> {
        self.values
            .lock()
            .unwrap()
            .insert(key.to_string(), value.to_string());
        Ok(())
    }

    fn remove(&self, key: &str) -> Result<(), StorageError> {
        self.values.lock().unwrap().remove(key);
        Ok(())
    }

    fn clipboard_write(&self, text: &str) -> Result<(), StorageError> {
        self.log.lock().unwrap().push(format!("clipboard:{text}"));
        Ok(())
    }

    fn download(&self, filename: &str, mime_type: &str, content: &str) -> Result<(), StorageError> {
        self.log
            .lock()
            .unwrap()
            .push(format!("download:{filename}:{mime_type}:{}", content.len()));
        Ok(())
    }

    fn print_html(&self, html: &str) -> Result<(), StorageError> {
        self.log
            .lock()
            .unwrap()
            .push(format!("print:{}", html.len()));
        Ok(())
    }
}

// ── Object safety and thread safety ────────────────────────────────────────

fn assert_send_sync<T: ?Sized + Send + Sync>() {}

fn assert_std_error<T: Error + Send + Sync + 'static>() {}

#[test]
fn ports_are_object_safe_and_thread_safe() {
    assert_send_sync::<dyn ResourceCatalogPort>();
    assert_send_sync::<dyn ProjectRepository>();
    assert_send_sync::<dyn GrowthRepository>();
    assert_send_sync::<dyn FreelancerRepository>();
    assert_send_sync::<dyn AiGateway>();
    assert_send_sync::<dyn PlatformStorage>();

    // The server stores each port behind `Arc<dyn Trait>`.
    let resources: Arc<dyn ResourceCatalogPort> = Arc::new(MockResources);
    let projects: Arc<dyn ProjectRepository> = Arc::new(MockProjects::default());
    let growth: Arc<dyn GrowthRepository> = Arc::new(MockGrowth::default());
    let freelancer: Arc<dyn FreelancerRepository> = Arc::new(MockFreelancer::default());
    let ai: Arc<dyn AiGateway> = Arc::new(MockAi);
    let storage: Arc<dyn PlatformStorage> = Arc::new(MockStorage::default());

    assert!(resources.catalog().is_ok());
    assert!(projects.list().unwrap().is_empty());
    let growth_owner = GrowthOwnerId::new("tests").unwrap();
    assert!(growth.register_site(&growth_owner, "site", "Site").is_ok());
    assert!(growth
        .report(
            &growth_owner,
            "site",
            GrowthRange::Days30,
            GrowthTrafficQuality::All
        )
        .is_ok());
    assert!(freelancer.clients().unwrap().is_empty());
    assert!(ai
        .extract_brand(BrandExtractRequest {
            input: "https://example.com".to_string(),
            style_summary: Vec::new(),
            font_collections: Vec::new(),
            vector_ids: Vec::new(),
        })
        .is_ok());
    assert!(storage.get("missing").unwrap().is_none());
}

#[test]
fn errors_are_std_errors() {
    assert_std_error::<ResourceError>();
    assert_std_error::<StoreError>();
    assert_std_error::<GrowthError>();
    assert_std_error::<AiError>();
    assert_std_error::<StorageError>();
}

// ── Mock behavior ──────────────────────────────────────────────────────────

#[test]
fn resource_catalog_mock_echoes_requested_ids() {
    let port: Box<dyn ResourceCatalogPort> = Box::new(MockResources);

    let bundle = port.bundle("087", "split", true).unwrap();
    assert_eq!(bundle.theme_id, "087");
    assert_eq!(bundle.pattern_id, "split");
    assert_eq!(bundle.core_css, "core");

    let bundle = port.bundle("087", "split", false).unwrap();
    assert!(bundle.core_css.is_empty());

    assert_eq!(port.snippet("S2-01").unwrap().style_id, "S2-01");
    assert_eq!(
        port.bundle("", "split", true).unwrap_err(),
        ResourceError::InvalidId(String::new())
    );
}

#[test]
fn project_repository_mock_round_trips_state() {
    let repo: Box<dyn ProjectRepository> = Box::new(MockProjects::default());

    repo.save(sample_project()).unwrap();
    assert_eq!(repo.list().unwrap(), vec![sample_project()]);

    repo.save_brand_dna(sample_brand_dna()).unwrap();
    assert_eq!(repo.brand_dna().unwrap(), sample_brand_dna());

    let favorites = Favorites {
        product_ids: vec!["001".to_string()],
        style_ids: vec!["087".to_string()],
    };
    repo.save_favorites(favorites.clone()).unwrap();
    assert_eq!(repo.favorites().unwrap(), favorites);

    let backup = repo.export_backup().unwrap();
    repo.import_backup(&backup).unwrap();
    assert!(repo.import_backup("[]").is_err());

    repo.delete("PRJ-1").unwrap();
    assert!(repo.list().unwrap().is_empty());
}

#[test]
fn growth_repository_mock_collects_and_reports() {
    let repo: Box<dyn GrowthRepository> = Box::new(MockGrowth::default());
    let owner = GrowthOwnerId::new("owner-a").unwrap();
    let intruder = GrowthOwnerId::new("owner-b").unwrap();

    let site = repo.register_site(&owner, "site", "Demo").unwrap();
    assert_eq!(site.site_id, "site");
    assert_eq!(repo.list_sites(&owner).unwrap(), vec![site]);
    assert_eq!(repo.owner_of("site").unwrap(), Some(owner.clone()));
    assert_eq!(
        repo.register_site(&owner, "site", "Again").unwrap_err(),
        GrowthError::SiteAlreadyExists("site".to_string())
    );

    let collected = repo.collect(sample_growth_event()).unwrap();
    assert_eq!(collected.id, "ev-1");
    assert_eq!(collected.quality, GrowthTrafficClass::Human);

    let report = repo
        .report(
            &owner,
            "site",
            GrowthRange::Days7,
            GrowthTrafficQuality::Human,
        )
        .unwrap();
    assert_eq!(report.site_id, "site");
    assert_eq!(report.range, GrowthRange::Days7);
    assert_eq!(report.total_events, 0.0);

    assert!(repo
        .tracker_script("site")
        .unwrap()
        .unwrap()
        .contains("site"));
    assert_eq!(repo.tracker_script("other").unwrap(), None);

    // Another owner sees the site as missing, for every scoped operation.
    assert_eq!(
        repo.report(
            &intruder,
            "site",
            GrowthRange::Days7,
            GrowthTrafficQuality::All
        )
        .unwrap_err(),
        GrowthError::SiteNotFound("site".to_string())
    );
    assert_eq!(
        repo.clear(&intruder, "site").unwrap_err(),
        GrowthError::SiteNotFound("site".to_string())
    );
    assert_eq!(
        repo.delete_site(&intruder, "site").unwrap_err(),
        GrowthError::SiteNotFound("site".to_string())
    );

    repo.clear(&owner, "site").unwrap();
    repo.delete_site(&owner, "site").unwrap();
    assert_eq!(repo.owner_of("site").unwrap(), None);
    assert_eq!(
        repo.collect(sample_growth_event()).unwrap_err(),
        GrowthError::SiteNotFound("site".to_string())
    );
}

#[test]
fn freelancer_repository_mock_round_trips_each_collection() {
    let repo: Box<dyn FreelancerRepository> = Box::new(MockFreelancer::default());

    let client = sample_client();
    repo.save_clients(vec![client.clone()]).unwrap();
    assert_eq!(repo.clients().unwrap(), vec![client]);

    let task = sample_task();
    repo.save_tasks(vec![task.clone()]).unwrap();
    assert_eq!(repo.tasks().unwrap(), vec![task]);

    let habit = sample_habit();
    repo.save_habits(vec![habit.clone()]).unwrap();
    assert_eq!(repo.habits().unwrap(), vec![habit]);

    let event = sample_calendar_event();
    repo.save_calendar(vec![event.clone()]).unwrap();
    assert_eq!(repo.calendar().unwrap(), vec![event]);
}

#[test]
fn platform_storage_mock_round_trips_and_records_side_effects() {
    let storage: Box<dyn PlatformStorage> = Box::new(MockStorage::default());

    assert_eq!(storage.get("k").unwrap(), None);
    storage.set("k", "v").unwrap();
    assert_eq!(storage.get("k").unwrap().as_deref(), Some("v"));
    storage.remove("k").unwrap();
    assert_eq!(storage.get("k").unwrap(), None);

    storage.clipboard_write("copy").unwrap();
    storage
        .download("file.json", "application/json", "{}")
        .unwrap();
    storage.print_html("<p>x</p>").unwrap();
}

#[test]
fn ai_gateway_mock_returns_domain_results() {
    let ai: Box<dyn AiGateway> = Box::new(MockAi);

    let composed = ai
        .compose(ComposeRequest {
            brief: "Launch a studio".to_string(),
            flow_id: Some("flow-1".to_string()),
            catalog_summary: Vec::new(),
            style_summary: Vec::new(),
            vector_ids: Vec::new(),
        })
        .unwrap();
    assert_eq!(composed.product_id, "021");
    assert_eq!(composed.format, LiveTemplateArchetype::Brandkit);

    assert_eq!(
        ai.extract_brand(BrandExtractRequest {
            input: "  ".to_string(),
            style_summary: Vec::new(),
            font_collections: Vec::new(),
            vector_ids: Vec::new(),
        })
        .unwrap_err(),
        AiError::InvalidRequest("input must not be empty".to_string())
    );
}

// ── DTO serialization ──────────────────────────────────────────────────────

fn round_trip<T>(value: &T)
where
    T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let json = serde_json::to_string(value).unwrap();
    let back: T = serde_json::from_str(&json).unwrap();
    assert_eq!(&back, value);
}

#[test]
fn favorites_use_camel_case_wire_format() {
    let favorites = Favorites {
        product_ids: vec!["001".to_string()],
        style_ids: Vec::new(),
    };
    assert_eq!(
        serde_json::to_string(&favorites).unwrap(),
        r#"{"productIds":["001"],"styleIds":[]}"#
    );
    round_trip(&favorites);
}

#[test]
fn growth_event_input_deserializes_the_collector_body() {
    let raw = r#"{"siteId":"atelier-1","eventName":"page_view","path":"/","referrer":"","utmSource":"instagram","utmMedium":"organic_social","utmCampaign":"q4","utmContent":"","utmTerm":"","locale":"es","deviceHint":"mobile","statusCode":404,"errorMessage":"boom"}"#;
    let event: GrowthEventInput = serde_json::from_str(raw).unwrap();
    assert_eq!(event.site_id, "atelier-1");
    assert_eq!(event.device_hint.as_deref(), Some("mobile"));
    assert_eq!(event.status_code, Some(404));
    assert!(event.bot_hint.is_none());
    round_trip(&event);
    round_trip(&GrowthEventInput::default());
}

#[test]
fn collected_event_round_trips() {
    let event = CollectedEvent {
        id: "ev-1".to_string(),
        quality: GrowthTrafficClass::Bot,
    };
    assert_eq!(
        serde_json::to_string(&event).unwrap(),
        r#"{"id":"ev-1","quality":"bot"}"#
    );
    round_trip(&event);
}

#[test]
fn growth_owner_id_validates_and_normalizes() {
    assert_eq!(
        GrowthOwnerId::new("  tenant-a  ").unwrap().as_str(),
        "tenant-a"
    );
    assert_eq!(
        GrowthOwnerId::new("tenant-a").unwrap(),
        GrowthOwnerId::new("tenant-a").unwrap()
    );

    for raw in ["", "   ", "\t\n"] {
        assert!(
            matches!(GrowthOwnerId::new(raw), Err(GrowthError::InvalidOwner(_))),
            "input {raw:?}"
        );
    }

    let max = "o".repeat(GrowthOwnerId::MAX_LEN);
    let too_long = "o".repeat(GrowthOwnerId::MAX_LEN + 1);
    assert!(GrowthOwnerId::new(max).is_ok());
    assert!(matches!(
        GrowthOwnerId::new(too_long),
        Err(GrowthError::InvalidOwner(_))
    ));
}

#[test]
fn growth_site_round_trips_and_validates_the_owner_on_deserialize() {
    let site = GrowthSite {
        site_id: "site-a".to_string(),
        owner_id: GrowthOwnerId::new("tenant-a").unwrap(),
        label: "Site A".to_string(),
        created_at: "2026-12-18T00:00:00.000Z".to_string(),
    };
    assert_eq!(
        serde_json::to_string(&site).unwrap(),
        r#"{"siteId":"site-a","ownerId":"tenant-a","label":"Site A","createdAt":"2026-12-18T00:00:00.000Z"}"#
    );
    round_trip(&site);

    let invalid = r#"{"siteId":"site-a","ownerId":"   ","label":"","createdAt":""}"#;
    assert!(serde_json::from_str::<GrowthSite>(invalid).is_err());
}

#[test]
fn compose_request_round_trips() {
    let request = ComposeRequest {
        brief: "Launch a studio".to_string(),
        flow_id: Some("flow-1".to_string()),
        catalog_summary: vec![ComposeCatalogEntry {
            id: "021".to_string(),
            title: "Brand Kit".to_string(),
            niche: "Branding".to_string(),
            default_archetype: LiveTemplateArchetype::Brandkit,
        }],
        style_summary: vec![ComposeStyleEntry {
            id: "001".to_string(),
            name: "Minimal".to_string(),
            category: "Editorial".to_string(),
            ticket_range: "€1k–€3k".to_string(),
        }],
        vector_ids: vec!["vec-atelier-crest".to_string()],
    };
    round_trip(&request);
}

#[test]
fn brand_extract_request_and_result_round_trip() {
    let request = BrandExtractRequest {
        input: "https://example.com".to_string(),
        style_summary: vec![BrandStyleEntry {
            id: "001".to_string(),
            name: "Minimal".to_string(),
            category: "Editorial".to_string(),
        }],
        font_collections: vec![FontCollectionRef {
            id: "swiss-grotesk".to_string(),
            name: "Swiss Grotesk".to_string(),
        }],
        vector_ids: vec!["vec-atelier-crest".to_string()],
    };
    round_trip(&request);

    let result = BrandExtractResult {
        brand_name: "Atelier".to_string(),
        tagline: "Systems".to_string(),
        primary_color: "#111111".to_string(),
        secondary_color: "#222222".to_string(),
        font_collection_id: "swiss-grotesk".to_string(),
        recommended_style_id: "001".to_string(),
        vector_asset_id: "vec-atelier-crest".to_string(),
        voice_notes: "Sober".to_string(),
    };
    round_trip(&result);
}

// ── Error messages ────────────────────────────────────────────────────────

#[test]
fn error_display_messages_are_stable() {
    assert_eq!(
        ResourceError::NotFound("theme 999".to_string()).to_string(),
        "resource not found: theme 999"
    );
    assert_eq!(
        ResourceError::InvalidId("S2-99".to_string()).to_string(),
        "invalid resource identifier: S2-99"
    );
    assert_eq!(
        ResourceError::ReadFailed("disk".to_string()).to_string(),
        "resource read failed: disk"
    );

    assert_eq!(
        StoreError::NotFound("PRJ-1".to_string()).to_string(),
        "stored item not found: PRJ-1"
    );
    assert_eq!(
        StoreError::ReadFailed("db".to_string()).to_string(),
        "storage read failed: db"
    );
    assert_eq!(
        StoreError::WriteFailed("quota".to_string()).to_string(),
        "storage write failed: quota"
    );
    assert_eq!(
        StoreError::InvalidPayload("bad json".to_string()).to_string(),
        "invalid stored payload: bad json"
    );

    assert_eq!(
        GrowthError::InvalidEvent("empty site".to_string()).to_string(),
        "invalid growth event: empty site"
    );
    assert_eq!(
        GrowthError::StorageFailed("read-only".to_string()).to_string(),
        "growth storage failed: read-only"
    );
    assert_eq!(
        GrowthError::ReportFailed("bad range".to_string()).to_string(),
        "growth report failed: bad range"
    );
    assert_eq!(
        GrowthError::InvalidOwner("empty".to_string()).to_string(),
        "invalid growth owner: empty"
    );
    assert_eq!(
        GrowthError::InvalidSiteId("bad site".to_string()).to_string(),
        "invalid growth site id: bad site"
    );
    assert_eq!(
        GrowthError::SiteNotFound("site-a".to_string()).to_string(),
        "growth site not found: site-a"
    );
    assert_eq!(
        GrowthError::SiteAlreadyExists("site-a".to_string()).to_string(),
        "growth site already exists: site-a"
    );

    assert_eq!(
        AiError::NotConfigured.to_string(),
        "AI provider is not configured"
    );
    assert_eq!(
        AiError::InvalidRequest("missing brief".to_string()).to_string(),
        "invalid AI request: missing brief"
    );
    assert_eq!(
        AiError::ProviderFailed("upstream 502".to_string()).to_string(),
        "AI provider request failed: upstream 502"
    );
    assert_eq!(
        AiError::InvalidResponse.to_string(),
        "AI provider returned an invalid response"
    );

    assert_eq!(
        StorageError::Unavailable("no clipboard".to_string()).to_string(),
        "storage is unavailable: no clipboard"
    );
    assert_eq!(
        StorageError::OperationFailed("denied".to_string()).to_string(),
        "storage operation failed: denied"
    );
}

#[test]
fn ai_error_messages_do_not_leak_credentials() {
    const SECRET: &str = "sk-live-SECRET-TOKEN";

    let rendered = [
        AiError::NotConfigured,
        AiError::ProviderFailed("upstream returned HTTP 502".to_string()),
        AiError::InvalidResponse,
    ]
    .iter()
    .map(ToString::to_string)
    .collect::<Vec<_>>();

    for message in &rendered {
        assert!(!message.contains(SECRET));
        assert!(!message.contains("api key"));
        assert!(!message.contains("Authorization"));
    }
    assert_eq!(
        rendered[1],
        "AI provider request failed: upstream returned HTTP 502"
    );

    // Errors expose no source chain that could smuggle a credential through.
    assert!(AiError::NotConfigured.source().is_none());
}

// ── Fixtures ──────────────────────────────────────────────────────────────

fn sample_brand_dna() -> BrandKitDna {
    BrandKitDna {
        brand_name: "Atelier".to_string(),
        tagline: "Systems".to_string(),
        website_url: "https://example.com".to_string(),
        primary_color: "#111111".to_string(),
        secondary_color: "#222222".to_string(),
        font_collection_id: "swiss-grotesk".to_string(),
        vector_asset_id: "vec-atelier-crest".to_string(),
        voice_notes: "Sober".to_string(),
    }
}

fn sample_project() -> SavedStudioProject {
    SavedStudioProject {
        id: "PRJ-1".to_string(),
        name: "Demo".to_string(),
        updated_at: "2026-12-17T00:00:00.000Z".to_string(),
        product_id: "021".to_string(),
        style_id: "001".to_string(),
        format: LiveTemplateArchetype::Brandkit,
        marketing_sub_format: Some(MarketingSubFormat::PosterBundle),
        text_effect: Some(TextEffectPreset::None),
        text_tracking: Some(-0.02),
        vector_asset_id: Some("vec-atelier-crest".to_string()),
        font_collection_id: Some(Some("swiss-grotesk".to_string())),
        project_notes: Some("notes".to_string()),
        brand_name: "Atelier".to_string(),
        badge: "Badge".to_string(),
        headline: "Headline".to_string(),
        subheadline: "Sub".to_string(),
        cta_primary: "CTA".to_string(),
        cta_secondary: "CTA2".to_string(),
        author: "Author".to_string(),
        module_titles: vec!["01. Module".to_string()],
        custom_accent: "#000000".to_string(),
        custom_radius_px: None,
        checked_qa_ids: vec!["A1".to_string()],
    }
}

fn sample_growth_event() -> GrowthEventInput {
    GrowthEventInput {
        site_id: "site".to_string(),
        event_name: "page_view".to_string(),
        path: "/".to_string(),
        ..GrowthEventInput::default()
    }
}

fn empty_report(
    site_id: &str,
    range: GrowthRange,
    quality: GrowthTrafficQuality,
) -> GrowthReportSummary {
    GrowthReportSummary {
        site_id: site_id.to_string(),
        range,
        quality,
        total_events: 0.0,
        human_events: 0.0,
        bot_events: 0.0,
        unique_paths: 0.0,
        conversion_rate_pct: 0.0,
        event_counts: BTreeMap::new(),
        channels: Vec::new(),
        devices: Vec::new(),
        browsers: Vec::new(),
        bot_categories: Vec::new(),
        utm_table: Vec::new(),
        webmaster_issues: Vec::new(),
        recent_events: Vec::new(),
    }
}

fn sample_agent_result() -> CreativeAgentResult {
    CreativeAgentResult {
        product_id: "021".to_string(),
        style_id: "001".to_string(),
        format: LiveTemplateArchetype::Brandkit,
        marketing_sub_format: MarketingSubFormat::PosterBundle,
        text_effect: TextEffectPreset::None,
        vector_asset_id: "vec-atelier-crest".to_string(),
        brand_name: "Atelier".to_string(),
        badge: "Badge".to_string(),
        headline: "Headline".to_string(),
        subheadline: "Sub".to_string(),
        cta_primary: "CTA".to_string(),
        cta_secondary: "CTA2".to_string(),
        author: "Author".to_string(),
        module_titles: vec!["01. Module".to_string()],
        rationale: "Because".to_string(),
    }
}

fn sample_client() -> ClientContact {
    ClientContact {
        id: "cl-1".to_string(),
        name: "Valeria".to_string(),
        company: "Vanguard".to_string(),
        email: "valeria@example.com".to_string(),
        phone: "+34 600 000 000".to_string(),
        stage: atelier_core::model::ClientStage::Active,
        deal_value_eur: 2850.0,
        service_interest: "Brand Kit".to_string(),
        notes: "Notes".to_string(),
        last_contact_date: "2026-12-12".to_string(),
    }
}

fn sample_task() -> KanbanTask {
    KanbanTask {
        id: "tsk-1".to_string(),
        title: "Design".to_string(),
        description: "Description".to_string(),
        column_id: atelier_core::model::KanbanColumnId::InProgress,
        priority: atelier_core::model::KanbanPriority::High,
        client_name: "Valeria".to_string(),
        due_date: "2026-12-16".to_string(),
        estimated_hours: 4.0,
    }
}

fn sample_habit() -> HabitItem {
    HabitItem {
        id: "hab-1".to_string(),
        title: "Deep Work".to_string(),
        category: atelier_core::model::HabitCategory::DeepWork,
        streak_count: 5.0,
        completed_dates: vec!["2026-12-17".to_string()],
        target_days_per_week: 5.0,
    }
}

fn sample_calendar_event() -> CalendarEventItem {
    CalendarEventItem {
        id: "cal-1".to_string(),
        title: "Kickoff".to_string(),
        date: "2026-12-17".to_string(),
        time: "10:00".to_string(),
        event_type: atelier_core::model::CalendarEventType::Meeting,
        client_name: "Valeria".to_string(),
        completed: false,
    }
}
