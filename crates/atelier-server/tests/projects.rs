//! Router-level tests of the studio library routes.
//!
//! A real SQLite adapter backs the handlers over a throwaway database; a
//! failing port covers the `500` projection. Requests go through
//! `tower::ServiceExt::oneshot`, responses are decoded with
//! `axum::body::to_bytes`.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::body::{to_bytes, Body};
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use tower::ServiceExt;

use atelier_adapters::{
    FilesystemResourceCatalog, SqliteFreelancerRepository, SqliteProjectRepository,
};
use atelier_core::model::{
    BrandKitDna, LiveTemplateArchetype, MarketingSubFormat, SavedStudioProject, TextEffectPreset,
};
use atelier_core::ports::{
    Favorites, FreelancerRepository, ProjectRepository, ResourceCatalogPort, StoreError,
};
use atelier_server::{router, AtelierState};

// ── Temporary directory ─────────────────────────────────────────────────

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir {
    root: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "atelier-routes-{label}-{}-{nanos}-{counter}",
            std::process::id()
        ));
        fs::create_dir_all(&root).unwrap();
        Self { root }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// Builds the router over a real SQLite library. The tuple order keeps the
/// state alive until the directory: `_dir` is dropped last.
fn state(label: &str) -> (TempDir, AtelierState) {
    let dir = TempDir::new(label);
    // The resource catalog is not exercised here; a missing root is fine.
    let resources: Arc<dyn ResourceCatalogPort> =
        Arc::new(FilesystemResourceCatalog::new(dir.root.join("aistudio")));
    let projects: Arc<dyn ProjectRepository> =
        Arc::new(SqliteProjectRepository::open(dir.root.join("atelier.sqlite")).unwrap());
    let freelancer: Arc<dyn FreelancerRepository> =
        Arc::new(SqliteFreelancerRepository::open(dir.root.join("freelancer.sqlite")).unwrap());
    (dir, AtelierState::new(resources, projects, freelancer))
}

// ── Fixtures ────────────────────────────────────────────────────────────

fn project(id: &str, name: &str, updated_at: &str) -> SavedStudioProject {
    SavedStudioProject {
        id: id.to_string(),
        name: name.to_string(),
        updated_at: updated_at.to_string(),
        product_id: "021".to_string(),
        style_id: "001".to_string(),
        format: LiveTemplateArchetype::Brandkit,
        marketing_sub_format: Some(MarketingSubFormat::PosterBundle),
        text_effect: Some(TextEffectPreset::None),
        text_tracking: Some(-0.02),
        vector_asset_id: Some("vec-atelier-crest".to_string()),
        font_collection_id: Some(Some("swiss-grotesk".to_string())),
        project_notes: Some("notes".to_string()),
        brand_name: "Atelier Kinetix".to_string(),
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

fn brand_dna() -> BrandKitDna {
    BrandKitDna {
        brand_name: "Atelier Kinetix".to_string(),
        tagline: "Systems".to_string(),
        website_url: "https://example.com".to_string(),
        primary_color: "#111111".to_string(),
        secondary_color: "#222222".to_string(),
        font_collection_id: "swiss-grotesk".to_string(),
        vector_asset_id: "vec-atelier-crest".to_string(),
        voice_notes: "Sober".to_string(),
    }
}

// ── Request helper ─────────────────────────────────────────────────────

async fn call(
    app: Router,
    method: Method,
    uri: &str,
    body: Option<&str>,
) -> (StatusCode, Option<Value>) {
    let request = match body {
        Some(body) => Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap(),
        None => Request::builder()
            .method(method)
            .uri(uri)
            .body(Body::empty())
            .unwrap(),
    };

    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let value = if bytes.is_empty() {
        None
    } else {
        Some(serde_json::from_slice(&bytes).unwrap())
    };
    (status, value)
}

// ── Projects ───────────────────────────────────────────────────────────

#[tokio::test]
async fn projects_route_lists_saves_and_deletes() {
    let (_dir, state) = state("projects");
    let app = router(state);

    let (status, body) = call(app.clone(), Method::GET, "/api/atelier/projects", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, Some(json!([])));

    let payload =
        serde_json::to_string(&project("PRJ-1", "One", "2026-12-17T10:00:00.000Z")).unwrap();
    let (status, body) = call(
        app.clone(),
        Method::POST,
        "/api/atelier/projects",
        Some(&payload),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body.unwrap()["id"], "PRJ-1");

    let (status, body) = call(app.clone(), Method::GET, "/api/atelier/projects", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.unwrap().as_array().unwrap().len(), 1);

    let (status, body) = call(
        app.clone(),
        Method::DELETE,
        "/api/atelier/projects/PRJ-1",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(body, None);

    let (status, body) = call(
        app.clone(),
        Method::DELETE,
        "/api/atelier/projects/PRJ-1",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, Some(json!({ "error": "project not found" })));
}

#[tokio::test]
async fn projects_route_rejects_malformed_json() {
    let (_dir, state) = state("projects-malformed");
    let app = router(state);

    for payload in ["{not json", r#"{"id": 1}"#] {
        let (status, body) = call(
            app.clone(),
            Method::POST,
            "/api/atelier/projects",
            Some(payload),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "payload {payload}");
        assert_eq!(body, Some(json!({ "error": "invalid payload" })));
    }
}

// ── Brand DNA ─────────────────────────────────────────────────────────

#[tokio::test]
async fn brand_dna_route_round_trips() {
    let (_dir, state) = state("brand");
    let app = router(state);

    let (status, body) = call(app.clone(), Method::GET, "/api/atelier/brand-dna", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.unwrap()["brandName"], "Atelier Kinetix");

    let payload = serde_json::to_string(&brand_dna()).unwrap();
    let (status, body) = call(
        app.clone(),
        Method::PUT,
        "/api/atelier/brand-dna",
        Some(&payload),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(body, None);

    let (status, body) = call(app.clone(), Method::GET, "/api/atelier/brand-dna", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.unwrap(), serde_json::to_value(brand_dna()).unwrap());

    let (status, body) = call(
        app,
        Method::PUT,
        "/api/atelier/brand-dna",
        Some("{not json"),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body, Some(json!({ "error": "invalid payload" })));
}

// ── Favorites ─────────────────────────────────────────────────────────

#[tokio::test]
async fn favorites_route_round_trips() {
    let (_dir, state) = state("favorites");
    let app = router(state);

    let (status, body) = call(app.clone(), Method::GET, "/api/atelier/favorites", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, Some(json!({ "productIds": [], "styleIds": [] })));

    let favorites = Favorites {
        product_ids: vec!["021".to_string()],
        style_ids: vec!["087".to_string()],
    };
    let payload = serde_json::to_string(&favorites).unwrap();
    let (status, body) = call(
        app.clone(),
        Method::PUT,
        "/api/atelier/favorites",
        Some(&payload),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(body, None);

    let (status, body) = call(app.clone(), Method::GET, "/api/atelier/favorites", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        Some(json!({ "productIds": ["021"], "styleIds": ["087"] }))
    );

    let (status, body) = call(
        app,
        Method::PUT,
        "/api/atelier/favorites",
        Some(r#"{"productIds": "nope"}"#),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body, Some(json!({ "error": "invalid payload" })));
}

// ── Backup and import ─────────────────────────────────────────────────

#[tokio::test]
async fn backup_route_returns_the_library_document() {
    let (_dir, state) = state("backup");
    let app = router(state);

    let project_payload =
        serde_json::to_string(&project("PRJ-1", "One", "2026-12-17T10:00:00.000Z")).unwrap();
    call(
        app.clone(),
        Method::POST,
        "/api/atelier/projects",
        Some(&project_payload),
    )
    .await;

    let (status, body) = call(app, Method::GET, "/api/atelier/library/backup", None).await;
    assert_eq!(status, StatusCode::OK);
    let backup = body.unwrap();
    assert_eq!(backup["projects"][0]["id"], "PRJ-1");
    assert!(backup["exportedAt"].is_string());
    assert!(backup["brandKitDna"].is_object());
    assert_eq!(backup["favoriteProductIds"], json!([]));
    assert_eq!(backup["favoriteStyleIds"], json!([]));
}

#[tokio::test]
async fn import_route_restores_and_rejects() {
    let (_dir, state) = state("import");
    let app = router(state);

    let backup = json!({
        "exportedAt": "2026-12-17T00:00:00.000Z",
        "brandKitDna": brand_dna(),
        "projects": [project("PRJ-9", "Imported", "2026-12-17T12:00:00.000Z")],
        "favoriteProductIds": ["021"],
        "favoriteStyleIds": ["087"],
    })
    .to_string();

    let (status, body) = call(
        app.clone(),
        Method::POST,
        "/api/atelier/library/import",
        Some(&backup),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(body, None);

    let (_, body) = call(app.clone(), Method::GET, "/api/atelier/projects", None).await;
    assert_eq!(body.unwrap()[0]["id"], "PRJ-9");
    let (_, body) = call(app.clone(), Method::GET, "/api/atelier/favorites", None).await;
    assert_eq!(
        body,
        Some(json!({ "productIds": ["021"], "styleIds": ["087"] }))
    );

    let (status, body) = call(
        app,
        Method::POST,
        "/api/atelier/library/import",
        Some("not json"),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body, Some(json!({ "error": "invalid payload" })));
}

// ── Failure projection ────────────────────────────────────────────────

struct FailingProjects;

impl ProjectRepository for FailingProjects {
    fn list(&self) -> Result<Vec<SavedStudioProject>, StoreError> {
        Err(StoreError::ReadFailed("boom at C:/secret/db.sqlite".into()))
    }

    fn save(&self, _project: SavedStudioProject) -> Result<(), StoreError> {
        Err(StoreError::WriteFailed("boom".into()))
    }

    fn delete(&self, _project_id: &str) -> Result<(), StoreError> {
        Err(StoreError::WriteFailed("boom".into()))
    }

    fn brand_dna(&self) -> Result<BrandKitDna, StoreError> {
        Err(StoreError::ReadFailed("boom".into()))
    }

    fn save_brand_dna(&self, _brand_dna: BrandKitDna) -> Result<(), StoreError> {
        Err(StoreError::WriteFailed("boom".into()))
    }

    fn favorites(&self) -> Result<Favorites, StoreError> {
        Err(StoreError::ReadFailed("boom".into()))
    }

    fn save_favorites(&self, _favorites: Favorites) -> Result<(), StoreError> {
        Err(StoreError::WriteFailed("boom".into()))
    }

    fn export_backup(&self) -> Result<String, StoreError> {
        Err(StoreError::ReadFailed("boom".into()))
    }

    fn import_backup(&self, _raw_json: &str) -> Result<(), StoreError> {
        Err(StoreError::WriteFailed("boom".into()))
    }
}

#[tokio::test]
async fn storage_failures_map_to_500_without_leaking_details() {
    let dir = TempDir::new("failing");
    let resources: Arc<dyn ResourceCatalogPort> =
        Arc::new(FilesystemResourceCatalog::new(dir.root.join("aistudio")));
    let app = router(AtelierState::new(
        resources,
        Arc::new(FailingProjects),
        Arc::new(SqliteFreelancerRepository::open(dir.root.join("freelancer.sqlite")).unwrap()),
    ));

    let (status, body) = call(app, Method::GET, "/api/atelier/projects", None).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(body, Some(json!({ "error": "storage unavailable" })));

    let rendered = body.unwrap().to_string();
    assert!(!rendered.contains("boom"));
    assert!(!rendered.contains("secret"));
    assert!(!rendered.contains("db.sqlite"));
}
