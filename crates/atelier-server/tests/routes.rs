//! Router-level tests of the Atelier HTTP surface.
//!
//! The real filesystem adapter backs most routes over a throwaway asset tree;
//! a mock port covers the read-failure projection. Requests go through
//! `tower::ServiceExt::oneshot`, responses are decoded with
//! `axum::body::to_bytes`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use tower::ServiceExt;

use atelier_adapters::{
    FilesystemResourceCatalog, SqliteFreelancerRepository, SqliteProjectRepository,
};
use atelier_core::model::resource::{
    ResourceBundlePayload, ResourceCatalogPayload, StyleSnippetResult,
};
use atelier_core::ports::{
    FreelancerRepository, ProjectRepository, ResourceCatalogPort, ResourceError,
};
use atelier_server::{router, AtelierState};

// ── Temporary tree ────────────────────────────────────────────────────────

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempTree {
    root: PathBuf,
}

impl TempTree {
    fn new(label: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "atelier-server-{label}-{}-{nanos}-{counter}",
            std::process::id()
        ));
        fs::create_dir_all(&root).unwrap();
        Self { root }
    }
}

impl Drop for TempTree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn write(path: &Path, contents: &str) {
    fs::write(path, contents).unwrap();
}

/// Builds a minimal `aistudio` tree and returns its path.
fn fixture(tree: &TempTree) -> PathBuf {
    let assets = tree.root.join("aistudio");
    fs::create_dir_all(&assets).unwrap();

    write(&assets.join("core.entry_0a1b2c.css"), "core");
    write(
        &assets.join("split_0a1b2c.css"),
        "/* structural pattern for Split. */\n\n* Two columns.",
    );
    write(
        &assets.join("001_aa11bb.css"),
        "001.css \u{2014} Editorial.\nContraste AA\n--sys-ink-coverage: low",
    );
    write(
        &assets.join("design_bloque_1_abc.md"),
        "## 001. Editorial\n\n**Subtítulo:** Base\n**Categoría:** Editorial\n\n```html\n<section>Hero</section>\n```\n\n```css\n.hero { color: red; }\n```\n",
    );
    assets
}

/// Project library used by the resource tests: a real SQLite database in the
/// throwaway tree, never queried by `/api/resources/*`.
fn projects(tree: &TempTree) -> Arc<dyn ProjectRepository> {
    Arc::new(SqliteProjectRepository::open(tree.root.join("atelier.sqlite")).unwrap())
}

/// Freelancer workspace used by the resource tests: a real SQLite database in
/// the throwaway tree, never queried by `/api/resources/*`.
fn freelancer(tree: &TempTree) -> Arc<dyn FreelancerRepository> {
    Arc::new(SqliteFreelancerRepository::open(tree.root.join("freelancer.sqlite")).unwrap())
}

fn state(label: &str) -> (TempTree, AtelierState) {
    let tree = TempTree::new(label);
    let assets = fixture(&tree);
    let resources: Arc<dyn ResourceCatalogPort> = Arc::new(FilesystemResourceCatalog::new(assets));
    let state = AtelierState::new(resources, projects(&tree), freelancer(&tree));
    (tree, state)
}

// ── Request helper ────────────────────────────────────────────────────────

async fn get_json(app: Router, uri: &str) -> (StatusCode, Value) {
    let request = Request::builder().uri(uri).body(Body::empty()).unwrap();
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let value = serde_json::from_slice(&bytes).unwrap();
    (status, value)
}

// ── Resource routes ──────────────────────────────────────────────────────

#[tokio::test]
async fn catalog_route_returns_the_payload_shape() {
    let (_tree, state) = state("catalog");
    let (status, body) = get_json(router(state), "/api/resources/catalog").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["themes"][0]["id"], "001");
    assert_eq!(body["themes"][0]["title"], "Editorial");
    assert_eq!(body["themes"][0]["inkCoverage"], "low");
    assert_eq!(body["patterns"][0]["id"], "split");
    assert_eq!(body["patterns"][0]["name"], "Split");
    assert_eq!(body["coreLayers"], json!(["core.entry"]));
}

#[tokio::test]
async fn bundle_route_returns_css_and_honors_include_core() {
    let (_tree, state) = state("bundle");
    let app = router(state);

    let (status, body) =
        get_json(app.clone(), "/api/resources/bundle?theme=001&pattern=split").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["themeId"], "001");
    assert_eq!(body["patternId"], "split");
    assert_eq!(body["coreCss"], "core");

    let (status, body) = get_json(
        app,
        "/api/resources/bundle?theme=999&pattern=missing&includeCore=0",
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["themeId"], "001");
    assert_eq!(body["patternId"], "split");
    assert_eq!(body["coreCss"], "");
}

#[tokio::test]
async fn snippet_route_returns_parsed_snippet() {
    let (_tree, state) = state("snippet");
    let (status, body) = get_json(router(state), "/api/resources/snippet?styleId=001").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["styleId"], "001");
    assert_eq!(body["title"], "Editorial");
    assert_eq!(body["componentHtml"], "<section>Hero</section>");
}

#[tokio::test]
async fn invalid_style_id_maps_to_400() {
    let (_tree, state) = state("invalid");
    let (status, body) = get_json(router(state), "/api/resources/snippet?styleId=nope").await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body, json!({ "error": "invalid resource identifier" }));
}

#[tokio::test]
async fn missing_block_maps_to_404() {
    let (_tree, state) = state("missing");
    let (status, body) = get_json(router(state), "/api/resources/snippet?styleId=076").await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, json!({ "error": "resource not found" }));
}

// ── Failure projection ──────────────────────────────────────────────────

struct FailingResources;

impl ResourceCatalogPort for FailingResources {
    fn catalog(&self) -> Result<ResourceCatalogPayload, ResourceError> {
        Err(ResourceError::ReadFailed(
            "boom at C:/secret/asset.css".to_string(),
        ))
    }

    fn bundle(
        &self,
        _theme_id: &str,
        _pattern_id: &str,
        _include_core: bool,
    ) -> Result<ResourceBundlePayload, ResourceError> {
        Err(ResourceError::ReadFailed("boom".to_string()))
    }

    fn snippet(&self, _style_id: &str) -> Result<StyleSnippetResult, ResourceError> {
        Err(ResourceError::ReadFailed("boom".to_string()))
    }
}

#[tokio::test]
async fn read_failures_map_to_500_without_leaking_details() {
    let tree = TempTree::new("failing");
    let app = router(AtelierState::new(
        Arc::new(FailingResources),
        projects(&tree),
        freelancer(&tree),
    ));
    let (status, body) = get_json(app, "/api/resources/catalog").await;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(body, json!({ "error": "resource unavailable" }));

    let rendered = body.to_string();
    assert!(!rendered.contains("boom"));
    assert!(!rendered.contains("secret"));
    assert!(!rendered.contains("asset.css"));
}
