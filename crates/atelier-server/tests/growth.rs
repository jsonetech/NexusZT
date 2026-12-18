//! Router-level tests of the growth analytics routes.
//!
//! A real SQLite growth adapter backs the handlers over a throwaway database.
//! Requests go through `tower::ServiceExt::oneshot`, responses are decoded
//! with `axum::body::to_bytes`.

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
    FreelancerRepository, GrowthRepository, ProjectRepository, ResourceCatalogPort,
};
use atelier_server::{router, AtelierState};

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

// ── Router ──────────────────────────────────────────────────────────────

fn state(label: &str) -> (TempDir, Router) {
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
        .with_growth(growth, vec![ORIGIN.to_string()]);
    (dir, router(state))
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

async fn report_of(app: Router, site: &str) -> Value {
    let (status, _, bytes) = send(
        app,
        get(&format!("/api/growth/report?siteId={site}&range=all")),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    json_body(&bytes)
}

// ── Collect ────────────────────────────────────────────────────────────

#[tokio::test]
async fn collect_accepts_json_and_text_plain() {
    let (_dir, app) = state("collect");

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

    let summary = report_of(app, "site-a").await;
    assert_eq!(summary["totalEvents"], 2.0);
    assert_eq!(summary["eventCounts"]["page_view"], 1);
}

#[tokio::test]
async fn collect_accepts_an_empty_body_as_defaults() {
    let (_dir, app) = state("empty");
    let (status, _, bytes) = send(
        app.clone(),
        post("/api/growth/collect", "application/json", ""),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(json_body(&bytes)["quality"], "human");

    let summary = report_of(app, "atelier-default").await;
    assert_eq!(summary["totalEvents"], 1.0);
    assert_eq!(summary["recentEvents"][0]["eventName"], "page_view");
}

#[tokio::test]
async fn collect_rejects_malformed_json() {
    let (_dir, app) = state("invalid");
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
    let (_dir, app) = state("limit");
    let body = format!(
        r#"{{"siteId":"site-a","path":"/{}"}}"#,
        "a".repeat(70 * 1024)
    );
    let (status, _, _) = send(app, post("/api/growth/collect", "text/plain", &body)).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
}

#[tokio::test]
async fn collect_sanitizes_and_classifies_the_payload() {
    let (_dir, app) = state("sanitize");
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
    let summary = report_of(app, "atelier-default").await;
    assert_eq!(summary["totalEvents"], 1.0);
    assert_eq!(summary["recentEvents"][0]["eventName"], "page_view");
    assert_eq!(summary["recentEvents"][0]["path"], "/");
    assert_eq!(summary["recentEvents"][0]["botCategory"], "Search Crawler");
    assert!(summary["recentEvents"][0].get("statusCode").is_none());
}

// ── Report ────────────────────────────────────────────────────────────

#[tokio::test]
async fn report_returns_the_aggregated_shape() {
    let (_dir, app) = state("report");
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
        get("/api/growth/report?siteId=site-a&range=all&quality=all"),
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
    let (_dir, app) = state("defaults");
    let (status, _, bytes) = send(app, get("/api/growth/report")).await;
    assert_eq!(status, StatusCode::OK);
    let summary = json_body(&bytes);
    assert_eq!(summary["siteId"], "atelier-default");
    assert_eq!(summary["range"], "30d");
    assert_eq!(summary["quality"], "all");
}

// ── Delete ────────────────────────────────────────────────────────────

#[tokio::test]
async fn delete_clears_only_the_requested_site() {
    let (_dir, app) = state("delete");
    for body in [
        r#"{"siteId":"site-a","eventName":"page_view","path":"/"}"#,
        r#"{"siteId":"site-b","eventName":"page_view","path":"/"}"#,
    ] {
        let (status, _, _) = send(
            app.clone(),
            post("/api/growth/collect", "application/json", body),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
    }

    let (status, _, bytes) = send(app.clone(), delete("/api/growth/events?siteId=site-a")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json_body(&bytes), json!({ "ok": true, "siteId": "site-a" }));

    assert_eq!(report_of(app.clone(), "site-a").await["totalEvents"], 0.0);
    assert_eq!(report_of(app, "site-b").await["totalEvents"], 1.0);
}

// ── Tracker ──────────────────────────────────────────────────────────

#[tokio::test]
async fn tracker_serves_javascript_with_allowlisted_cors() {
    let (_dir, app) = state("tracker");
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

// ── CORS ─────────────────────────────────────────────────────────────

#[tokio::test]
async fn collect_preflight_returns_204_with_the_allowlist() {
    let (_dir, app) = state("preflight");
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
    let (_dir, app) = state("collect-cors");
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
async fn report_and_delete_never_emit_cors_headers() {
    let (_dir, app) = state("no-cors");

    let (status, headers, _) = send(
        app.clone(),
        get_with_origin("/api/growth/report?siteId=site-a", ORIGIN),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(header(&headers, header::ACCESS_CONTROL_ALLOW_ORIGIN), None);

    let (status, headers, _) = send(
        app,
        delete_with_origin("/api/growth/events?siteId=site-a", ORIGIN),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(header(&headers, header::ACCESS_CONTROL_ALLOW_ORIGIN), None);
}

// ── Mounting ─────────────────────────────────────────────────────────

#[tokio::test]
async fn growth_routes_are_absent_without_the_growth_port() {
    let dir = TempDir::new("unmounted");
    let resources: Arc<dyn ResourceCatalogPort> =
        Arc::new(FilesystemResourceCatalog::new(dir.root.join("aistudio")));
    let projects: Arc<dyn ProjectRepository> =
        Arc::new(SqliteProjectRepository::open(dir.root.join("atelier.sqlite")).unwrap());
    let freelancer: Arc<dyn FreelancerRepository> =
        Arc::new(SqliteFreelancerRepository::open(dir.root.join("freelancer.sqlite")).unwrap());
    let app = router(AtelierState::new(resources, projects, freelancer));

    let (status, _, _) = send(app.clone(), get("/api/growth/report")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _, _) = send(app, post("/api/growth/collect", "application/json", "{}")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
