//! Router-level tests of the freelancer workspace routes.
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
    CalendarEventItem, CalendarEventType, ClientContact, ClientStage, HabitCategory, HabitItem,
    KanbanColumnId, KanbanPriority, KanbanTask,
};
use atelier_core::ports::{
    FreelancerRepository, ProjectRepository, ResourceCatalogPort, StoreError,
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
            "atelier-freelancer-routes-{label}-{}-{nanos}-{counter}",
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

/// Builds the router over a real SQLite workspace. The tuple order keeps the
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

fn client(id: &str) -> ClientContact {
    ClientContact {
        id: id.to_string(),
        name: "Valeria Sotomayor".to_string(),
        company: "Vanguard Academy".to_string(),
        email: "valeria@vanguard.edu".to_string(),
        phone: "+34 600 123 456".to_string(),
        stage: ClientStage::Active,
        deal_value_eur: 2850.0,
        service_interest: "Brand Kit + Workbook System".to_string(),
        notes: "notes".to_string(),
        last_contact_date: "2026-12-12".to_string(),
    }
}

fn task(id: &str) -> KanbanTask {
    KanbanTask {
        id: id.to_string(),
        title: "Maquetar Workbook".to_string(),
        description: "Estructurar módulos".to_string(),
        column_id: KanbanColumnId::InProgress,
        priority: KanbanPriority::High,
        client_name: "Valeria Sotomayor".to_string(),
        due_date: "2026-12-16".to_string(),
        estimated_hours: 12.0,
    }
}

fn habit(id: &str) -> HabitItem {
    HabitItem {
        id: id.to_string(),
        title: "Bloque de Deep Work".to_string(),
        category: HabitCategory::DeepWork,
        streak_count: 5.0,
        completed_dates: vec!["2026-12-18".to_string()],
        target_days_per_week: 5.0,
    }
}

fn event(id: &str) -> CalendarEventItem {
    CalendarEventItem {
        id: id.to_string(),
        title: "Kickoff Call".to_string(),
        date: "2026-12-18".to_string(),
        time: "10:00".to_string(),
        event_type: CalendarEventType::Meeting,
        client_name: "Valeria Sotomayor".to_string(),
        completed: true,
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

const COLLECTIONS: [&str; 4] = ["clients", "tasks", "habits", "calendar"];

fn route(collection: &str) -> String {
    format!("/api/atelier/freelancer/{collection}")
}

// ── Routes ─────────────────────────────────────────────────────────────

#[tokio::test]
async fn all_collections_default_to_empty() {
    let (_dir, state) = state("defaults");
    let app = router(state);

    for collection in COLLECTIONS {
        let (status, body) = call(app.clone(), Method::GET, &route(collection), None).await;
        assert_eq!(status, StatusCode::OK, "{collection}");
        assert_eq!(body, Some(json!([])), "{collection}");
    }
}

#[tokio::test]
async fn put_then_get_round_trips_each_collection() {
    let (_dir, state) = state("round-trip");
    let app = router(state);

    let clients = vec![client("cl-1"), client("cl-2")];
    let tasks = vec![task("tsk-1")];
    let habits = vec![habit("hab-1")];
    let events = vec![event("cal-1")];

    for (collection, payload) in [
        ("clients", serde_json::to_string(&clients).unwrap()),
        ("tasks", serde_json::to_string(&tasks).unwrap()),
        ("habits", serde_json::to_string(&habits).unwrap()),
        ("calendar", serde_json::to_string(&events).unwrap()),
    ] {
        // The documents use the Angular camelCase names.
        if collection == "clients" {
            assert!(payload.contains("\"dealValueEur\""), "{payload}");
        }

        let (status, body) =
            call(app.clone(), Method::PUT, &route(collection), Some(&payload)).await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{collection}");
        assert_eq!(body, None, "{collection}");
    }

    let (status, body) = call(app.clone(), Method::GET, &route("clients"), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, Some(serde_json::to_value(&clients).unwrap()));

    let (_, body) = call(app.clone(), Method::GET, &route("tasks"), None).await;
    assert_eq!(body, Some(serde_json::to_value(&tasks).unwrap()));

    let (_, body) = call(app.clone(), Method::GET, &route("habits"), None).await;
    assert_eq!(body, Some(serde_json::to_value(&habits).unwrap()));

    let (_, body) = call(app, Method::GET, &route("calendar"), None).await;
    let expected = serde_json::to_value(&events).unwrap();
    assert_eq!(body, Some(expected.clone()));
    // The event kind travels as `type`, like the Angular document.
    assert_eq!(expected[0]["type"], "meeting");
}

#[tokio::test]
async fn put_replaces_the_whole_collection() {
    let (_dir, state) = state("replace");
    let app = router(state);

    let first = serde_json::to_string(&vec![client("cl-1"), client("cl-2")]).unwrap();
    call(app.clone(), Method::PUT, &route("clients"), Some(&first)).await;

    let second = serde_json::to_string(&vec![client("cl-3")]).unwrap();
    let (status, _) = call(app.clone(), Method::PUT, &route("clients"), Some(&second)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (_, body) = call(app, Method::GET, &route("clients"), None).await;
    assert_eq!(
        body,
        Some(serde_json::to_value(vec![client("cl-3")]).unwrap())
    );
}

#[tokio::test]
async fn put_rejects_malformed_json() {
    let (_dir, state) = state("malformed");
    let app = router(state);

    for collection in COLLECTIONS {
        for payload in ["{not json", r#"[{"id": 1}]"#] {
            let (status, body) =
                call(app.clone(), Method::PUT, &route(collection), Some(payload)).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{collection}: {payload}");
            assert_eq!(
                body,
                Some(json!({ "error": "invalid payload" })),
                "{collection}: {payload}"
            );
        }
    }
}

// ── Failure projection ────────────────────────────────────────────────

struct FailingFreelancer;

impl FreelancerRepository for FailingFreelancer {
    fn clients(&self) -> Result<Vec<ClientContact>, StoreError> {
        Err(StoreError::ReadFailed(
            "boom at C:/secret/freelancer.sqlite".into(),
        ))
    }

    fn save_clients(&self, _clients: Vec<ClientContact>) -> Result<(), StoreError> {
        Err(StoreError::WriteFailed("boom".into()))
    }

    fn tasks(&self) -> Result<Vec<KanbanTask>, StoreError> {
        Err(StoreError::ReadFailed("boom".into()))
    }

    fn save_tasks(&self, _tasks: Vec<KanbanTask>) -> Result<(), StoreError> {
        Err(StoreError::WriteFailed("boom".into()))
    }

    fn habits(&self) -> Result<Vec<HabitItem>, StoreError> {
        Err(StoreError::ReadFailed("boom".into()))
    }

    fn save_habits(&self, _habits: Vec<HabitItem>) -> Result<(), StoreError> {
        Err(StoreError::WriteFailed("boom".into()))
    }

    fn calendar(&self) -> Result<Vec<CalendarEventItem>, StoreError> {
        Err(StoreError::ReadFailed("boom".into()))
    }

    fn save_calendar(&self, _events: Vec<CalendarEventItem>) -> Result<(), StoreError> {
        Err(StoreError::WriteFailed("boom".into()))
    }
}

#[tokio::test]
async fn storage_failures_map_to_500_without_leaking_details() {
    let dir = TempDir::new("failing");
    let resources: Arc<dyn ResourceCatalogPort> =
        Arc::new(FilesystemResourceCatalog::new(dir.root.join("aistudio")));
    let projects: Arc<dyn ProjectRepository> =
        Arc::new(SqliteProjectRepository::open(dir.root.join("atelier.sqlite")).unwrap());
    let app = router(AtelierState::new(
        resources,
        projects,
        Arc::new(FailingFreelancer),
    ));

    let (status, body) = call(app.clone(), Method::GET, &route("clients"), None).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(body, Some(json!({ "error": "storage unavailable" })));

    let rendered = body.unwrap().to_string();
    assert!(!rendered.contains("boom"));
    assert!(!rendered.contains("secret"));
    assert!(!rendered.contains("freelancer.sqlite"));

    let payload = serde_json::to_string(&vec![client("cl-1")]).unwrap();
    let (status, body) = call(app, Method::PUT, &route("clients"), Some(&payload)).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(body, Some(json!({ "error": "storage unavailable" })));
}
