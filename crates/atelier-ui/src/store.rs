//! Studio state shared through Leptos context.
//!
//! The store owns UI signals and a read-only catalog slice. Every rule that
//! turns those signals into tokens or export text is delegated to
//! `atelier-core`; this type only selects and forwards.

use atelier_core::{
    resolve_tokens, ExportPayload, FontFoundryCollection, InfoproductTemplate, MarketingSubFormat,
    TextEffectPreset, TokenOverrides, VectorAssetItem, VisualStyle, VisualStyleTokens,
    WorkspaceView,
};
use leptos::prelude::*;

use crate::demo;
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
        }
    }

    /// Store with the explicitly labeled sample catalog of [`crate::demo`].
    pub fn demo() -> Self {
        Self::new(
            demo::products(),
            demo::styles(),
            demo::font_collections(),
            demo::vector_assets(),
        )
    }

    /// Store with no catalog loaded.
    pub fn empty() -> Self {
        Self::new(Vec::new(), Vec::new(), Vec::new(), Vec::new())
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
    use atelier_core::TokenOverrides;
    use leptos::prelude::*;

    use super::StudioStore;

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
    }
}
