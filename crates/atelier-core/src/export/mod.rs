//! Pure text exporters ported from the Atelier Angular services.
//!
//! - [`escape`] ports `CodeExporter.esc`.
//! - [`html`] ports `CodeExporter.buildStandaloneHtml`.
//! - [`json`] ports `CodeExporter.buildDesignTokensJson`.
//! - [`prompt`] ports `CodeExporter.buildArchitecturalPrompt`.
//! - [`svg`] ports `CodeExporter.buildVectorSvg`.
//!
//! Everything here is pure: no I/O, no browser APIs, no clock.

pub mod escape;
pub mod html;
pub mod json;
pub mod prompt;
pub mod svg;

pub use escape::esc;
pub use html::{build_standalone_html, js_encode_uri_component};
pub use json::build_design_tokens_json;
pub use prompt::build_architectural_prompt;
pub use svg::{build_vector_svg, DEFAULT_VECTOR_SVG_SIZE};

use crate::model::{
    InfoproductTemplate, LiveTemplateArchetype, MarketingSubFormat, TextEffectPreset, VisualStyle,
    VisualStyleTokens,
};

/// Everything an exporter needs, mirroring the TypeScript `ExportPayload`.
///
/// The vector-asset lookup used by [`build_architectural_prompt`] is not part
/// of the payload: callers pass the asset library in explicitly, so this crate
/// stays free of embedded data.
#[derive(Debug, Clone)]
pub struct ExportPayload {
    /// Editable brand name.
    pub brand_name: String,
    /// Editable badge.
    pub badge: String,
    /// Editable headline.
    pub headline: String,
    /// Editable subheadline.
    pub subheadline: String,
    /// Primary call to action.
    pub cta_primary: String,
    /// Secondary call to action.
    pub cta_secondary: String,
    /// Author line.
    pub author: String,
    /// Module titles of the project.
    pub module_titles: Vec<String>,
    /// Template archetype.
    pub format: LiveTemplateArchetype,
    /// Marketing sub-format.
    pub marketing_sub_format: MarketingSubFormat,
    /// Text effect preset.
    pub text_effect: TextEffectPreset,
    /// Display tracking in em.
    pub text_tracking: f64,
    /// Selected vector asset identifier.
    pub vector_asset_id: String,
    /// Active catalog product.
    pub product: InfoproductTemplate,
    /// Active visual style.
    pub style: VisualStyle,
    /// Resolved design tokens (may differ from `style.tokens` after overrides).
    pub tokens: VisualStyleTokens,
    /// Optional growth tracking tag injected into the standalone HTML.
    pub growth_tracking_tag: Option<String>,
    /// Optional campaign embed injected into the standalone HTML.
    pub campaign_embed_html: Option<String>,
}
