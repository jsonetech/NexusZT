//! Studio state shared through Leptos context.
//!
//! The store owns UI signals and a read-only catalog slice. Every rule that
//! turns those signals into tokens or export text is delegated to
//! `atelier-core`; this type only selects and forwards.

use atelier_core::model::resource::{
    ResourceBundlePayload, ResourceCatalogPayload, StyleSnippetResult,
};
use atelier_core::{
    resolve_tokens, ExportPayload, FontFoundryCollection, InfoproductTemplate, MarketingSubFormat,
    TextEffectPreset, TokenOverrides, VectorAssetItem, VisualStyle, VisualStyleTokens,
    WorkspaceView,
};
use leptos::prelude::*;

use crate::catalog::CatalogSource;
use crate::export::ExportTab;

/// Signals and catalog data of the studio workspace.
#[derive(Clone)]
pub struct StudioStore {
    products: Vec<InfoproductTemplate>,
    styles: Vec<VisualStyle>,
    font_collections: Vec<FontFoundryCollection>,
    vector_assets: Vec<VectorAssetItem>,
    /// Active workspace view.
    pub active_view: RwSignal<WorkspaceView>,
    /// Selected product identifier.
    pub selected_product_id: RwSignal<String>,
    /// Selected visual-style identifier.
    pub selected_style_id: RwSignal<String>,
    /// Display tracking in em.
    pub text_tracking: RwSignal<f64>,
    /// Text-effect preset.
    pub text_effect: RwSignal<TextEffectPreset>,
    /// Accent, radius, and font overrides.
    pub overrides: RwSignal<TokenOverrides>,
    /// Whether the export drawer is open.
    pub export_open: RwSignal<bool>,
    /// Active export tab.
    pub export_tab: RwSignal<ExportTab>,
    /// Transient status message, cleared by the next action.
    pub toast: RwSignal<Option<String>>,
    /// Design-system resource catalog, once a source has answered.
    pub resource_catalog: RwSignal<Option<ResourceCatalogPayload>>,
    /// CSS bundle of the selected theme and pattern.
    pub resource_bundle: RwSignal<Option<ResourceBundlePayload>>,
    /// Component snippet of the selected style.
    pub style_snippet: RwSignal<Option<StyleSnippetResult>>,
    /// UI-safe catalog error, if the last load failed.
    pub catalog_error: RwSignal<Option<String>>,
    /// Selected resource theme identifier.
    pub selected_theme_id: RwSignal<String>,
    /// Selected resource pattern identifier.
    pub selected_pattern_id: RwSignal<String>,
}

impl StudioStore {
    /// Builds a store over a catalog slice, selecting the first entries.
    pub fn new(
        products: Vec<InfoproductTemplate>,
        styles: Vec<VisualStyle>,
        font_collections: Vec<FontFoundryCollection>,
        vector_assets: Vec<VectorAssetItem>,
    ) -> Self {
        let selected_product_id = products.first().map(|p| p.id.clone()).unwrap_or_default();
        let selected_style_id = styles.first().map(|s| s.id.clone()).unwrap_or_default();
        Self {
            products,
            styles,
            font_collections,
            vector_assets,
            active_view: RwSignal::new(WorkspaceView::Studio),
            selected_product_id: RwSignal::new(selected_product_id),
            selected_style_id: RwSignal::new(selected_style_id),
            text_tracking: RwSignal::new(-0.02),
            text_effect: RwSignal::new(TextEffectPreset::None),
            overrides: RwSignal::new(TokenOverrides::default()),
            export_open: RwSignal::new(false),
            export_tab: RwSignal::new(ExportTab::Html),
            toast: RwSignal::new(None),
            resource_catalog: RwSignal::new(None),
            resource_bundle: RwSignal::new(None),
            style_snippet: RwSignal::new(None),
            catalog_error: RwSignal::new(None),
            selected_theme_id: RwSignal::new(String::new()),
            selected_pattern_id: RwSignal::new(String::new()),
        }
    }

    /// Store with the explicitly labeled sample catalog of [`crate::demo`].
    ///
    /// Only compiled for tests: the sample entries are never production data.
    #[cfg(test)]
    pub fn demo() -> Self {
        Self::new(
            crate::demo::products(),
            crate::demo::styles(),
            crate::demo::font_collections(),
            crate::demo::vector_assets(),
        )
    }

    /// Store with no catalog loaded.
    pub fn empty() -> Self {
        Self::new(Vec::new(), Vec::new(), Vec::new(), Vec::new())
    }

    /// Empty store with the design-system catalog of `source` loaded.
    pub fn with_catalog(source: &dyn CatalogSource) -> Self {
        let store = Self::empty();
        store.load_catalog(source);
        store
    }

    /// Loads the catalog index from `source` and reconciles the selection.
    ///
    /// A successful load replaces any previous selection, including the sample
    /// one, with entries that exist in the new catalog. An empty catalog is
    /// stored as-is so the UI keeps its explicit empty state. A failure records
    /// the UI-safe message of [`crate::catalog::CatalogError`].
    pub fn load_catalog(&self, source: &dyn CatalogSource) {
        match source.catalog() {
            Ok(catalog) => {
                self.catalog_error.set(None);
                self.reconcile_selection(&catalog);
                self.resource_catalog.set(Some(catalog));
            }
            Err(error) => self
                .catalog_error
                .set(Some(error.user_message().to_string())),
        }
    }

    /// Loads the CSS bundle of the current theme and pattern selection.
    pub fn load_bundle(&self, source: &dyn CatalogSource) {
        let theme_id = self.selected_theme_id.get_untracked();
        let pattern_id = self.selected_pattern_id.get_untracked();
        match source.bundle(&theme_id, &pattern_id, true) {
            Ok(bundle) => self.resource_bundle.set(bundle),
            Err(error) => self
                .catalog_error
                .set(Some(error.user_message().to_string())),
        }
    }

    /// Loads the component snippet of the current style selection.
    pub fn load_snippet(&self, source: &dyn CatalogSource) {
        let style_id = self.selected_style_id.get_untracked();
        match source.snippet(&style_id) {
            Ok(snippet) => self.style_snippet.set(snippet),
            Err(error) => self
                .catalog_error
                .set(Some(error.user_message().to_string())),
        }
    }

    /// Keeps a selection only when the new catalog still contains it.
    fn reconcile_selection(&self, catalog: &ResourceCatalogPayload) {
        let theme = self.selected_theme_id.get_untracked();
        if !catalog.themes.iter().any(|entry| entry.id == theme) {
            self.selected_theme_id.set(
                catalog
                    .themes
                    .first()
                    .map(|entry| entry.id.clone())
                    .unwrap_or_default(),
            );
        }
        let pattern = self.selected_pattern_id.get_untracked();
        if !catalog.patterns.iter().any(|entry| entry.id == pattern) {
            self.selected_pattern_id.set(
                catalog
                    .patterns
                    .first()
                    .map(|entry| entry.id.clone())
                    .unwrap_or_default(),
            );
        }
    }

    /// Catalog products.
    pub fn products(&self) -> &[InfoproductTemplate] {
        &self.products
    }

    /// Catalog styles.
    pub fn styles(&self) -> &[VisualStyle] {
        &self.styles
    }

    /// Font foundry collections.
    pub fn font_collections(&self) -> &[FontFoundryCollection] {
        &self.font_collections
    }

    /// Vector asset library.
    pub fn vector_assets(&self) -> &[VectorAssetItem] {
        &self.vector_assets
    }

    /// Product selected by [`Self::selected_product_id`], if it resolves.
    pub fn active_product(&self) -> Option<InfoproductTemplate> {
        let id = self.selected_product_id.get();
        self.products
            .iter()
            .find(|product| product.id == id)
            .cloned()
    }

    /// Style selected by [`Self::selected_style_id`], if it resolves.
    pub fn active_style(&self) -> Option<VisualStyle> {
        let id = self.selected_style_id.get();
        self.styles.iter().find(|style| style.id == id).cloned()
    }

    /// Tokens of the active style after applying the store overrides.
    pub fn resolved_tokens(&self) -> Option<VisualStyleTokens> {
        let style = self.active_style()?;
        Some(resolve_tokens(
            &style.tokens,
            &self.overrides.get(),
            &self.font_collections,
        ))
    }

    /// Exporter payload of the current selection.
    pub fn export_payload(&self) -> Option<ExportPayload> {
        let product = self.active_product()?;
        let style = self.active_style()?;
        let tokens = self.resolved_tokens()?;
        let sample = product.sample_content.clone();
        Some(ExportPayload {
            brand_name: sample.brand_name,
            badge: sample.badge,
            headline: sample.headline,
            subheadline: sample.subheadline,
            cta_primary: sample.cta_primary,
            cta_secondary: sample.cta_secondary,
            author: sample.author,
            module_titles: sample.module_titles,
            format: product.default_archetype,
            marketing_sub_format: MarketingSubFormat::PosterBundle,
            text_effect: self.text_effect.get(),
            text_tracking: self.text_tracking.get(),
            // Vector selection is not a studio signal yet; the first asset is
            // used, matching the exporters' own first-asset fallback.
            vector_asset_id: self
                .vector_assets
                .first()
                .map(|asset| asset.id.clone())
                .unwrap_or_default(),
            product,
            style,
            tokens,
            growth_tracking_tag: None,
            campaign_embed_html: None,
        })
    }

    /// Sets the transient status message.
    pub fn notify(&self, message: impl Into<String>) {
        self.toast.set(Some(message.into()));
    }
}

impl Default for StudioStore {
    fn default() -> Self {
        Self::empty()
    }
}

/// Provides a studio store to the component tree.
pub fn provide_studio_store(store: StudioStore) {
    provide_context(store);
}

/// Reads the studio store from context.
///
/// # Panics
///
/// Panics when no [`StudioStore`] was provided, which is a wiring bug.
pub fn use_studio_store() -> StudioStore {
    expect_context::<StudioStore>()
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use atelier_core::model::resource::{
        InkCoverageMode, ResourceCatalogPayload, ResourcePatternMeta, ResourceThemeMeta,
    };
    use atelier_core::TokenOverrides;
    use leptos::prelude::*;

    use super::StudioStore;
    use crate::catalog::{CatalogError, CatalogSource, StaticCatalogSource};

    fn sample_catalog() -> ResourceCatalogPayload {
        ResourceCatalogPayload {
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

    struct FailingSource;

    impl CatalogSource for FailingSource {
        fn catalog(&self) -> Result<ResourceCatalogPayload, CatalogError> {
            Err(CatalogError::Status)
        }
    }

    #[test]
    fn resolved_tokens_apply_valid_accent_override_and_ignore_invalid_one() {
        let store = StudioStore::demo();
        let base = store.resolved_tokens().unwrap();

        store.overrides.set(TokenOverrides {
            accent: "#123456".to_string(),
            ..TokenOverrides::default()
        });
        assert_eq!(store.resolved_tokens().unwrap().accent, "#123456");

        store.overrides.set(TokenOverrides {
            accent: "not-a-color".to_string(),
            ..TokenOverrides::default()
        });
        assert_eq!(store.resolved_tokens().unwrap().accent, base.accent);
    }

    #[test]
    fn empty_store_has_no_selection_or_payload() {
        let store = StudioStore::empty();
        assert!(store.active_product().is_none());
        assert!(store.active_style().is_none());
        assert!(store.resolved_tokens().is_none());
        assert!(store.export_payload().is_none());
        assert!(store.resource_catalog.get().is_none());
    }

    #[test]
    fn static_catalog_source_loads_into_the_store_and_replaces_the_selection() {
        let store = StudioStore::empty();
        store.selected_theme_id.set("demo-theme".to_string());
        store.selected_pattern_id.set("demo-pattern".to_string());

        store.load_catalog(&StaticCatalogSource::new(sample_catalog()));

        let loaded = store.resource_catalog.get().expect("catalog loaded");
        assert_eq!(loaded.themes.len(), 1);
        assert_eq!(loaded.patterns.len(), 1);
        assert_eq!(store.selected_theme_id.get(), "001");
        assert_eq!(store.selected_pattern_id.get(), "split");
        assert!(store.catalog_error.get().is_none());
    }

    #[test]
    fn empty_catalog_keeps_the_explicit_empty_state() {
        let store = StudioStore::empty();

        store.load_catalog(&StaticCatalogSource::default());

        let loaded = store.resource_catalog.get().expect("catalog loaded");
        assert!(loaded.themes.is_empty());
        assert!(loaded.patterns.is_empty());
        assert!(store.selected_theme_id.get().is_empty());
        assert!(store.selected_pattern_id.get().is_empty());
        assert!(store.catalog_error.get().is_none());
    }

    #[test]
    fn failing_catalog_source_records_a_ui_safe_error() {
        let store = StudioStore::empty();

        store.load_catalog(&FailingSource);

        assert_eq!(
            store.catalog_error.get().as_deref(),
            Some(CatalogError::Status.user_message())
        );
        assert!(store.resource_catalog.get().is_none());
    }
}
