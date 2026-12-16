//! Studio workspace, saved projects, brand kits, and creative-agent results.
//!
//! Ports the studio-facing types of `studio.models.ts`.

use serde::{Deserialize, Serialize};

use crate::model::vector::{LiveTemplateArchetype, MarketingSubFormat, TextEffectPreset};

/// Canvas layout of the studio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StudioCanvasMode {
    /// Single focused artboard.
    #[serde(rename = "focused")]
    Focused,
    /// Multiple artboards.
    #[serde(rename = "multi-artboard")]
    MultiArtboard,
    /// Split comparison.
    #[serde(rename = "split-compare")]
    SplitCompare,
}

/// Top-level workspace view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WorkspaceView {
    /// Studio view.
    #[serde(rename = "studio")]
    Studio,
    /// Catalog view.
    #[serde(rename = "catalog")]
    Catalog,
    /// Styles view.
    #[serde(rename = "styles")]
    Styles,
    /// Compatibility matrix view.
    #[serde(rename = "matrix")]
    Matrix,
    /// Growth view.
    #[serde(rename = "growth")]
    Growth,
    /// Vector library view.
    #[serde(rename = "library")]
    Library,
    /// CRM view.
    #[serde(rename = "crm")]
    Crm,
    /// Kanban view.
    #[serde(rename = "kanban")]
    Kanban,
    /// Habits view.
    #[serde(rename = "habits")]
    Habits,
    /// Calendar view.
    #[serde(rename = "calendar")]
    Calendar,
}

/// Brand DNA captured by the brand-kit editor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrandKitDna {
    /// Brand name.
    pub brand_name: String,
    /// Tagline.
    pub tagline: String,
    /// Website URL.
    pub website_url: String,
    /// Primary color.
    pub primary_color: String,
    /// Secondary color.
    pub secondary_color: String,
    /// Selected font collection.
    pub font_collection_id: String,
    /// Selected vector asset.
    pub vector_asset_id: String,
    /// Voice notes.
    pub voice_notes: String,
}

/// Result produced by the creative agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreativeAgentResult {
    /// Product identifier.
    pub product_id: String,
    /// Style identifier.
    pub style_id: String,
    /// Template archetype.
    pub format: LiveTemplateArchetype,
    /// Marketing sub-format.
    pub marketing_sub_format: MarketingSubFormat,
    /// Text effect.
    pub text_effect: TextEffectPreset,
    /// Vector asset identifier.
    pub vector_asset_id: String,
    /// Brand name.
    pub brand_name: String,
    /// Badge.
    pub badge: String,
    /// Headline.
    pub headline: String,
    /// Subheadline.
    pub subheadline: String,
    /// Primary call to action.
    pub cta_primary: String,
    /// Secondary call to action.
    pub cta_secondary: String,
    /// Author.
    pub author: String,
    /// Module titles.
    pub module_titles: Vec<String>,
    /// Agent rationale.
    pub rationale: String,
}

/// Saved studio project.
///
/// `font_collection_id` is the TypeScript field `fontCollectionId?: string |
/// null`. It uses [`crate::model::double_option`] so an absent key, a `null`,
/// and a string stay distinguishable; `custom_radius_px` is the required key
/// `customRadiusPx: number | null`, so a plain `Option<f64>` is enough.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedStudioProject {
    /// Stable identifier.
    pub id: String,
    /// Project name.
    pub name: String,
    /// Last update timestamp.
    pub updated_at: String,
    /// Product identifier.
    pub product_id: String,
    /// Style identifier.
    pub style_id: String,
    /// Template archetype.
    pub format: LiveTemplateArchetype,
    /// Optional marketing sub-format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub marketing_sub_format: Option<MarketingSubFormat>,
    /// Optional text effect.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_effect: Option<TextEffectPreset>,
    /// Optional text tracking.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_tracking: Option<f64>,
    /// Optional vector asset identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vector_asset_id: Option<String>,
    /// Optional font collection identifier that may also be `null`.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::model::double_option::deserialize",
        serialize_with = "crate::model::double_option::serialize"
    )]
    pub font_collection_id: Option<Option<String>>,
    /// Optional project notes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_notes: Option<String>,
    /// Brand name.
    pub brand_name: String,
    /// Badge.
    pub badge: String,
    /// Headline.
    pub headline: String,
    /// Subheadline.
    pub subheadline: String,
    /// Primary call to action.
    pub cta_primary: String,
    /// Secondary call to action.
    pub cta_secondary: String,
    /// Author.
    pub author: String,
    /// Module titles.
    pub module_titles: Vec<String>,
    /// Custom accent color.
    pub custom_accent: String,
    /// Required key that may be `null`.
    pub custom_radius_px: Option<f64>,
    /// Checked QA item identifiers.
    pub checked_qa_ids: Vec<String>,
}
