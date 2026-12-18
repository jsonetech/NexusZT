//! Router-level tests of the AI routes.
//!
//! A mock [`AiGateway`] port backs the handlers, so no test touches a provider
//! or the network. Real SQLite adapters fill the other ports over a throwaway
//! directory, as in the growth route tests. Requests go through
//! `tower::ServiceExt::oneshot` with a `GrowthOwnerId` inserted into the
//! extensions, exactly like the gateway's authentication layer does.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::body::{to_bytes, Body};
use axum::http::{header, HeaderMap, Request, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use tower::ServiceExt;

use atelier_adapters::{
    FilesystemResourceCatalog, SqliteFreelancerRepository, SqliteProjectRepository,
};
use atelier_core::model::studio::CreativeAgentResult;
use atelier_core::model::vector::{LiveTemplateArchetype, MarketingSubFormat, TextEffectPreset};
use atelier_core::ports::{
    AiError, AiGateway, BrandExtractRequest, BrandExtractResult, ComposeRequest,
    FreelancerRepository, GrowthOwnerId, ProjectRepository, ResourceCatalogPort,
};
use atelier_server::{router, AtelierState, RateLimitPolicy, AI_BODY_LIMIT};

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
            "atelier-ai-routes-{label}-{}-{nanos}-{counter}",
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

// ── Mock AI port ────────────────────────────────────────────────────────

/// Behavior of the mock gateway for one route.
#[derive(Clone)]
enum Behavior {
    Succeed,
    Fail(AiError),
}

#[derive(Clone)]
struct MockAi {
    compose: Behavior,
    brand: Behavior,
}

impl MockAi {
    fn succeeding() -> Arc<Self> {
        Arc::new(Self {
            compose: Behavior::Succeed,
            brand: Behavior::Succeed,
        })
    }

    fn with_compose(behavior: Behavior) -> Arc<Self> {
        Arc::new(Self {
            compose: behavior,
            brand: Behavior::Succeed,
        })
    }

    fn with_brand(behavior: Behavior) -> Arc<Self> {
        Arc::new(Self {
            compose: Behavior::Succeed,
            brand: behavior,
        })
    }
}

impl AiGateway for MockAi {
    fn compose(&self, _request: ComposeRequest) -> Result<CreativeAgentResult, AiError> {
        match &self.compose {
            Behavior::Succeed => Ok(sample_agent_result()),
            Behavior::Fail(error) => Err(error.clone()),
        }
    }

    fn extract_brand(&self, _request: BrandExtractRequest) -> Result<BrandExtractResult, AiError> {
        match &self.brand {
            Behavior::Succeed => Ok(sample_brand_result()),
            Behavior::Fail(error) => Err(error.clone()),
        }
    }
}

// ── Harness ─────────────────────────────────────────────────────────────

struct Harness {
    _dir: TempDir,
    state: AtelierState,
}

fn harness(label: &str, ai: Option<Arc<dyn AiGateway>>) -> Harness {
    harness_with_limit(label, ai, RateLimitPolicy::default())
}

fn harness_with_limit(
    label: &str,
    ai: Option<Arc<dyn AiGateway>>,
    policy: RateLimitPolicy,
) -> Harness {
    let dir = TempDir::new(label);
    let resources: Arc<dyn ResourceCatalogPort> =
        Arc::new(FilesystemResourceCatalog::new(dir.root.join("aistudio")));
    let projects: Arc<dyn ProjectRepository> =
        Arc::new(SqliteProjectRepository::open(dir.root.join("atelier.sqlite")).unwrap());
    let freelancer: Arc<dyn FreelancerRepository> =
        Arc::new(SqliteFreelancerRepository::open(dir.root.join("freelancer.sqlite")).unwrap());
    let mut state = AtelierState::new(resources, projects, freelancer).with_ai_rate_limit(policy);
    if let Some(ai) = ai {
        state = state.with_ai(ai);
    }
    Harness { _dir: dir, state }
}

// ── Requests ────────────────────────────────────────────────────────────

fn owner() -> GrowthOwnerId {
    GrowthOwnerId::new("operator").unwrap()
}

fn post(uri: &str, body: &str) -> Request<Body> {
    let mut request = Request::builder()
        .method("POST")
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    request.extensions_mut().insert(owner());
    request
}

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

fn compose_body(brief: &str) -> String {
    json!({
        "brief": brief,
        "flowId": "flow-1",
        "catalogSummary": [{
            "id": "021",
            "title": "Brand Kit",
            "niche": "Branding",
            "defaultArchetype": "brandkit"
        }],
        "styleSummary": [{
            "id": "001",
            "name": "Minimal",
            "category": "Editorial",
            "ticketRange": "EUR 1k-3k"
        }],
        "vectorIds": ["vec-atelier-crest"]
    })
    .to_string()
}

fn brand_body(input: &str) -> String {
    json!({
        "input": input,
        "styleSummary": [{ "id": "001", "name": "Minimal", "category": "Editorial" }],
        "fontCollections": [{ "id": "swiss-grotesk", "name": "Swiss Grotesk" }],
        "vectorIds": ["vec-atelier-crest"]
    })
    .to_string()
}

// ── Compose ────────────────────────────────────────────────────────────

#[tokio::test]
async fn compose_without_an_ai_gateway_is_503() {
    let harness = harness("compose-503", None);
    let (status, _, bytes) = send(
        router(harness.state),
        post("/api/agent/compose", &compose_body("Launch a studio")),
    )
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(json_body(&bytes)["error"], "AI provider is not configured");
}

#[tokio::test]
async fn compose_rejects_an_empty_brief_with_400() {
    let harness = harness("compose-400", Some(MockAi::succeeding()));
    let (status, _, bytes) = send(
        router(harness.state),
        post("/api/agent/compose", &compose_body("   ")),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(json_body(&bytes)["error"], "invalid AI request");
}

#[tokio::test]
async fn compose_rejects_malformed_json_with_400() {
    let harness = harness("compose-json", Some(MockAi::succeeding()));
    let (status, _, bytes) = send(
        router(harness.state),
        post("/api/agent/compose", "{not json"),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(json_body(&bytes)["error"], "invalid request body");
}

#[tokio::test]
async fn compose_returns_the_agent_result() {
    let harness = harness("compose-200", Some(MockAi::succeeding()));
    let (status, _, bytes) = send(
        router(harness.state),
        post(
            "/api/agent/compose",
            &compose_body("Launch a skincare studio"),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let body = json_body(&bytes);
    assert_eq!(body["productId"], "021");
    assert_eq!(body["format"], "brandkit");
    assert_eq!(body["moduleTitles"].as_array().unwrap().len(), 4);
}

#[tokio::test]
async fn compose_maps_not_configured_to_503() {
    let harness = harness(
        "compose-not-configured",
        Some(MockAi::with_compose(Behavior::Fail(AiError::NotConfigured))),
    );
    let (status, _, _) = send(
        router(harness.state),
        post("/api/agent/compose", &compose_body("Launch")),
    )
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
}

// ── Brand extract ─────────────────────────────────────────────────────

#[tokio::test]
async fn brand_extract_without_an_ai_gateway_is_503() {
    let harness = harness("brand-503", None);
    let (status, _, bytes) = send(
        router(harness.state),
        post("/api/brand/extract", &brand_body("Café Lunar")),
    )
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(json_body(&bytes)["error"], "AI provider is not configured");
}

#[tokio::test]
async fn brand_extract_rejects_an_empty_input_with_400() {
    let harness = harness("brand-400", Some(MockAi::succeeding()));
    let (status, _, bytes) = send(
        router(harness.state),
        post("/api/brand/extract", &brand_body("  ")),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(json_body(&bytes)["error"], "invalid AI request");
}

#[tokio::test]
async fn brand_extract_returns_the_brand_result() {
    let harness = harness("brand-200", Some(MockAi::succeeding()));
    let (status, _, bytes) = send(
        router(harness.state),
        post(
            "/api/brand/extract",
            &brand_body("Café Lunar, tostado artesanal"),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let body = json_body(&bytes);
    assert_eq!(body["brandName"], "Lunar");
    assert_eq!(body["primaryColor"], "#112233");
}

#[tokio::test]
async fn brand_extract_rejects_an_unsafe_url_with_422() {
    for input in [
        "http://127.0.0.1/",
        "http://169.254.169.254/latest/meta-data/",
        "http://[::1]/",
        "http://user:pass@example.com/",
        "file:///etc/passwd",
    ] {
        let harness = harness("brand-422", Some(MockAi::succeeding()));
        let (status, _, bytes) = send(
            router(harness.state),
            post("/api/brand/extract", &brand_body(input)),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{input}");
        assert_eq!(
            json_body(&bytes)["error"],
            "brand source URL is not allowed"
        );
    }
}

#[tokio::test]
async fn brand_extract_maps_unfetchable_sources_to_422() {
    let harness = harness(
        "brand-unfetchable",
        Some(MockAi::with_brand(Behavior::Fail(
            AiError::SourceUnavailable("the brand site answered HTTP 403".to_string()),
        ))),
    );
    let (status, _, bytes) = send(
        router(harness.state),
        post("/api/brand/extract", &brand_body("https://example.com")),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(json_body(&bytes)["error"], "brand source could not be read");
}

// ── Sanitization ──────────────────────────────────────────────────────

#[tokio::test]
async fn upstream_failures_are_sanitized() {
    const SECRET: &str = "sk-live-SECRET-TOKEN";
    let harness = harness(
        "sanitize",
        Some(MockAi::with_compose(Behavior::Fail(
            AiError::ProviderFailed(format!("Authorization: Bearer {SECRET} rejected")),
        ))),
    );
    let (status, _, bytes) = send(
        router(harness.state),
        post("/api/agent/compose", &compose_body("Launch")),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    let body = json_body(&bytes);
    assert_eq!(body["error"], "AI provider request failed");
    let text = String::from_utf8(bytes).unwrap();
    assert!(!text.contains(SECRET), "{text}");
    assert!(!text.contains("Authorization"), "{text}");
}

// ── Rate limiting ─────────────────────────────────────────────────────

#[tokio::test]
async fn ai_routes_are_rate_limited_per_owner_with_retry_after() {
    let harness = harness_with_limit(
        "rate-limit",
        Some(MockAi::succeeding()),
        RateLimitPolicy::new(2, Duration::from_secs(60)),
    );
    let app = router(harness.state);
    for _ in 0..2 {
        let (status, _, _) = send(
            app.clone(),
            post("/api/agent/compose", &compose_body("Launch")),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
    }
    let (status, headers, bytes) = send(
        app.clone(),
        post("/api/agent/compose", &compose_body("Launch")),
    )
    .await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(json_body(&bytes)["error"], "too many requests");
    let retry_after = headers
        .get(header::RETRY_AFTER)
        .and_then(|value| value.to_str().ok())
        .expect("Retry-After header");
    let seconds: u64 = retry_after.parse().expect("Retry-After is seconds");
    assert!((1..=60).contains(&seconds), "{seconds}");

    // The same owner shares the budget across both AI routes.
    let (status, _, _) = send(app, post("/api/brand/extract", &brand_body("Café Lunar"))).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn different_owners_have_independent_budgets() {
    let harness = harness_with_limit(
        "rate-limit-owners",
        Some(MockAi::succeeding()),
        RateLimitPolicy::new(1, Duration::from_secs(60)),
    );
    let app = router(harness.state);
    let mut other = post("/api/agent/compose", &compose_body("Launch"));
    other
        .extensions_mut()
        .insert(GrowthOwnerId::new("other").unwrap());

    let (status, _, _) = send(
        app.clone(),
        post("/api/agent/compose", &compose_body("Launch")),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, _) = send(
        app.clone(),
        post("/api/agent/compose", &compose_body("Launch")),
    )
    .await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    let (status, _, _) = send(app, other).await;
    assert_eq!(status, StatusCode::OK);
}

// ── Body cap ─────────────────────────────────────────────────────────

#[tokio::test]
async fn ai_bodies_are_capped() {
    let harness = harness("body-cap", Some(MockAi::succeeding()));
    let oversized = "a".repeat(AI_BODY_LIMIT + 1);
    let (status, _, _) = send(
        router(harness.state),
        post(
            "/api/agent/compose",
            &json!({ "brief": oversized }).to_string(),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
}

// ── Fixtures ─────────────────────────────────────────────────────────

fn sample_agent_result() -> CreativeAgentResult {
    CreativeAgentResult {
        product_id: "021".to_string(),
        style_id: "001".to_string(),
        format: LiveTemplateArchetype::Brandkit,
        marketing_sub_format: MarketingSubFormat::PosterBundle,
        text_effect: TextEffectPreset::None,
        vector_asset_id: "vec-atelier-crest".to_string(),
        brand_name: "Lunar".to_string(),
        badge: "New".to_string(),
        headline: "Skin, illuminated".to_string(),
        subheadline: "Rituals for every night".to_string(),
        cta_primary: "Shop now".to_string(),
        cta_secondary: "Learn more".to_string(),
        author: "Atelier".to_string(),
        module_titles: vec![
            "01. Hero".to_string(),
            "02. Ritual".to_string(),
            "03. Proof".to_string(),
            "04. Offer".to_string(),
        ],
        rationale: "A calm, nocturnal direction.".to_string(),
    }
}

fn sample_brand_result() -> BrandExtractResult {
    BrandExtractResult {
        brand_name: "Lunar".to_string(),
        tagline: "Night rituals".to_string(),
        primary_color: "#112233".to_string(),
        secondary_color: "#AABBCC".to_string(),
        font_collection_id: "swiss-grotesk".to_string(),
        recommended_style_id: "001".to_string(),
        vector_asset_id: "vec-atelier-crest".to_string(),
        voice_notes: "Sober".to_string(),
    }
}
