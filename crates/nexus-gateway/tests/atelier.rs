//! Integration tests of the Atelier surface mounted by the gateway.
//!
//! The real SQLite adapters back the routers over a throwaway database, and
//! requests go through the assembled `build_router` (public growth endpoints
//! before the Bearer layer, everything else inside it). No request sets the
//! owner extension itself: the gateway's owner middleware must supply it from
//! its configuration.

use std::fs;
use std::path::PathBuf;

use axum::body::{to_bytes, Body};
use axum::http::{header, HeaderMap, Request, StatusCode};
use axum::Router;
use nexus_core::config::Config;
use nexus_gateway::atelier::{AiProviderSettings, AtelierRuntime, AtelierSettings};
use nexus_gateway::{build_router, AppState};
use serde_json::Value;
use tower::ServiceExt;

use atelier_adapters::SqliteGrowthRepository;
use atelier_core::ports::{GrowthOwnerId, GrowthRepository};

const TOKEN: &str = "secret";
const ORIGIN: &str = "https://creator.example";

// ── Harness ─────────────────────────────────────────────────────────────

struct Harness {
    _dir: tempfile::TempDir,
    db_path: PathBuf,
    state: AppState,
}

/// A gateway with the Atelier surface mounted over a temp database.
fn harness(owner: &str, origins: &[&str]) -> Harness {
    let dir = tempfile::tempdir().expect("temp dir");
    let asset_root = dir.path().join("aistudio");
    fs::create_dir_all(&asset_root).expect("asset root");
    let db_path = dir.path().join("atelier.db");

    let settings = AtelierSettings::new(
        &asset_root,
        &db_path,
        owner,
        origins.iter().map(|origin| (*origin).to_owned()).collect(),
    )
    .expect("settings");
    let runtime = AtelierRuntime::open(settings).expect("atelier runtime");

    let mut config = Config::default();
    config.gateway.token = TOKEN.to_owned();
    Harness {
        _dir: dir,
        db_path,
        state: AppState::new(config).with_atelier(runtime),
    }
}

impl Harness {
    fn router(&self) -> Router {
        build_router(self.state.clone())
    }

    /// Registers a site directly through the growth port, as another
    /// connection to the same database.
    fn seed_site(&self, owner: &str, site: &str) {
        let repository = SqliteGrowthRepository::open(&self.db_path).expect("growth repository");
        let owner = GrowthOwnerId::new(owner).expect("owner");
        repository
            .register_site(&owner, site, "Seeded")
            .expect("site registered");
    }
}

// ── Requests ────────────────────────────────────────────────────────────

fn request(method: &str, uri: &str, token: Option<&str>) -> Request<Body> {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    builder.body(Body::empty()).expect("request")
}

fn post(uri: &str, body: &str, origin: Option<&str>) -> Request<Body> {
    let mut builder = Request::builder()
        .method("POST")
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json");
    if let Some(origin) = origin {
        builder = builder.header(header::ORIGIN, origin);
    }
    builder.body(Body::from(body.to_owned())).expect("request")
}

fn post_authorized(uri: &str, body: &str) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri(uri)
        .header(header::AUTHORIZATION, format!("Bearer {TOKEN}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_owned()))
        .expect("request")
}

async fn send(app: Router, request: Request<Body>) -> (StatusCode, HeaderMap, Vec<u8>) {
    let response = app.oneshot(request).await.expect("response");
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    (status, headers, bytes.to_vec())
}

fn json_body(bytes: &[u8]) -> Value {
    serde_json::from_slice(bytes).expect("JSON body")
}

fn header(headers: &HeaderMap, name: header::HeaderName) -> Option<&str> {
    headers.get(name).and_then(|value| value.to_str().ok())
}

// ── Public routes ───────────────────────────────────────────────────────

#[tokio::test]
async fn public_growth_routes_are_reachable_without_a_bearer_token() {
    let harness = harness("operator", &[]);
    harness.seed_site("operator", "site-a");
    let app = harness.router();

    // No Authorization header: a website beacons its page view.
    let (status, _, bytes) = send(
        app.clone(),
        post(
            "/api/growth/collect",
            r#"{"siteId":"site-a","eventName":"page_view","path":"/"}"#,
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let body = json_body(&bytes);
    assert_eq!(body["ok"], true);
    assert_eq!(body["quality"], "human");

    // No Authorization header: the site loads its tracker.
    let (status, _, bytes) = send(
        app.clone(),
        request("GET", "/api/growth/tracker.js?siteId=site-a", None),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let script = String::from_utf8(bytes).expect("JavaScript is UTF-8");
    assert!(script.contains("AtelierGrowth"), "{script}");
    // The tracker origin is not configured, so the script uses a relative
    // endpoint: it works when the tracker is served from the same origin.
    assert!(script.contains("/api/growth/collect"), "{script}");

    // An unknown site is a 404, still without any token.
    let (status, _, bytes) = send(
        app,
        post(
            "/api/growth/collect",
            r#"{"siteId":"site-x","eventName":"page_view"}"#,
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(json_body(&bytes)["error"], "growth site not found");
}

// ── Protected routes ────────────────────────────────────────────────────

#[tokio::test]
async fn protected_growth_routes_require_the_bearer_token() {
    let harness = harness("operator", &[]);
    harness.seed_site("operator", "site-a");
    let app = harness.router();

    for (method, uri) in [
        ("GET", "/api/growth/report?siteId=site-a&range=all"),
        ("DELETE", "/api/growth/events?siteId=site-a"),
        ("GET", "/api/growth/sites"),
        ("POST", "/api/growth/sites"),
    ] {
        let (status, _, _) = send(app.clone(), request(method, uri, None)).await;
        assert_eq!(
            status,
            StatusCode::UNAUTHORIZED,
            "{method} {uri} without a token"
        );

        let (status, _, _) = send(app.clone(), request(method, uri, Some("wrong"))).await;
        assert_eq!(
            status,
            StatusCode::UNAUTHORIZED,
            "{method} {uri} with a wrong token"
        );

        if method != "POST" {
            let (status, _, _) = send(app.clone(), request(method, uri, Some(TOKEN))).await;
            assert_ne!(
                status,
                StatusCode::UNAUTHORIZED,
                "{method} {uri} with the right token"
            );
        }
    }
}

#[tokio::test]
async fn the_configured_owner_scopes_the_protected_growth_routes() {
    let harness = harness("operator", &[]);
    harness.seed_site("operator", "owned");
    harness.seed_site("intruder", "foreign");
    let app = harness.router();

    let (status, _, _) = send(
        app.clone(),
        request(
            "GET",
            "/api/growth/report?siteId=owned&range=all",
            Some(TOKEN),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // Somebody else's site answers exactly like a missing one.
    let (status, _, bytes) = send(
        app.clone(),
        request(
            "GET",
            "/api/growth/report?siteId=foreign&range=all",
            Some(TOKEN),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(json_body(&bytes)["error"], "growth site not found");

    let (status, _, _) = send(
        app.clone(),
        request("DELETE", "/api/growth/events?siteId=foreign", Some(TOKEN)),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // A site registered through HTTP is owned by the configured owner.
    let (status, _, _) = send(
        app.clone(),
        post_authorized(
            "/api/growth/sites",
            r#"{"siteId":"registered","label":"Registered"}"#,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, _, bytes) = send(app, request("GET", "/api/growth/sites", Some(TOKEN))).await;
    assert_eq!(status, StatusCode::OK);
    let sites = json_body(&bytes);
    let registered = sites
        .as_array()
        .expect("site list")
        .iter()
        .find(|site| site["siteId"] == "registered")
        .expect("registered site is listed");
    assert_eq!(registered["ownerId"], "operator");
}

#[tokio::test]
async fn freelancer_routes_stay_protected_and_served() {
    let harness = harness("operator", &[]);
    let app = harness.router();

    let (status, _, _) = send(
        app.clone(),
        request("GET", "/api/atelier/freelancer/clients", None),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _, bytes) = send(
        app,
        request("GET", "/api/atelier/freelancer/clients", Some(TOKEN)),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json_body(&bytes), serde_json::json!([]));
}

// ── CORS ────────────────────────────────────────────────────────────────

#[tokio::test]
async fn public_growth_cors_is_an_exact_allowlist() {
    let harness = harness("operator", &[ORIGIN]);
    harness.seed_site("operator", "site-a");
    let app = harness.router();

    // Allowlisted origin: echoed exactly on the collector.
    let (status, headers, _) = send(
        app.clone(),
        post(
            "/api/growth/collect",
            r#"{"siteId":"site-a"}"#,
            Some(ORIGIN),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(
        header(&headers, header::ACCESS_CONTROL_ALLOW_ORIGIN),
        Some(ORIGIN)
    );

    // Allowlisted origin: echoed exactly on the tracker.
    let mut tracker = request("GET", "/api/growth/tracker.js?siteId=site-a", None);
    tracker
        .headers_mut()
        .insert(header::ORIGIN, ORIGIN.parse().expect("origin"));
    let (status, headers, _) = send(app.clone(), tracker).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        header(&headers, header::ACCESS_CONTROL_ALLOW_ORIGIN),
        Some(ORIGIN)
    );

    // Any other origin gets no CORS header at all, not even `*`.
    let (status, headers, _) = send(
        app.clone(),
        post(
            "/api/growth/collect",
            r#"{"siteId":"site-a"}"#,
            Some("https://evil.example"),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(header(&headers, header::ACCESS_CONTROL_ALLOW_ORIGIN), None);
    assert_eq!(header(&headers, header::VARY), Some("Origin"));

    // The preflight advertises only the allowlisted origin.
    let preflight = Request::builder()
        .method("OPTIONS")
        .uri("/api/growth/collect")
        .header(header::ORIGIN, ORIGIN)
        .header(header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
        .body(Body::empty())
        .expect("request");
    let (status, headers, _) = send(app.clone(), preflight).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(
        header(&headers, header::ACCESS_CONTROL_ALLOW_ORIGIN),
        Some(ORIGIN)
    );

    // The owner-scoped routes emit no CORS header, allowlisted origin or not.
    let mut report = request(
        "GET",
        "/api/growth/report?siteId=site-a&range=all",
        Some(TOKEN),
    );
    report
        .headers_mut()
        .insert(header::ORIGIN, ORIGIN.parse().expect("origin"));
    let (status, headers, _) = send(app, report).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(header(&headers, header::ACCESS_CONTROL_ALLOW_ORIGIN), None);
}

// ── AI routes ──────────────────────────────────────────────────────────

#[tokio::test]
async fn ai_routes_stay_protected_and_answer_503_when_unconfigured() {
    let harness = harness("operator", &[]);
    let app = harness.router();

    for uri in ["/api/agent/compose", "/api/brand/extract"] {
        let (status, _, _) = send(app.clone(), request("POST", uri, None)).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{uri} without a token");

        let (status, _, bytes) = send(app.clone(), post_authorized(uri, "{}")).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{uri} without AI");
        assert_eq!(json_body(&bytes)["error"], "AI provider is not configured");
    }
}

#[tokio::test]
async fn a_configured_ai_provider_is_attached_to_the_runtime() {
    let dir = tempfile::tempdir().expect("temp dir");
    let asset_root = dir.path().join("aistudio");
    fs::create_dir_all(&asset_root).expect("asset root");
    let settings = AtelierSettings::new(
        &asset_root,
        dir.path().join("atelier.db"),
        "operator",
        Vec::new(),
    )
    .expect("settings")
    .with_ai_provider(AiProviderSettings::new(
        "nvapi-test",
        "https://integrate.api.nvidia.com/v1",
    ));
    let runtime = AtelierRuntime::open(settings).expect("runtime");
    assert!(runtime.state().ai().is_some(), "the AI port is configured");
}

// ── Startup ────────────────────────────────────────────────────────────

#[test]
fn an_invalid_growth_owner_fails_startup() {
    let dir = tempfile::tempdir().expect("temp dir");
    let too_long = "a".repeat(GrowthOwnerId::MAX_LEN + 1);
    let err = AtelierSettings::new(
        dir.path().join("aistudio"),
        dir.path().join("atelier.db"),
        &too_long,
        Vec::new(),
    )
    .expect_err("the owner must be rejected");
    assert!(
        format!("{err:#}").contains("ATELIER_GROWTH_OWNER"),
        "{err:#}"
    );
}

#[test]
fn a_missing_database_directory_is_created_and_shared() {
    let dir = tempfile::tempdir().expect("temp dir");
    let asset_root = dir.path().join("aistudio");
    fs::create_dir_all(&asset_root).expect("asset root");
    let db_path = dir.path().join("nested").join("atelier.db");

    let settings =
        AtelierSettings::new(&asset_root, &db_path, "operator", Vec::new()).expect("settings");
    let runtime = AtelierRuntime::open(settings).expect("runtime");

    assert!(db_path.is_file(), "{} was opened", db_path.display());
    assert_eq!(runtime.owner().as_str(), "operator");
    let state = runtime.state();
    assert!(state.growth().is_some(), "growth is configured");
}
