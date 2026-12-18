//! AI gateway adapter over `nexus-providers` and `nexus-context`.
//!
//! Implements [`AiGateway`] without any direct HTTP client to a model
//! provider (ADR 0006):
//!
//! - the completion itself goes through
//!   [`NvidiaKimiClient`](nexus_providers::NvidiaKimiClient) of
//!   `nexus-providers`;
//! - the user prompt is passed through
//!   [`PromptPreprocessor`](nexus_context::PromptPreprocessor) of
//!   `nexus-context` before it is sent, so embedded structured blocks are
//!   compressed with the mandatory round-trip gate and prose is preserved;
//! - brand URLs are fetched through the injected
//!   [`BrandPageFetcher`] port (the reqwest adapter lives in
//!   [`crate::brand_fetch`]), never by this module.
//!
//! The synchronous port bridges to the async provider client by spawning the
//! request on the supplied Tokio handle and waiting for its result. Call it
//! from a blocking context (the server uses `spawn_blocking`); the wait is
//! bounded by the provider request timeout.
//!
//! Credentials, the base URL, and the model are injected configuration: they
//! are never hardcoded, and [`AiProviderConfig`] redacts the key in `Debug`.
//! Provider failures are mapped to [`AiError`] without raw upstream messages.

use std::fmt;
use std::sync::mpsc;
use std::sync::Arc;
use std::time::Duration;

use atelier_core::brand::digest_brand_page;
use atelier_core::model::studio::CreativeAgentResult;
use atelier_core::net_policy::{validate_brand_source, validate_compose_brief, BrandSource};
use atelier_core::ports::{
    AiError, AiGateway, BrandExtractRequest, BrandExtractResult, BrandFetchError, BrandPageFetcher,
    ComposeRequest,
};
use nexus_context::PromptPreprocessor;
use nexus_providers::{ChatMessage, NvidiaKimiClient, ProviderError};

/// Model used when the caller does not override it.
pub const DEFAULT_AI_MODEL: &str = nexus_providers::DEFAULT_KIMI_MODEL;

/// Timeout of one provider request, from sending to reading the whole reply.
pub const AI_REQUEST_TIMEOUT: Duration = Duration::from_secs(60);

/// Upper bound on how long the synchronous port waits for the provider task.
const COMPLETION_WAIT: Duration = Duration::from_secs(75);

/// Token budget of a creative-agent completion.
const COMPOSE_MAX_TOKENS: u32 = 2_048;

/// Token budget of a brand-extractor completion.
const BRAND_MAX_TOKENS: u32 = 1_024;

/// Catalog entries included in a compose prompt (the oracle slices to 80).
const MAX_CATALOG_ENTRIES: usize = 80;

/// Style entries included in a compose prompt (the oracle slices to 100).
const MAX_STYLE_ENTRIES: usize = 100;

/// Injected provider configuration of the AI gateway.
///
/// `api_key` is secret: the manual `Debug` prints `<redacted>` and the key is
/// only ever handed to the provider client.
#[derive(Clone, PartialEq, Eq)]
pub struct AiProviderConfig {
    api_key: String,
    base_url: String,
    model: String,
}

impl AiProviderConfig {
    /// Creates the configuration with the default model.
    pub fn new(api_key: impl Into<String>, base_url: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            base_url: base_url.into(),
            model: DEFAULT_AI_MODEL.to_string(),
        }
    }

    /// Overrides the model id.
    #[must_use]
    pub fn with_model(mut self, model: impl Into<String>) -> Self {
        let model = model.into();
        if !model.trim().is_empty() {
            self.model = model;
        }
        self
    }

    /// Configured model id.
    pub fn model(&self) -> &str {
        &self.model
    }

    /// Configured base URL.
    pub fn base_url(&self) -> &str {
        &self.base_url
    }
}

impl fmt::Debug for AiProviderConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AiProviderConfig")
            .field("api_key", &"<redacted>")
            .field("base_url", &self.base_url)
            .field("model", &self.model)
            .finish()
    }
}

/// One text completion behind the AI gateway, abstracted so the mapping logic
/// is testable without a network.
trait CompletionSource: Send + Sync {
    fn complete(&self, system: &str, user: &str, max_tokens: u32) -> Result<String, AiError>;
}

/// Production completion over [`NvidiaKimiClient`].
struct NvidiaCompletion {
    client: Arc<NvidiaKimiClient>,
    handle: tokio::runtime::Handle,
}

impl CompletionSource for NvidiaCompletion {
    fn complete(&self, system: &str, user: &str, max_tokens: u32) -> Result<String, AiError> {
        let messages = vec![
            ChatMessage::system(system.to_string()),
            ChatMessage::user(user.to_string()),
        ];
        let client = Arc::clone(&self.client);
        let (sender, receiver) = mpsc::sync_channel(1);
        self.handle.spawn(async move {
            let outcome = client.chat(&messages, Some(max_tokens)).await;
            // The receiver may be gone when the wait timed out.
            let _ = sender.send(outcome);
        });
        match receiver.recv_timeout(COMPLETION_WAIT) {
            Ok(Ok(outcome)) => Ok(outcome.content),
            Ok(Err(error)) => Err(map_provider_error(error)),
            Err(mpsc::RecvTimeoutError::Timeout) => Err(AiError::ProviderFailed(
                "the provider did not answer in time".to_string(),
            )),
            Err(mpsc::RecvTimeoutError::Disconnected) => Err(AiError::ProviderFailed(
                "the provider task ended unexpectedly".to_string(),
            )),
        }
    }
}

/// Maps a provider failure to the port error without upstream text.
fn map_provider_error(error: ProviderError) -> AiError {
    match error {
        ProviderError::InvalidBaseUrl(..) => AiError::NotConfigured,
        ProviderError::UpstreamStatus { status, .. } => {
            AiError::ProviderFailed(format!("upstream returned HTTP {status}"))
        }
        ProviderError::Transport(_) => {
            AiError::ProviderFailed("the provider could not be reached".to_string())
        }
        ProviderError::Decode(_) | ProviderError::EmptyChoices => AiError::InvalidResponse,
    }
}

/// Maps a brand-page fetch failure to the port error without upstream text.
fn map_fetch_error(error: BrandFetchError) -> AiError {
    match error {
        BrandFetchError::Unsupported(detail) | BrandFetchError::UnsafeUrl(detail) => {
            AiError::UnsafeUrl(detail)
        }
        BrandFetchError::RejectedStatus(status) => {
            AiError::SourceUnavailable(format!("the brand site answered HTTP {status}"))
        }
        BrandFetchError::Unreachable(_) => {
            AiError::SourceUnavailable("the brand site could not be reached".to_string())
        }
        BrandFetchError::InvalidContentType(_) => {
            AiError::SourceUnavailable("the brand site is not a text page".to_string())
        }
        BrandFetchError::TooLarge => {
            AiError::SourceUnavailable("the brand page is too large".to_string())
        }
        BrandFetchError::ReadFailed(_) => {
            AiError::SourceUnavailable("the brand page could not be read".to_string())
        }
    }
}

/// [`AiGateway`] backed by `nexus-providers` and `nexus-context`.
pub struct ProviderAiGateway {
    completion: Box<dyn CompletionSource>,
    preprocessor: PromptPreprocessor,
    brand_fetcher: Option<Arc<dyn BrandPageFetcher>>,
}

impl ProviderAiGateway {
    /// Builds the gateway from injected configuration.
    ///
    /// `handle` is the Tokio runtime that runs the provider request;
    /// `brand_fetcher` resolves brand URLs and may be omitted when only brand
    /// descriptions are expected (a URL then fails with
    /// [`AiError::NotConfigured`]).
    pub fn new(
        config: AiProviderConfig,
        handle: tokio::runtime::Handle,
        brand_fetcher: Option<Arc<dyn BrandPageFetcher>>,
    ) -> Self {
        let client = NvidiaKimiClient::new(config.api_key, config.base_url)
            .with_model(config.model)
            .with_timeout(AI_REQUEST_TIMEOUT);
        Self {
            completion: Box::new(NvidiaCompletion {
                client: Arc::new(client),
                handle,
            }),
            preprocessor: PromptPreprocessor::default(),
            brand_fetcher,
        }
    }

    #[cfg(test)]
    fn with_completion(
        completion: Box<dyn CompletionSource>,
        brand_fetcher: Option<Arc<dyn BrandPageFetcher>>,
    ) -> Self {
        Self {
            completion,
            preprocessor: PromptPreprocessor::default(),
            brand_fetcher,
        }
    }

    /// Resolves a brand input into the context text sent to the model.
    fn brand_context(&self, input: &str) -> Result<String, AiError> {
        match validate_brand_source(input)? {
            BrandSource::Text(text) => Ok(format!("Brand description: {text}")),
            BrandSource::Url(url) => {
                let fetcher = self.brand_fetcher.as_ref().ok_or(AiError::NotConfigured)?;
                let page = fetcher.fetch(&url).map_err(map_fetch_error)?;
                let digest = digest_brand_page(&page.body);
                let colors = if digest.colors.is_empty() {
                    "none explicit".to_string()
                } else {
                    digest.colors.join(", ")
                };
                Ok(format!(
                    "Analyzed URL: {}\nHTML title: {}\nMeta description: {}\nHEX colors found in HTML/CSS: {colors}\nContent excerpt: {}",
                    page.url, digest.title, digest.meta_description, digest.excerpt
                ))
            }
        }
    }
}

impl AiGateway for ProviderAiGateway {
    fn compose(&self, request: ComposeRequest) -> Result<CreativeAgentResult, AiError> {
        let brief = validate_compose_brief(&request.brief)?;
        let user = compose_user_prompt(&request, &brief);
        let user = self.preprocessor.preprocess(&user).text;
        let reply = self
            .completion
            .complete(COMPOSE_SYSTEM_PROMPT, &user, COMPOSE_MAX_TOKENS)?;
        parse_compose_result(&reply)
    }

    fn extract_brand(&self, request: BrandExtractRequest) -> Result<BrandExtractResult, AiError> {
        let context = self.brand_context(&request.input)?;
        let user = brand_user_prompt(&context, &request);
        let user = self.preprocessor.preprocess(&user).text;
        let reply = self
            .completion
            .complete(BRAND_SYSTEM_PROMPT, &user, BRAND_MAX_TOKENS)?;
        parse_brand_result(&reply)
    }
}

// ── Prompts ───────────────────────────────────────────────────────────

const COMPOSE_SYSTEM_PROMPT: &str = "\
You are the senior creative director of Atelier Digital. Turn the user's brief into one \
complete art direction and copywriting direction.

Reply with ONE JSON object and nothing else, using exactly these keys:
- \"productId\": one id from AVAILABLE CATALOG
- \"styleId\": one id from AVAILABLE VISUAL STYLES
- \"format\": one of \"web\", \"app\", \"editorial\", \"brandkit\", \"marketing\", \"system-doc\"
- \"marketingSubFormat\": one of \"poster-bundle\", \"etsy-banner\", \"brochure\", \
\"skincare-label\", \"business-card\", \"menu-calendar\"
- \"textEffect\": one of \"none\", \"shadow-3d\", \"outline\", \"arch\", \"double-layer\", \"metallic\"
- \"vectorAssetId\": one id from AVAILABLE VECTOR EMBLEMS
- \"brandName\", \"badge\", \"headline\", \"subheadline\", \"ctaPrimary\", \"ctaSecondary\", \
\"author\": short commercial copy
- \"moduleTitles\": exactly four short module titles
- \"rationale\": one or two sentences explaining the direction

Always pick real ids from the lists you are given. Write every user-facing string in \
neutral, professional Spanish with no regional slang, adapting the tone to the brief's \
sector. No filler.";

const BRAND_SYSTEM_PROMPT: &str = "\
You are a brand strategist in Atelier Digital's Brand Studio. From a brand description or \
from the digest of a public web page, synthesize one coherent brand identity.

Reply with ONE JSON object and nothing else, using exactly these keys:
- \"brandName\": a clean brand name
- \"tagline\": a short tagline
- \"primaryColor\" and \"secondaryColor\": valid, high-contrast \"#RRGGBB\" colors
- \"fontCollectionId\": one id from TYPOGRAPHIC COLLECTIONS
- \"recommendedStyleId\": one id from AVAILABLE VISUAL STYLES
- \"vectorAssetId\": one id from VECTOR EMBLEMS
- \"voiceNotes\": a short voice and tone note

Pick real ids from the lists you are given. Write every user-facing string in neutral, \
professional Spanish with no regional slang.";

/// Archetype of a catalog entry rendered as its wire string.
fn archetype_label(archetype: atelier_core::model::vector::LiveTemplateArchetype) -> String {
    serde_json::to_value(archetype)
        .ok()
        .and_then(|value| value.as_str().map(str::to_string))
        .unwrap_or_default()
}

fn compose_user_prompt(request: &ComposeRequest, brief: &str) -> String {
    let catalog = request
        .catalog_summary
        .iter()
        .take(MAX_CATALOG_ENTRIES)
        .map(|entry| {
            format!(
                "{}: {} ({}, {})",
                entry.id,
                entry.title,
                entry.niche,
                archetype_label(entry.default_archetype)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let styles = request
        .style_summary
        .iter()
        .take(MAX_STYLE_ENTRIES)
        .map(|entry| {
            format!(
                "{}: {} [{}, {}]",
                entry.id, entry.name, entry.category, entry.ticket_range
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "Brief: \"{brief}\"\nRequested flow: {}\n\nAVAILABLE CATALOG (ID: Title):\n{catalog}\n\nAVAILABLE VISUAL STYLES (ID: Name):\n{styles}\n\nAVAILABLE VECTOR EMBLEMS: {}",
        request.flow_id.as_deref().unwrap_or("custom"),
        request.vector_ids.join(", ")
    )
}

fn brand_user_prompt(context: &str, request: &BrandExtractRequest) -> String {
    let styles = request
        .style_summary
        .iter()
        .take(MAX_STYLE_ENTRIES)
        .map(|entry| format!("{}: {} [{}]", entry.id, entry.name, entry.category))
        .collect::<Vec<_>>()
        .join("\n");
    let fonts = request
        .font_collections
        .iter()
        .map(|font| format!("{}: {}", font.id, font.name))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "{context}\n\nAVAILABLE VISUAL STYLES:\n{styles}\n\nTYPOGRAPHIC COLLECTIONS: {fonts}\nVECTOR EMBLEMS: {}",
        request.vector_ids.join(", ")
    )
}

// ── Response parsing ─────────────────────────────────────────────────

/// The JSON object embedded in a model reply, tolerating a code fence and
/// surrounding prose.
fn extract_json_object(reply: &str) -> Option<&str> {
    let trimmed = reply.trim();
    let inner = strip_code_fence(trimmed).unwrap_or(trimmed).trim();
    let start = inner.find('{')?;
    let end = inner.rfind('}')?;
    (end > start).then(|| &inner[start..=end])
}

fn strip_code_fence(text: &str) -> Option<&str> {
    let rest = text.strip_prefix("```")?;
    let rest = rest
        .strip_prefix("json")
        .or_else(|| rest.strip_prefix("JSON"))
        .unwrap_or(rest);
    let rest = rest
        .strip_prefix("\r\n")
        .or_else(|| rest.strip_prefix('\n'))
        .unwrap_or(rest);
    let end = rest.rfind("```")?;
    Some(&rest[..end])
}

fn parse_compose_result(reply: &str) -> Result<CreativeAgentResult, AiError> {
    let json = extract_json_object(reply).ok_or(AiError::InvalidResponse)?;
    let mut result: CreativeAgentResult =
        serde_json::from_str(json).map_err(|_| AiError::InvalidResponse)?;
    result.product_id = result.product_id.trim().to_string();
    result.style_id = result.style_id.trim().to_string();
    result.vector_asset_id = result.vector_asset_id.trim().to_string();
    result.brand_name = result.brand_name.trim().to_string();
    result.headline = result.headline.trim().to_string();
    result.module_titles = result
        .module_titles
        .into_iter()
        .map(|title| title.trim().to_string())
        .filter(|title| !title.is_empty())
        .take(4)
        .collect();
    if result.product_id.is_empty()
        || result.style_id.is_empty()
        || result.vector_asset_id.is_empty()
        || result.brand_name.is_empty()
        || result.headline.is_empty()
        || result.module_titles.is_empty()
    {
        return Err(AiError::InvalidResponse);
    }
    Ok(result)
}

fn parse_brand_result(reply: &str) -> Result<BrandExtractResult, AiError> {
    let json = extract_json_object(reply).ok_or(AiError::InvalidResponse)?;
    let mut result: BrandExtractResult =
        serde_json::from_str(json).map_err(|_| AiError::InvalidResponse)?;
    result.brand_name = result.brand_name.trim().to_string();
    result.tagline = result.tagline.trim().to_string();
    result.primary_color = result.primary_color.trim().to_string();
    result.secondary_color = result.secondary_color.trim().to_string();
    result.font_collection_id = result.font_collection_id.trim().to_string();
    result.recommended_style_id = result.recommended_style_id.trim().to_string();
    result.vector_asset_id = result.vector_asset_id.trim().to_string();
    result.voice_notes = result.voice_notes.trim().to_string();
    if result.brand_name.is_empty()
        || result.font_collection_id.is_empty()
        || result.recommended_style_id.is_empty()
        || result.vector_asset_id.is_empty()
        || !atelier_core::tokens::is_hex_color(&result.primary_color)
        || !atelier_core::tokens::is_hex_color(&result.secondary_color)
    {
        return Err(AiError::InvalidResponse);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use atelier_core::model::vector::{
        LiveTemplateArchetype, MarketingSubFormat, TextEffectPreset,
    };
    use atelier_core::ports::{BrandStyleEntry, ComposeCatalogEntry, ComposeStyleEntry};

    use super::*;

    /// Completion stub: records the prompts and returns a scripted reply.
    struct MockCompletion {
        reply: Result<String, AiError>,
        prompts: Mutex<Vec<(String, String)>>,
    }

    impl MockCompletion {
        fn replying(reply: impl Into<String>) -> Arc<Self> {
            Arc::new(Self {
                reply: Ok(reply.into()),
                prompts: Mutex::new(Vec::new()),
            })
        }

        fn failing(error: AiError) -> Arc<Self> {
            Arc::new(Self {
                reply: Err(error),
                prompts: Mutex::new(Vec::new()),
            })
        }
    }

    impl CompletionSource for MockCompletion {
        fn complete(&self, system: &str, user: &str, _max_tokens: u32) -> Result<String, AiError> {
            self.prompts
                .lock()
                .unwrap()
                .push((system.to_string(), user.to_string()));
            self.reply.clone()
        }
    }

    /// The mock is shared with the gateway, which only holds the trait object.
    struct SharedCompletion(Arc<MockCompletion>);

    impl CompletionSource for SharedCompletion {
        fn complete(&self, system: &str, user: &str, max_tokens: u32) -> Result<String, AiError> {
            self.0.complete(system, user, max_tokens)
        }
    }

    fn gateway(mock: &Arc<MockCompletion>) -> ProviderAiGateway {
        ProviderAiGateway::with_completion(Box::new(SharedCompletion(Arc::clone(mock))), None)
    }

    fn compose_request() -> ComposeRequest {
        ComposeRequest {
            brief: "  Launch a skincare studio  ".to_string(),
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
                ticket_range: "EUR 1k-3k".to_string(),
            }],
            vector_ids: vec!["vec-atelier-crest".to_string()],
        }
    }

    const COMPOSE_REPLY: &str = r#"```json
{
  "productId": "021",
  "styleId": "001",
  "format": "brandkit",
  "marketingSubFormat": "poster-bundle",
  "textEffect": "none",
  "vectorAssetId": "vec-atelier-crest",
  "brandName": "Lunar",
  "badge": "New",
  "headline": "Skin, illuminated",
  "subheadline": "Rituals for every night",
  "ctaPrimary": "Shop now",
  "ctaSecondary": "Learn more",
  "author": "Atelier",
  "moduleTitles": ["01. Hero", "02. Ritual", "03. Proof", "04. Offer", "05. Extra"],
  "rationale": "A calm, nocturnal direction."
}
```"#;

    const BRAND_REPLY: &str = r##"Prose before.
{
  "brandName": " Lunar ",
  "tagline": "Night rituals",
  "primaryColor": "#112233",
  "secondaryColor": "#AABBCC",
  "fontCollectionId": "swiss-grotesk",
  "recommendedStyleId": "001",
  "vectorAssetId": "vec-atelier-crest",
  "voiceNotes": "Sober"
}
Prose after."##;

    #[test]
    fn compose_parses_a_fenced_reply_and_normalizes_it() {
        let mock = MockCompletion::replying(COMPOSE_REPLY);
        let result = gateway(&mock).compose(compose_request()).unwrap();
        assert_eq!(result.product_id, "021");
        assert_eq!(result.format, LiveTemplateArchetype::Brandkit);
        assert_eq!(
            result.marketing_sub_format,
            MarketingSubFormat::PosterBundle
        );
        assert_eq!(result.text_effect, TextEffectPreset::None);
        // At most four module titles.
        assert_eq!(result.module_titles.len(), 4);
    }

    #[test]
    fn compose_prompt_carries_the_brief_and_the_catalog() {
        let mock = MockCompletion::replying(COMPOSE_REPLY);
        gateway(&mock).compose(compose_request()).unwrap();
        let prompts = mock.prompts.lock().unwrap();
        let (system, user) = &prompts[0];
        assert!(system.contains("creative director"));
        assert!(user.contains("Launch a skincare studio"));
        assert!(user.contains("021: Brand Kit (Branding, brandkit)"));
        assert!(user.contains("001: Minimal [Editorial, EUR 1k-3k]"));
        assert!(user.contains("vec-atelier-crest"));
    }

    #[test]
    fn compose_rejects_an_empty_brief_without_calling_the_provider() {
        let mock = MockCompletion::replying(COMPOSE_REPLY);
        let mut request = compose_request();
        request.brief = "   ".to_string();
        assert!(matches!(
            gateway(&mock).compose(request),
            Err(AiError::InvalidRequest(_))
        ));
        assert!(mock.prompts.lock().unwrap().is_empty());
    }

    #[test]
    fn compose_maps_a_non_json_reply_to_invalid_response() {
        let mock = MockCompletion::replying("sorry, I cannot help with that");
        assert_eq!(
            gateway(&mock).compose(compose_request()).unwrap_err(),
            AiError::InvalidResponse
        );
    }

    #[test]
    fn compose_maps_a_missing_field_to_invalid_response() {
        let mock = MockCompletion::replying(r#"{"productId":"021"}"#);
        assert_eq!(
            gateway(&mock).compose(compose_request()).unwrap_err(),
            AiError::InvalidResponse
        );
    }

    #[test]
    fn compose_rejects_empty_identifiers() {
        let reply = COMPOSE_REPLY.replace("\"productId\": \"021\"", "\"productId\": \" \"");
        let mock = MockCompletion::replying(reply);
        assert_eq!(
            gateway(&mock).compose(compose_request()).unwrap_err(),
            AiError::InvalidResponse
        );
    }

    #[test]
    fn provider_failures_propagate_sanitized() {
        let mock = MockCompletion::failing(AiError::ProviderFailed(
            "upstream returned HTTP 502".to_string(),
        ));
        let error = gateway(&mock).compose(compose_request()).unwrap_err();
        assert_eq!(
            error,
            AiError::ProviderFailed("upstream returned HTTP 502".to_string())
        );
    }

    #[test]
    fn provider_errors_map_without_raw_upstream_text() {
        assert_eq!(
            map_provider_error(ProviderError::InvalidBaseUrl(
                "nope".to_string(),
                "bad".to_string()
            )),
            AiError::NotConfigured
        );
        assert_eq!(
            map_provider_error(ProviderError::UpstreamStatus {
                status: 429,
                body: "{\"error\":\"secret upstream detail\"}".to_string()
            }),
            AiError::ProviderFailed("upstream returned HTTP 429".to_string())
        );
        assert_eq!(
            map_provider_error(ProviderError::EmptyChoices),
            AiError::InvalidResponse
        );
    }

    #[test]
    fn brand_extract_parses_prose_wrapped_json() {
        let mock = MockCompletion::replying(BRAND_REPLY);
        let result = gateway(&mock)
            .extract_brand(BrandExtractRequest {
                input: "Café Lunar, tostado artesanal".to_string(),
                style_summary: vec![BrandStyleEntry {
                    id: "001".to_string(),
                    name: "Minimal".to_string(),
                    category: "Editorial".to_string(),
                }],
                font_collections: Vec::new(),
                vector_ids: Vec::new(),
            })
            .unwrap();
        assert_eq!(result.brand_name, "Lunar");
        assert_eq!(result.primary_color, "#112233");
    }

    #[test]
    fn brand_extract_rejects_invalid_colors() {
        let reply = BRAND_REPLY.replace("#112233", "not-a-color");
        let mock = MockCompletion::replying(reply);
        assert_eq!(
            gateway(&mock)
                .extract_brand(BrandExtractRequest {
                    input: "Lunar".to_string(),
                    style_summary: Vec::new(),
                    font_collections: Vec::new(),
                    vector_ids: Vec::new(),
                })
                .unwrap_err(),
            AiError::InvalidResponse
        );
    }

    #[test]
    fn brand_url_without_a_fetcher_is_not_configured() {
        let mock = MockCompletion::replying(BRAND_REPLY);
        assert_eq!(
            gateway(&mock)
                .extract_brand(BrandExtractRequest {
                    input: "https://example.com".to_string(),
                    style_summary: Vec::new(),
                    font_collections: Vec::new(),
                    vector_ids: Vec::new(),
                })
                .unwrap_err(),
            AiError::NotConfigured
        );
    }

    #[test]
    fn brand_url_is_fetched_through_the_port_and_digested() {
        struct MockFetcher;

        impl BrandPageFetcher for MockFetcher {
            fn fetch(
                &self,
                url: &atelier_core::net_policy::HttpUrl,
            ) -> Result<atelier_core::ports::FetchedBrandPage, BrandFetchError> {
                assert_eq!(url.host(), "example.com");
                Ok(atelier_core::ports::FetchedBrandPage {
                    url: url.as_str().to_string(),
                    content_type: "text/html".to_string(),
                    body: "<title>Lunar</title><meta name=\"description\" content=\"Night\">\
                           <p style=\"color:#112233\">Skin rituals</p>"
                        .to_string(),
                })
            }
        }

        let mock = MockCompletion::replying(BRAND_REPLY);
        let gateway = ProviderAiGateway::with_completion(
            Box::new(SharedCompletion(Arc::clone(&mock))),
            Some(Arc::new(MockFetcher)),
        );
        gateway
            .extract_brand(BrandExtractRequest {
                input: "https://example.com".to_string(),
                style_summary: Vec::new(),
                font_collections: Vec::new(),
                vector_ids: Vec::new(),
            })
            .unwrap();
        let prompts = mock.prompts.lock().unwrap();
        let user = &prompts[0].1;
        assert!(user.contains("Analyzed URL: https://example.com"), "{user}");
        assert!(user.contains("HTML title: Lunar"), "{user}");
        assert!(user.contains("#112233"), "{user}");
    }

    #[test]
    fn brand_url_fetch_failures_map_to_sanitized_errors() {
        struct FailingFetcher;

        impl BrandPageFetcher for FailingFetcher {
            fn fetch(
                &self,
                _url: &atelier_core::net_policy::HttpUrl,
            ) -> Result<atelier_core::ports::FetchedBrandPage, BrandFetchError> {
                Err(BrandFetchError::UnsafeUrl(
                    "the host is not a public address".to_string(),
                ))
            }
        }

        let mock = MockCompletion::replying(BRAND_REPLY);
        let gateway = ProviderAiGateway::with_completion(
            Box::new(SharedCompletion(Arc::clone(&mock))),
            Some(Arc::new(FailingFetcher)),
        );
        let error = gateway
            .extract_brand(BrandExtractRequest {
                input: "https://example.com".to_string(),
                style_summary: Vec::new(),
                font_collections: Vec::new(),
                vector_ids: Vec::new(),
            })
            .unwrap_err();
        assert!(matches!(error, AiError::UnsafeUrl(_)));
    }
}
