//! Router-level tests of the growth analytics routes.
//!
//! A real SQLite growth adapter backs the handlers over a throwaway database.
//! Requests go through `tower::ServiceExt::oneshot`, responses are decoded
//! with `axum::body::to_bytes`.
//!
//! The public collector/tracker are exercised without any owner extension; the
//! owner-scoped routes get a `GrowthOwnerId` inserted into the request
//! extensions, exactly like the gateway's auth layer will do.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::body::{to_bytes, Body};
use axum::http::{header, HeaderMap, Method, Request, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use tower::ServiceExt;

use atelier_adapters::{
    FilesystemResourceCatalog, SqliteFreelancerRepository, SqliteGrowthRepository,
    SqliteProjectRepository,
};
use atelier_core::ports::{
    FreelancerRepository, GrowthOwnerId, GrowthRepository, ProjectRepository, ResourceCatalogPort,
};
use atelier_server::{all_routes, public_router, router, AtelierState};

const ORIGIN: &str = "https://creator.example";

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
            "atelier-growth-routes-{label}-{}-{nanos}-{counter}",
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

// ── Harness ─────────────────────────────────────────────────────────────

/// One throwaway growth deployment: the state, and the same port handle so a
/// test can seed sites without going through HTTP.
struct Harness {
    _dir: TempDir,
    state: AtelierState,
    growth: Arc<dyn GrowthRepository>,
}

fn harness(label: &str) -> Harness {
    let dir = TempDir::new(label);
    let resources: Arc<dyn ResourceCatalogPort> =
        Arc::new(FilesystemResourceCatalog::new(dir.root.join("aistudio")));
    let projects: Arc<dyn ProjectRepository> =
        Arc::new(SqliteProjectRepository::open(dir.root.join("atelier.sqlite")).unwrap());
    let freelancer: Arc<dyn FreelancerRepository> =
        Arc::new(SqliteFreelancerRepository::open(dir.root.join("freelancer.sqlite")).unwrap());
    let growth: Arc<dyn GrowthRepository> = Arc::new(
        SqliteGrowthRepository::open_with_options(dir.root.join("growth.sqlite"), 2500, ORIGIN)
            .unwrap(),
    );
    let state = AtelierState::new(resources, projects, freelancer)
        .with_growth(growth.clone(), vec![ORIGIN.to_string()]);
    Harness {
        _dir: dir,
        state,
        growth,
    }
}

/// State without the growth port, used to prove the routes stay unmounted.
fn state_without_growth(label: &str) -> (TempDir, AtelierState) {
    let dir = TempDir::new(label);
    let resources: Arc<dyn ResourceCatalogPort> =
        Arc::new(FilesystemResourceCatalog::new(dir.root.join("aistudio")));
    let projects: Arc<dyn ProjectRepository> =
        Arc::new(SqliteProjectRepository::open(dir.root.join("atelier.sqlite")).unwrap());
    let freelancer: Arc<dyn FreelancerRepository> =
        Arc::new(SqliteFreelancerRepository::open(dir.root.join("freelancer.sqlite")).unwrap());
    (dir, AtelierState::new(resources, projects, freelancer))
}

fn owner_id(id: &str) -> GrowthOwnerId {
    GrowthOwnerId::new(id).unwrap()
}

/// Registers a site directly through the port, returning its owner.
fn seed(h: &Harness, owner: &str, site: &str) -> GrowthOwnerId {
    let owner = owner_id(owner);
    h.growth.register_site(&owner, site, "Seeded").unwrap();
    owner
}

// ── Helpers ────────────────────────────────────────────────────────────

async fn send(app: Router, request: Request<Body>) -> (StatusCode, HeaderMap, Vec<u8>) {
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, headers, bytes.to_vec())
}

fn json_body(bytes: &[u8]) -> Value {
    serde_json::from_slice(bytes).unwrap()
}

/// Inserts the owner extension the gateway's auth layer provides.
fn with_owner(mut request: Request<Body>, owner: &GrowthOwnerId) -> Request<Body> {
    request.extensions_mut().insert(owner.clone());
    request
}

fn get(uri: &str) -> Request<Body> {
    Request::builder().uri(uri).body(Body::empty()).unwrap()
}

fn get_with_origin(uri: &str, origin: &str) -> Request<Body> {
    Request::builder()
        .uri(uri)
        .header(header::ORIGIN, origin)
        .body(Body::empty())
        .unwrap()
}

fn delete(uri: &str) -> Request<Body> {
    Request::builder()
        .method(Method::DELETE)
        .uri(uri)
        .body(Body::empty())
        .unwrap()
}

fn delete_with_origin(uri: &str, origin: &str) -> Request<Body> {
    Request::builder()
        .method(Method::DELETE)
        .uri(uri)
        .header(header::ORIGIN, origin)
        .body(Body::empty())
        .unwrap()
}

fn post(uri: &str, content_type: &str, body: &str) -> Request<Body> {
    Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header(header::CONTENT_TYPE, content_type)
        .body(Body::from(body.to_string()))
        .unwrap()
}

fn post_json(uri: &str, body: &str) -> Request<Body> {
    post(uri, "application/json", body)
}

fn post_with_origin(uri: &str, content_type: &str, body: &str, origin: &str) -> Request<Body> {
    Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::ORIGIN, origin)
        .body(Body::from(body.to_string()))
        .unwrap()
}

fn options_with_origin(uri: &str, origin: &str) -> Request<Body> {
    Request::builder()
        .method(Method::OPTIONS)
        .uri(uri)
        .header(header::ORIGIN, origin)
        .header(header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
        .body(Body::empty())
        .unwrap()
}

fn header(headers: &HeaderMap, name: header::HeaderName) -> Option<&str> {
    headers.get(name).and_then(|value| value.to_str().ok())
}

/// Registers a site through the protected HTTP route.
async fn register(
    app: Router,
    owner: &GrowthOwnerId,
    site: &str,
    label: &str,
) -> (StatusCode, Value) {
    let body = json!({ "siteId": site, "label": label }).to_string();
    let (status, _, bytes) = send(
        app,
        with_owner(post_json("/api/growth/sites", &body), owner),
    )
    .await;
    let value = if bytes.is_empty() {
        Value::Null
    } else {
        json_body(&bytes)
    };
    (status, value)
}

/// Requests one site's report as `owner`.
async fn report(app: Router, owner: &GrowthOwnerId, site: &str) -> (StatusCode, Value) {
    let (status, _, bytes) = send(
        app,
        with_owner(
            get(&format!("/api/growth/report?siteId={site}&range=all")),
            owner,
        ),
    )
    .await;
    let value = if bytes.is_empty() {
        Value::Null
    } else {
        json_body(&bytes)
    };
    (status, value)
}

/// `DELETE /api/growth/events?siteId` as `owner`.
async fn clear_events(app: Router, owner: &GrowthOwnerId, site: &str) -> StatusCode {
    let (status, _, _) = send(
        app,
        with_owner(delete(&format!("/api/growth/events?siteId={site}")), owner),
    )
    .await;
    status
}

/// `DELETE /api/growth/sites/{site}` as `owner`.
async fn delete_site(app: Router, owner: &GrowthOwnerId, site: &str) -> StatusCode {
    let (status, _, _) = send(
        app,
        with_owner(delete(&format!("/api/growth/sites/{site}")), owner),
    )
    .await;
    status
}

/// Collects one simple event through the public route.
async fn collect_page_view(app: Router, site: &str) -> StatusCode {
    let body = format!(r#"{{"siteId":"{site}","eventName":"page_view","path":"/"}}"#);
    let (status, _, _) = send(app, post("/api/growth/collect", "application/json", &body)).await;
    status
}

// ── Collect ────────────────────────────────────────────────────────────

#[tokio::test]
async fn collect_accepts_json_and_text_plain_without_an_owner() {
    let h = harness("collect");
    let owner = seed(&h, "owner-a", "site-a");
    let app = all_routes(h.state.clone());

    let (status, _, bytes) = send(
        app.clone(),
        post(
            "/api/growth/collect",
            "application/json",
            r#"{"siteId":"site-a","eventName":"page_view","path":"/"}"#,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let body = json_body(&bytes);
    assert_eq!(body["ok"], true);
    assert_eq!(body["quality"], "human");
    assert_eq!(body["id"].as_str().unwrap().len(), 12);

    // `navigator.sendBeacon` sends the JSON as text/plain.
    let (status, _, _) = send(
        app.clone(),
        post(
            "/api/growth/collect",
            "text/plain",
            r#"{"siteId":"site-a","eventName":"purchase","path":"/gracias"}"#,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, summary) = report(app, &owner, "site-a").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(summary["totalEvents"], 2.0);
    assert_eq!(summary["eventCounts"]["page_view"], 1);
}

#[tokio::test]
async fn collect_accepts_an_empty_body_as_defaults() {
    let h = harness("empty");
    let owner = seed(&h, "owner-a", "atelier-default");
    let app = all_routes(h.state.clone());

    let (status, _, bytes) = send(
        app.clone(),
        post("/api/growth/collect", "application/json", ""),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(json_body(&bytes)["quality"], "human");

    let (status, summary) = report(app, &owner, "atelier-default").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(summary["totalEvents"], 1.0);
    assert_eq!(summary["recentEvents"][0]["eventName"], "page_view");
}

#[tokio::test]
async fn collect_rejects_malformed_json() {
    let h = harness("invalid");
    let app = all_routes(h.state.clone());
    let (status, _, bytes) =
        send(app, post("/api/growth/collect", "text/plain", "{not json")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        json_body(&bytes),
        json!({ "error": "invalid event payload" })
    );
}

#[tokio::test]
async fn collect_rejects_bodies_over_the_64kb_limit() {
    let h = harness("limit");
    let app = all_routes(h.state.clone());
    let body = format!(
        r#"{{"siteId":"site-a","path":"/{}"}}"#,
        "a".repeat(70 * 1024)
    );
    let (status, _, _) = send(app, post("/api/growth/collect", "text/plain", &body)).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
}

#[tokio::test]
async fn collect_rejects_unknown_sites_with_404() {
    let h = harness("unknown");
    let app = all_routes(h.state.clone());

    let (status, _, bytes) = send(
        app,
        post(
            "/api/growth/collect",
            "application/json",
            r#"{"siteId":"site-x","eventName":"page_view","path":"/"}"#,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(
        json_body(&bytes),
        json!({ "error": "growth site not found" })
    );
}

#[tokio::test]
async fn collect_sanitizes_and_classifies_the_payload() {
    let h = harness("sanitize");
    let owner = seed(&h, "owner-a", "atelier-default");
    let app = all_routes(h.state.clone());

    let (status, _, bytes) = send(
        app.clone(),
        post(
            "/api/growth/collect",
            "application/json",
            r#"{"siteId":"x","eventName":"bad name","path":"javascript:alert(1)","botHint":"crawler","statusCode":700}"#,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(json_body(&bytes)["quality"], "bot");

    // The invalid site id falls back to the default; the status 700 is dropped.
    let (status, summary) = report(app, &owner, "atelier-default").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(summary["totalEvents"], 1.0);
    assert_eq!(summary["recentEvents"][0]["eventName"], "page_view");
    assert_eq!(summary["recentEvents"][0]["path"], "/");
    assert_eq!(summary["recentEvents"][0]["botCategory"], "Search Crawler");
    assert!(summary["recentEvents"][0].get("statusCode").is_none());
}

// ── Report ────────────────────────────────────────────────────────────

#[tokio::test]
async fn report_returns_the_aggregated_shape() {
    let h = harness("report");
    let owner = seed(&h, "owner-a", "site-a");
    let app = all_routes(h.state.clone());

    for body in [
        r#"{"siteId":"site-a","eventName":"page_view","path":"/","utmSource":"instagram","utmMedium":"organic_social","utmCampaign":"q4"}"#,
        r#"{"siteId":"site-a","eventName":"purchase","path":"/gracias","utmSource":"instagram","utmMedium":"organic_social","utmCampaign":"q4"}"#,
        r#"{"siteId":"site-a","eventName":"page_view","path":"/api/probe","botHint":"scraper"}"#,
    ] {
        let (status, _, _) = send(
            app.clone(),
            post("/api/growth/collect", "application/json", body),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
    }

    let (status, _, bytes) = send(
        app,
        with_owner(
            get("/api/growth/report?siteId=site-a&range=all&quality=all"),
            &owner,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let summary = json_body(&bytes);
    assert_eq!(summary["siteId"], "site-a");
    assert_eq!(summary["range"], "all");
    assert_eq!(summary["quality"], "all");
    assert_eq!(summary["totalEvents"], 3.0);
    assert_eq!(summary["humanEvents"], 2.0);
    assert_eq!(summary["botEvents"], 1.0);
    assert_eq!(summary["uniquePaths"], 3.0);
    assert_eq!(summary["channels"][0]["name"], "Social");
    assert_eq!(summary["botCategories"][0]["name"], "Headless / Scraper");
    assert_eq!(summary["utmTable"][0]["campaign"], "q4");
    assert_eq!(summary["utmTable"][0]["conversionPct"], 50.0);
    assert!(summary["recentEvents"].is_array());
    assert!(summary["webmasterIssues"].is_array());
    assert!(summary["eventCounts"].is_object());
}

#[tokio::test]
async fn report_defaults_its_query_parameters() {
    let h = harness("defaults");
    let owner = seed(&h, "owner-a", "atelier-default");
    let app = all_routes(h.state.clone());

    let (status, _, bytes) = send(app, with_owner(get("/api/growth/report"), &owner)).await;
    assert_eq!(status, StatusCode::OK);
    let summary = json_body(&bytes);
    assert_eq!(summary["siteId"], "atelier-default");
    assert_eq!(summary["range"], "30d");
    assert_eq!(summary["quality"], "all");
}

// ── Delete ────────────────────────────────────────────────────────────

#[tokio::test]
async fn delete_clears_only_the_requested_site() {
    let h = harness("delete");
    let owner = seed(&h, "owner-a", "site-a");
    seed(&h, "owner-a", "site-b");
    let app = all_routes(h.state.clone());

    assert_eq!(
        collect_page_view(app.clone(), "site-a").await,
        StatusCode::CREATED
    );
    assert_eq!(
        collect_page_view(app.clone(), "site-b").await,
        StatusCode::CREATED
    );

    let (status, _, bytes) = send(
        app.clone(),
        with_owner(delete("/api/growth/events?siteId=site-a"), &owner),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(bytes.is_empty());

    let (_, summary) = report(app.clone(), &owner, "site-a").await;
    assert_eq!(summary["totalEvents"], 0.0);
    let (_, summary) = report(app, &owner, "site-b").await;
    assert_eq!(summary["totalEvents"], 1.0);
}

// ── Sites ────────────────────────────────────────────────────────────

#[tokio::test]
async fn sites_register_list_and_delete_for_the_owner() {
    let h = harness("sites");
    let owner_a = owner_id("owner-a");
    let owner_b = owner_id("owner-b");
    let app = all_routes(h.state.clone());

    let (status, body) = register(app.clone(), &owner_a, "site-a", "Site A").await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body, json!({ "siteId": "site-a", "label": "Site A" }));

    let (status, _, bytes) =
        send(app.clone(), with_owner(get("/api/growth/sites"), &owner_a)).await;
    assert_eq!(status, StatusCode::OK);
    let sites = json_body(&bytes);
    assert_eq!(sites.as_array().unwrap().len(), 1);
    assert_eq!(sites[0]["siteId"], "site-a");
    assert_eq!(sites[0]["label"], "Site A");

    // Another owner sees an empty list, not somebody else's sites.
    let (status, _, bytes) =
        send(app.clone(), with_owner(get("/api/growth/sites"), &owner_b)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json_body(&bytes), json!([]));

    // ... and cannot delete them.
    assert_eq!(
        delete_site(app.clone(), &owner_b, "site-a").await,
        StatusCode::NOT_FOUND
    );

    let (status, _, bytes) = send(
        app.clone(),
        with_owner(delete("/api/growth/sites/site-a"), &owner_a),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(bytes.is_empty());

    let (_, _, bytes) = send(app, with_owner(get("/api/growth/sites"), &owner_a)).await;
    assert_eq!(json_body(&bytes), json!([]));
}

#[tokio::test]
async fn duplicate_site_registration_is_409() {
    let h = harness("duplicate");
    let owner_a = owner_id("owner-a");
    let owner_b = owner_id("owner-b");
    let app = all_routes(h.state.clone());

    let (status, _) = register(app.clone(), &owner_a, "site-a", "Site A").await;
    assert_eq!(status, StatusCode::CREATED);

    // Same owner and even another owner: the site id is unique globally.
    for owner in [&owner_a, &owner_b] {
        let (status, body) = register(app.clone(), owner, "site-a", "Again").await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body, json!({ "error": "growth site already exists" }));
    }
}

#[tokio::test]
async fn owner_isolation_keeps_data_and_hides_foreign_sites() {
    let h = harness("isolation");
    let owner_a = owner_id("owner-a");
    let owner_b = owner_id("owner-b");
    let app = all_routes(h.state.clone());

    let (status, _) = register(app.clone(), &owner_a, "site-a", "Site A").await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(
        collect_page_view(app.clone(), "site-a").await,
        StatusCode::CREATED
    );

    let (status, summary) = report(app.clone(), &owner_a, "site-a").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(summary["totalEvents"], 1.0);

    // A non-owner gets the same answer as for a missing site.
    let (status, body) = report(app.clone(), &owner_b, "site-a").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, json!({ "error": "growth site not found" }));

    // A non-owner cannot clear the events...
    assert_eq!(
        clear_events(app.clone(), &owner_b, "site-a").await,
        StatusCode::NOT_FOUND
    );
    // ... and the data survives.
    let (_, summary) = report(app.clone(), &owner_a, "site-a").await;
    assert_eq!(summary["totalEvents"], 1.0);

    // The owner clears its own events.
    assert_eq!(
        clear_events(app.clone(), &owner_a, "site-a").await,
        StatusCode::NO_CONTENT
    );
    let (_, summary) = report(app.clone(), &owner_a, "site-a").await;
    assert_eq!(summary["totalEvents"], 0.0);

    // A non-owner cannot delete the site; the owner still lists it.
    assert_eq!(
        delete_site(app.clone(), &owner_b, "site-a").await,
        StatusCode::NOT_FOUND
    );
    let (_, _, bytes) = send(app.clone(), with_owner(get("/api/growth/sites"), &owner_a)).await;
    assert_eq!(json_body(&bytes).as_array().unwrap().len(), 1);

    // Once the owner deletes it, collection answers 404.
    assert_eq!(
        delete_site(app.clone(), &owner_a, "site-a").await,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        collect_page_view(app, "site-a").await,
        StatusCode::NOT_FOUND
    );
}

// ── Tracker ──────────────────────────────────────────────────────────

#[tokio::test]
async fn tracker_serves_javascript_with_allowlisted_cors() {
    let h = harness("tracker");
    seed(&h, "owner-a", "site-a");
    let app = public_router(h.state.clone());

    let (status, headers, bytes) = send(
        app.clone(),
        get_with_origin("/api/growth/tracker.js?siteId=site-a", ORIGIN),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        header(&headers, header::CONTENT_TYPE),
        Some("application/javascript; charset=utf-8")
    );
    assert_eq!(header(&headers, header::CACHE_CONTROL), Some("no-store"));
    assert_eq!(
        header(&headers, header::ACCESS_CONTROL_ALLOW_ORIGIN),
        Some(ORIGIN)
    );
    let script = String::from_utf8(bytes).unwrap();
    assert!(script.contains("var SITE_ID=\"site-a\";"));
    assert!(script.contains(&format!("var ENDPOINT=\"{ORIGIN}/api/growth/collect\";")));

    // A disallowed origin gets the script but no CORS grant.
    let (status, headers, _) = send(
        app,
        get_with_origin(
            "/api/growth/tracker.js?siteId=site-a",
            "https://evil.example",
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(header(&headers, header::ACCESS_CONTROL_ALLOW_ORIGIN), None);
    assert_eq!(header(&headers, header::VARY), Some("Origin"));
}

#[tokio::test]
async fn tracker_unknown_site_is_404() {
    let h = harness("tracker-unknown");
    let app = public_router(h.state.clone());

    let (status, _, bytes) = send(app, get("/api/growth/tracker.js?siteId=site-a")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(
        json_body(&bytes),
        json!({ "error": "growth site not found" })
    );
}

// ── CORS ─────────────────────────────────────────────────────────────

#[tokio::test]
async fn collect_preflight_returns_204_with_the_allowlist() {
    let h = harness("preflight");
    let app = public_router(h.state.clone());

    let (status, headers, bytes) = send(
        app.clone(),
        options_with_origin("/api/growth/collect", ORIGIN),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(bytes.is_empty());
    assert_eq!(
        header(&headers, header::ACCESS_CONTROL_ALLOW_ORIGIN),
        Some(ORIGIN)
    );
    assert_eq!(
        header(&headers, header::ACCESS_CONTROL_ALLOW_METHODS),
        Some("POST, OPTIONS")
    );
    assert_eq!(
        header(&headers, header::ACCESS_CONTROL_ALLOW_HEADERS),
        Some("Content-Type")
    );

    let (status, headers, _) = send(
        app,
        options_with_origin("/api/growth/collect", "https://evil.example"),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(header(&headers, header::ACCESS_CONTROL_ALLOW_ORIGIN), None);
}

#[tokio::test]
async fn collect_post_echoes_only_an_allowlisted_origin() {
    let h = harness("collect-cors");
    seed(&h, "owner-a", "site-a");
    let app = public_router(h.state.clone());
    let body = r#"{"siteId":"site-a","eventName":"page_view","path":"/"}"#;

    let (status, headers, _) = send(
        app.clone(),
        post_with_origin("/api/growth/collect", "application/json", body, ORIGIN),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(
        header(&headers, header::ACCESS_CONTROL_ALLOW_ORIGIN),
        Some(ORIGIN)
    );

    let (status, headers, _) = send(
        app,
        post_with_origin(
            "/api/growth/collect",
            "application/json",
            body,
            "https://evil.example",
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(header(&headers, header::ACCESS_CONTROL_ALLOW_ORIGIN), None);
}

#[tokio::test]
async fn owner_scoped_routes_never_emit_cors_headers() {
    let h = harness("no-cors");
    let owner = seed(&h, "owner-a", "site-a");
    let app = all_routes(h.state.clone());

    let (status, headers, _) = send(
        app.clone(),
        with_owner(
            get_with_origin("/api/growth/report?siteId=site-a", ORIGIN),
            &owner,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(header(&headers, header::ACCESS_CONTROL_ALLOW_ORIGIN), None);

    let (status, headers, _) = send(
        app,
        with_owner(
            delete_with_origin("/api/growth/events?siteId=site-a", ORIGIN),
            &owner,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(header(&headers, header::ACCESS_CONTROL_ALLOW_ORIGIN), None);
}

// ── Mounting and ownership wiring ────────────────────────────────────

#[tokio::test]
async fn public_routes_require_no_owner_and_protected_routes_do() {
    let h = harness("split");
    let owner = seed(&h, "owner-a", "site-a");

    let public = public_router(h.state.clone());
    let (status, _, _) = send(
        public.clone(),
        post(
            "/api/growth/collect",
            "application/json",
            r#"{"siteId":"site-a"}"#,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    // Protected routes are not mounted on the public router.
    let (status, _, _) = send(public, get("/api/growth/report?siteId=site-a")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let protected = router(h.state.clone());
    // Public routes are not mounted on the protected router.
    let (status, _, _) = send(
        protected.clone(),
        post(
            "/api/growth/collect",
            "application/json",
            r#"{"siteId":"site-a"}"#,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _, _) = send(
        protected,
        with_owner(get("/api/growth/report?siteId=site-a"), &owner),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn protected_growth_routes_without_the_owner_extension_answer_500() {
    let h = harness("no-owner");
    let app = all_routes(h.state.clone());

    // axum's `ExtensionRejection`: a protected handler reached outside the
    // auth layer is a wiring bug (500), never a client error and never a panic.
    for request in [
        get("/api/growth/sites"),
        post_json("/api/growth/sites", r#"{"siteId":"site-a"}"#),
        get("/api/growth/report?siteId=site-a"),
        delete("/api/growth/events?siteId=site-a"),
        delete("/api/growth/sites/site-a"),
    ] {
        let (status, _, _) = send(app.clone(), request).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    }
}

#[tokio::test]
async fn growth_routes_are_absent_without_the_growth_port() {
    let (_dir, state) = state_without_growth("unmounted");

    let public = public_router(state.clone());
    let (status, _, _) = send(
        public.clone(),
        post("/api/growth/collect", "application/json", "{}"),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _, _) = send(public, get("/api/growth/tracker.js?siteId=site-a")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let protected = router(state);
    let (status, _, _) = send(
        protected.clone(),
        with_owner(get("/api/growth/report"), &owner_id("owner-a")),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _, _) = send(
        protected,
        with_owner(get("/api/growth/sites"), &owner_id("owner-a")),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
