//! Design-system catalog sources for the studio.
//!
//! The studio reads resources through [`CatalogSource`], a narrow port with
//! three reads: the catalog index, one CSS bundle, and one style snippet. Two
//! adapters implement it:
//!
//! - [`StaticCatalogSource`] holds injected data for server rendering and tests.
//! - [`HttpCatalogSource`] reads the `/api/resources/*` endpoints over an
//!   injected [`CatalogTransport`] and caches successful bodies in memory.
//!
//! Errors are reduced to [`CatalogError`] before leaving an adapter. Its message
//! is safe to show in the UI: raw server bodies, paths, status codes, and
//! transport diagnostics never cross this boundary.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};

use atelier_core::model::catalog::{
    CompatibilityMatch, InfoproductTemplate, LicenseTier, StrategicBundle, VisualStyle,
};
use atelier_core::model::resource::{
    ResourceBundlePayload, ResourceCatalogPayload, StyleSnippetResult,
};
use leptos::prelude::*;
use serde::de::DeserializeOwned;

/// Path of the catalog index endpoint.
pub const CATALOG_PATH: &str = "/api/resources/catalog";

/// Path of the CSS bundle endpoint, before its query string.
pub const BUNDLE_PATH: &str = "/api/resources/bundle";

/// Path of the style snippet endpoint, before its query string.
pub const SNIPPET_PATH: &str = "/api/resources/snippet";

/// Failure of one catalog read, already reduced to a UI-safe category.
///
/// The variants deliberately carry no server body, path, or status text. The
/// display message is what the studio shows to the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogError {
    /// The catalog service could not be reached.
    Transport,
    /// The catalog service answered with a non-success status.
    Status,
    /// The response body was not the expected JSON.
    Parse,
    /// The response has not arrived yet.
    Pending,
}

impl CatalogError {
    /// Short message safe to show in the UI.
    pub fn user_message(self) -> &'static str {
        match self {
            Self::Transport => "The catalog service is unreachable.",
            Self::Status => "The catalog service returned an error.",
            Self::Parse => "The catalog response could not be read.",
            Self::Pending => "The catalog is still loading.",
        }
    }
}

impl std::fmt::Display for CatalogError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.user_message())
    }
}

/// Read-only source of design-system resources used by the studio.
///
/// `Send + Sync` keeps it usable as `Arc<dyn CatalogSource>` inside Leptos
/// context. `bundle` and `snippet` are optional reads: a source that only
/// serves the catalog index keeps their default `None`.
pub trait CatalogSource: Send + Sync {
    /// Returns the catalog index of themes, patterns, and core layers.
    fn catalog(&self) -> Result<ResourceCatalogPayload, CatalogError>;

    /// Returns the CSS bundle of one theme and pattern pair, when available.
    fn bundle(
        &self,
        theme_id: &str,
        pattern_id: &str,
        include_core: bool,
    ) -> Result<Option<ResourceBundlePayload>, CatalogError> {
        let _ = (theme_id, pattern_id, include_core);
        Ok(None)
    }

    /// Returns the component snippet of one style, when available.
    fn snippet(&self, style_id: &str) -> Result<Option<StyleSnippetResult>, CatalogError> {
        let _ = style_id;
        Ok(None)
    }

    /// Returns the product catalog served by this source.
    ///
    /// Optional extension of the design-system port: the HTTP source serves no
    /// products, so its default is empty and the catalog view keeps its
    /// explicit empty state. A host that owns product data overrides it.
    fn products(&self) -> Vec<InfoproductTemplate> {
        Vec::new()
    }

    /// Returns the visual-style atlas served by this source.
    ///
    /// Optional extension with the same contract as [`Self::products`].
    fn styles(&self) -> Vec<VisualStyle> {
        Vec::new()
    }

    /// Returns the product-style compatibility matrix served by this source.
    fn compatibility_matrix(&self) -> Vec<CompatibilityMatch> {
        Vec::new()
    }

    /// Returns the strategic bundles served by this source.
    fn bundles(&self) -> Vec<StrategicBundle> {
        Vec::new()
    }

    /// Returns the commercial license tiers served by this source.
    fn license_tiers(&self) -> Vec<LicenseTier> {
        Vec::new()
    }
}

/// Shared handle stored in Leptos context.
pub type SharedCatalogSource = Arc<dyn CatalogSource>;

/// In-memory source for server rendering and tests.
///
/// It is built only from data injected by the caller; it never reaches for
/// fixtures of another crate or for the network.
#[derive(Debug, Clone)]
pub struct StaticCatalogSource {
    catalog: ResourceCatalogPayload,
    bundle: Option<ResourceBundlePayload>,
    snippet: Option<StyleSnippetResult>,
    products: Vec<InfoproductTemplate>,
    styles: Vec<VisualStyle>,
    compatibility_matrix: Vec<CompatibilityMatch>,
    bundles: Vec<StrategicBundle>,
    license_tiers: Vec<LicenseTier>,
}

impl StaticCatalogSource {
    /// Creates a source that serves `catalog`.
    pub fn new(catalog: ResourceCatalogPayload) -> Self {
        Self {
            catalog,
            bundle: None,
            snippet: None,
            products: Vec::new(),
            styles: Vec::new(),
            compatibility_matrix: Vec::new(),
            bundles: Vec::new(),
            license_tiers: Vec::new(),
        }
    }

    /// Adds the bundle served by [`CatalogSource::bundle`].
    pub fn with_bundle(mut self, bundle: ResourceBundlePayload) -> Self {
        self.bundle = Some(bundle);
        self
    }

    /// Adds the snippet served by [`CatalogSource::snippet`].
    pub fn with_snippet(mut self, snippet: StyleSnippetResult) -> Self {
        self.snippet = Some(snippet);
        self
    }

    /// Adds the products served by [`CatalogSource::products`].
    pub fn with_products(mut self, products: Vec<InfoproductTemplate>) -> Self {
        self.products = products;
        self
    }

    /// Adds the styles served by [`CatalogSource::styles`].
    pub fn with_styles(mut self, styles: Vec<VisualStyle>) -> Self {
        self.styles = styles;
        self
    }

    /// Adds the compatibility matrix served by [`CatalogSource::compatibility_matrix`].
    pub fn with_compatibility_matrix(mut self, matrix: Vec<CompatibilityMatch>) -> Self {
        self.compatibility_matrix = matrix;
        self
    }

    /// Adds the bundles served by [`CatalogSource::bundles`].
    pub fn with_bundles(mut self, bundles: Vec<StrategicBundle>) -> Self {
        self.bundles = bundles;
        self
    }

    /// Adds the license tiers served by [`CatalogSource::license_tiers`].
    pub fn with_license_tiers(mut self, license_tiers: Vec<LicenseTier>) -> Self {
        self.license_tiers = license_tiers;
        self
    }
}

impl Default for StaticCatalogSource {
    fn default() -> Self {
        Self::new(ResourceCatalogPayload {
            themes: Vec::new(),
            patterns: Vec::new(),
            core_layers: Vec::new(),
        })
    }
}

impl CatalogSource for StaticCatalogSource {
    fn catalog(&self) -> Result<ResourceCatalogPayload, CatalogError> {
        Ok(self.catalog.clone())
    }

    fn bundle(
        &self,
        _theme_id: &str,
        _pattern_id: &str,
        _include_core: bool,
    ) -> Result<Option<ResourceBundlePayload>, CatalogError> {
        Ok(self.bundle.clone())
    }

    fn snippet(&self, _style_id: &str) -> Result<Option<StyleSnippetResult>, CatalogError> {
        Ok(self.snippet.clone())
    }

    fn products(&self) -> Vec<InfoproductTemplate> {
        self.products.clone()
    }

    fn styles(&self) -> Vec<VisualStyle> {
        self.styles.clone()
    }

    fn compatibility_matrix(&self) -> Vec<CompatibilityMatch> {
        self.compatibility_matrix.clone()
    }

    fn bundles(&self) -> Vec<StrategicBundle> {
        self.bundles.clone()
    }

    fn license_tiers(&self) -> Vec<LicenseTier> {
        self.license_tiers.clone()
    }
}

/// Synchronous HTTP transport behind [`HttpCatalogSource`].
///
/// Splitting the transport out keeps the network (or its mock) replaceable and
/// lets the HTTP source be tested without a real request. `get` answers from
/// whatever cache the transport owns; `request` may start a background load.
pub trait CatalogTransport: Send + Sync {
    /// Returns the body of `path`, a transport error, or [`CatalogError::Pending`].
    fn get(&self, path: &str) -> Result<String, CatalogError>;

    /// Starts loading `path` in the background when it is not cached.
    fn request(&self, _path: &str) {}
}

/// Catalog source backed by the resource HTTP endpoints.
///
/// Successful bodies are cached by path, so selecting the same theme twice
/// costs one request. Parsing happens on every read from the cached body, which
/// keeps the cache a plain, inspectable string map.
pub struct HttpCatalogSource<T: CatalogTransport> {
    transport: T,
    cache: Mutex<HashMap<String, String>>,
}

impl<T: CatalogTransport> HttpCatalogSource<T> {
    /// Creates the source over `transport`.
    pub fn new(transport: T) -> Self {
        Self {
            transport,
            cache: Mutex::new(HashMap::new()),
        }
    }

    fn cache(&self) -> MutexGuard<'_, HashMap<String, String>> {
        self.cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Returns the body of `path`, caching it on success.
    fn body(&self, path: &str) -> Result<String, CatalogError> {
        if let Some(body) = self.cache().get(path) {
            return Ok(body.clone());
        }
        match self.transport.get(path) {
            Ok(body) => {
                self.cache().insert(path.to_string(), body.clone());
                Ok(body)
            }
            Err(CatalogError::Pending) => {
                self.transport.request(path);
                Err(CatalogError::Pending)
            }
            Err(error) => Err(error),
        }
    }

    fn parse<D: DeserializeOwned>(&self, path: &str) -> Result<D, CatalogError> {
        let body = self.body(path)?;
        serde_json::from_str(&body).map_err(|_| CatalogError::Parse)
    }
}

impl<T: CatalogTransport> CatalogSource for HttpCatalogSource<T> {
    fn catalog(&self) -> Result<ResourceCatalogPayload, CatalogError> {
        self.parse(CATALOG_PATH)
    }

    fn bundle(
        &self,
        theme_id: &str,
        pattern_id: &str,
        include_core: bool,
    ) -> Result<Option<ResourceBundlePayload>, CatalogError> {
        let path = format!(
            "{BUNDLE_PATH}?theme={}&pattern={}&includeCore={}",
            encode_query(theme_id),
            encode_query(pattern_id),
            u8::from(include_core),
        );
        self.parse(&path).map(Some)
    }

    fn snippet(&self, style_id: &str) -> Result<Option<StyleSnippetResult>, CatalogError> {
        let path = format!("{SNIPPET_PATH}?styleId={}", encode_query(style_id));
        self.parse(&path).map(Some)
    }
}

/// Percent-encodes one query value, keeping the unreserved characters.
pub(crate) fn encode_query(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(char::from(byte));
            }
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

/// Provides a catalog source to the component tree.
pub fn provide_catalog_source(source: SharedCatalogSource) {
    provide_context(source);
}

/// Reads the catalog source from context, if one was provided.
pub fn use_catalog_source() -> Option<SharedCatalogSource> {
    use_context::<SharedCatalogSource>()
}

/// `fetch`-backed transport of the browser build.
#[cfg(feature = "hydrate")]
pub mod fetch {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex, MutexGuard};

    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_futures::{spawn_local, JsFuture};

    use super::{CatalogError, CatalogTransport};

    type Cache = Arc<Mutex<HashMap<String, Result<String, CatalogError>>>>;

    /// Browser transport of the catalog.
    ///
    /// [`CatalogTransport`] is synchronous while `fetch` is not, so this
    /// transport is a cache plus a background request: [`CatalogTransport::get`]
    /// answers from the cache, [`CatalogTransport::request`] starts the fetch,
    /// and the next read sees its outcome.
    #[derive(Debug, Clone, Default)]
    pub struct FetchTransport {
        cache: Cache,
    }

    impl FetchTransport {
        /// Creates an empty transport.
        pub fn new() -> Self {
            Self::default()
        }

        /// Fetches `path` once and stores the outcome in the cache.
        pub async fn load(self, path: String) {
            let result = fetch_text(&path).await;
            lock(&self.cache).insert(path, result);
        }
    }

    impl CatalogTransport for FetchTransport {
        fn get(&self, path: &str) -> Result<String, CatalogError> {
            match lock(&self.cache).get(path) {
                Some(Ok(body)) => Ok(body.clone()),
                Some(Err(error)) => Err(*error),
                None => Err(CatalogError::Pending),
            }
        }

        fn request(&self, path: &str) {
            {
                let mut cache = lock(&self.cache);
                if cache.contains_key(path) {
                    return;
                }
                cache.insert(path.to_string(), Err(CatalogError::Pending));
            }
            spawn_local(self.clone().load(path.to_string()));
        }
    }

    async fn fetch_text(path: &str) -> Result<String, CatalogError> {
        let window = web_sys::window().ok_or(CatalogError::Transport)?;
        let promise = window.fetch_with_str(path);
        let response = JsFuture::from(promise)
            .await
            .map_err(|_| CatalogError::Transport)?;
        let response: web_sys::Response =
            response.dyn_into().map_err(|_| CatalogError::Transport)?;
        if !response.ok() {
            return Err(CatalogError::Status);
        }
        let text = response.text().map_err(|_| CatalogError::Transport)?;
        let text: JsValue = JsFuture::from(text)
            .await
            .map_err(|_| CatalogError::Transport)?;
        text.as_string().ok_or(CatalogError::Parse)
    }

    fn lock(cache: &Cache) -> MutexGuard<'_, HashMap<String, Result<String, CatalogError>>> {
        cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};

    use atelier_core::model::resource::{InkCoverageMode, ResourcePatternMeta, ResourceThemeMeta};

    use super::{
        CatalogError, CatalogSource, CatalogTransport, HttpCatalogSource, StaticCatalogSource,
        BUNDLE_PATH, CATALOG_PATH, SNIPPET_PATH,
    };

    const CATALOG_JSON: &str = r#"{
        "themes": [{"id": "001", "title": "Base Theme", "contrastNote": "AA", "inkCoverage": "low"}],
        "patterns": [{"id": "split", "name": "Split", "styleHint": "grid", "description": "Two columns"}],
        "coreLayers": ["reset", "properties"]
    }"#;

    #[derive(Default, Clone)]
    struct MockTransport {
        responses: HashMap<String, Result<String, CatalogError>>,
        calls: Arc<Mutex<Vec<String>>>,
    }

    impl MockTransport {
        fn with(mut self, path: &str, response: Result<String, CatalogError>) -> Self {
            self.responses.insert(path.to_string(), response);
            self
        }

        fn calls(&self) -> Vec<String> {
            self.calls.lock().unwrap().clone()
        }
    }

    impl CatalogTransport for MockTransport {
        fn get(&self, path: &str) -> Result<String, CatalogError> {
            self.calls.lock().unwrap().push(path.to_string());
            self.responses
                .get(path)
                .cloned()
                .unwrap_or(Err(CatalogError::Transport))
        }
    }

    fn sample_catalog() -> atelier_core::model::resource::ResourceCatalogPayload {
        atelier_core::model::resource::ResourceCatalogPayload {
            themes: vec![ResourceThemeMeta {
                id: "001".to_string(),
                title: "Base Theme".to_string(),
                contrast_note: "AA".to_string(),
                ink_coverage: InkCoverageMode::Low,
            }],
            patterns: vec![ResourcePatternMeta {
                id: "split".to_string(),
                name: "Split".to_string(),
                style_hint: "grid".to_string(),
                description: "Two columns".to_string(),
            }],
            core_layers: vec!["reset".to_string()],
        }
    }

    #[test]
    fn static_source_returns_the_injected_catalog_only() {
        let source = StaticCatalogSource::new(sample_catalog());

        assert_eq!(source.catalog().unwrap().themes.len(), 1);
        assert_eq!(source.bundle("001", "split", true).unwrap(), None);
        assert_eq!(source.snippet("001").unwrap(), None);
    }

    #[test]
    fn http_source_parses_the_catalog_and_caches_the_body() {
        let transport = MockTransport::default().with(CATALOG_PATH, Ok(CATALOG_JSON.to_string()));
        let probe = transport.clone();
        let source = HttpCatalogSource::new(transport);

        let first = source.catalog().unwrap();
        let second = source.catalog().unwrap();

        assert_eq!(first.themes.first().unwrap().title, "Base Theme");
        assert_eq!(first, second);
        assert_eq!(source.cache().len(), 1);
        // The second read is served from the cache, not the transport.
        assert_eq!(probe.calls(), [CATALOG_PATH.to_string()]);
    }

    #[test]
    fn http_source_maps_transport_status_and_parse_errors() {
        let transport_error = HttpCatalogSource::new(MockTransport::default()).catalog();
        assert_eq!(transport_error, Err(CatalogError::Transport));

        let status_error = HttpCatalogSource::new(
            MockTransport::default().with(CATALOG_PATH, Err(CatalogError::Status)),
        )
        .catalog();
        assert_eq!(status_error, Err(CatalogError::Status));

        let parse_error = HttpCatalogSource::new(
            MockTransport::default().with(CATALOG_PATH, Ok("{ not json".to_string())),
        )
        .catalog();
        assert_eq!(parse_error, Err(CatalogError::Parse));
    }

    #[test]
    fn error_messages_never_expose_server_details() {
        for error in [
            CatalogError::Transport,
            CatalogError::Status,
            CatalogError::Parse,
            CatalogError::Pending,
        ] {
            let message = error.user_message();
            assert!(!message.contains("http"), "{message}");
            assert!(!message.contains('/'), "{message}");
            assert!(!message.contains("500"), "{message}");
        }
    }

    #[test]
    fn bundle_and_snippet_paths_match_the_server_routes() {
        let bundle_path = format!("{BUNDLE_PATH}?theme=001&pattern=split&includeCore=1");
        let snippet_path = format!("{SNIPPET_PATH}?styleId=007");
        let transport = MockTransport::default()
            .with(&bundle_path, Ok(bundle_json()))
            .with(&snippet_path, Ok(snippet_json()));
        let source = HttpCatalogSource::new(transport);

        let bundle = source.bundle("001", "split", true).unwrap().unwrap();
        let snippet = source.snippet("007").unwrap().unwrap();

        assert_eq!(bundle.theme_id, "001");
        assert_eq!(snippet.style_id, "007");
    }

    #[test]
    fn query_values_are_percent_encoded() {
        assert_eq!(super::encode_query("a b/c"), "a%20b%2Fc");
        assert_eq!(super::encode_query("001"), "001");
    }

    fn bundle_json() -> String {
        r#"{
            "themeId": "001",
            "themeTitle": "Base Theme",
            "themeCss": ":root{}",
            "patternId": "split",
            "patternTitle": "Split",
            "patternCss": ".split{}",
            "coreCss": "html{}"
        }"#
        .to_string()
    }

    fn snippet_json() -> String {
        r#"{
            "styleId": "007",
            "title": "Card",
            "subtitle": "A card",
            "category": "component",
            "tokensCss": ":root{}",
            "layoutCss": ".card{}",
            "componentHtml": "<div></div>",
            "componentCss": ".card{}",
            "sourceBlock": "design-system"
        }"#
        .to_string()
    }
}
