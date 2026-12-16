//! Product catalog, visual styles, bundles, licenses, and compatibility.
//!
//! Ports the catalog-facing half of `studio.models.ts`: every type used by
//! `products.data.ts`, `styles.data.ts`, `compatibility.data.ts`, and
//! `bundles.data.ts`.

use serde::{Deserialize, Serialize};

use crate::model::vector::LiveTemplateArchetype;

/// Product niche of a catalog template.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProductNiche {
    /// Consulting products.
    #[serde(rename = "Consultoría")]
    Consultoria,
    /// Branding products.
    #[serde(rename = "Branding")]
    Branding,
    /// Creator-economy products.
    #[serde(rename = "Creadores")]
    Creadores,
    /// Education products.
    #[serde(rename = "Educación")]
    Educacion,
    /// Finance products.
    #[serde(rename = "Finanzas")]
    Finanzas,
    /// Health and coaching products.
    #[serde(rename = "Salud y Coaching")]
    SaludYCoaching,
    /// Marketing and growth products.
    #[serde(rename = "Marketing y Growth")]
    MarketingYGrowth,
}

/// Commercial price tier of a catalog template.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProductTier {
    /// Micro price tier.
    #[serde(rename = "Micro")]
    Micro,
    /// Low price tier.
    #[serde(rename = "Low")]
    Low,
    /// Low-mid price tier.
    #[serde(rename = "Low-Mid")]
    LowMid,
    /// Mid price tier.
    #[serde(rename = "Mid")]
    Mid,
    /// High price tier.
    #[serde(rename = "High")]
    High,
    /// Ultra-high price tier.
    #[serde(rename = "Ultra High")]
    UltraHigh,
    /// Enterprise price tier.
    #[serde(rename = "Enterprise")]
    Enterprise,
}

/// Metric shown inside a product sample.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SampleMetric {
    /// Metric label.
    pub label: String,
    /// Metric value, pre-formatted for display.
    pub value: String,
}

/// Sample content shipped with an infoproduct template.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductSampleContent {
    /// Sample brand name.
    pub brand_name: String,
    /// Sample badge.
    pub badge: String,
    /// Sample headline.
    pub headline: String,
    /// Sample subheadline.
    pub subheadline: String,
    /// Primary call to action.
    pub cta_primary: String,
    /// Secondary call to action.
    pub cta_secondary: String,
    /// Sample author line.
    pub author: String,
    /// Module titles of the sample.
    pub module_titles: Vec<String>,
    /// Highlight metrics of the sample.
    pub metrics: Vec<SampleMetric>,
    /// Deliverables listed by the sample.
    pub deliverables: Vec<String>,
}

/// One value-stack line of a product.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductValueItem {
    /// Item description.
    pub item: String,
    /// Item value in euros.
    pub value_eur: f64,
}

/// Infoproduct template of the catalog.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InfoproductTemplate {
    /// Stable identifier.
    pub id: String,
    /// Product niche.
    pub niche: ProductNiche,
    /// Product title.
    pub title: String,
    /// Product description.
    pub description: String,
    /// Commercial tier.
    pub tier: ProductTier,
    /// Complexity score.
    pub complexity: f64,
    /// Interactivity score.
    pub interactivity: f64,
    /// Price in euros.
    pub price_eur: f64,
    /// Delivery formats.
    pub formats: Vec<String>,
    /// Style variants summary.
    pub style_variants: String,
    /// Default live-template archetype.
    pub default_archetype: LiveTemplateArchetype,
    /// Sample content.
    pub sample_content: ProductSampleContent,
    /// Optional value stack.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value_stack: Option<Vec<ProductValueItem>>,
    /// Optional execution time in days.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub execution_days: Option<f64>,
    /// Optional ROI multiplier, pre-formatted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roi_multiplier: Option<String>,
    /// Optional expert notes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expert_notes: Option<String>,
}

/// Commercial license tier.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LicenseTier {
    /// Stable identifier.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Price multiplier.
    pub multiplier: f64,
    /// One-line summary.
    pub summary: String,
    /// Granted permissions.
    pub permissions: Vec<String>,
    /// License restrictions.
    pub restrictions: Vec<String>,
    /// Target buyer persona.
    pub buyer_persona: String,
}

/// Quality-assurance checklist item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QaChecklistItem {
    /// Stable identifier.
    pub id: String,
    /// Checklist category.
    pub category: String,
    /// Item label.
    pub label: String,
}

/// Product reference inside a strategic bundle.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BundleProductRef {
    /// Product identifier.
    pub id: String,
    /// Product name.
    pub name: String,
    /// Product price in euros.
    pub price_eur: f64,
}

/// Packaging tier of a bundle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PackagingTierId {
    /// Archive packaging.
    #[serde(rename = "Archive")]
    Archive,
    /// Reserve packaging.
    #[serde(rename = "Reserve")]
    Reserve,
    /// Vault packaging.
    #[serde(rename = "Vault")]
    Vault,
}

/// Strategic bundle of products.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StrategicBundle {
    /// Stable identifier.
    pub id: String,
    /// Bundle category.
    pub category: String,
    /// Bundle tier label.
    pub tier: String,
    /// Bundle name.
    pub name: String,
    /// Bundle subtitle.
    pub subtitle: String,
    /// Products included in the bundle.
    pub included_products: Vec<BundleProductRef>,
    /// Sum of the included product prices in euros.
    pub total_value_eur: f64,
    /// Bundle price in euros.
    pub bundle_price_eur: f64,
    /// Discount versus `total_value_eur`, as a percentage.
    pub savings_percent: f64,
    /// Target buyer persona.
    pub buyer_persona: String,
    /// Pain the bundle solves.
    pub pain_solved: String,
    /// Recommended license.
    pub recommended_license: String,
    /// Packaging tier.
    pub packaging_tier: PackagingTierId,
}

/// One price tier of an industry ecosystem bundle.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IndustryBundleTier {
    /// Tier name.
    pub name: String,
    /// Tier price in euros.
    pub price_eur: f64,
    /// Visual style identifiers included in the tier.
    pub style_ids: Vec<String>,
    /// Target customer segment.
    pub target: String,
    /// Products covered by the tier.
    pub products_covered: String,
}

/// Industry ecosystem grouping several bundle tiers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IndustryEcosystem {
    /// Stable identifier.
    pub id: String,
    /// Industry name.
    pub industry: String,
    /// Price tiers.
    pub tiers: Vec<IndustryBundleTier>,
}

/// Packaging tier specification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackagingTierSpec {
    /// Packaging tier identifier.
    pub id: PackagingTierId,
    /// Display title.
    pub title: String,
    /// Display subtitle.
    pub subtitle: String,
    /// Materials used.
    pub materials: String,
    /// Perceived feeling.
    pub feeling: String,
    /// Palette of the packaging.
    pub colors: Vec<String>,
    /// Mockup description.
    pub mockup_desc: String,
    /// Unboxing steps.
    pub unboxing_steps: Vec<String>,
}

/// Style-collection membership of a visual style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VisualStyleCollection {
    /// Base collection.
    #[serde(rename = "Base (001-050)")]
    Base,
    /// Premium collection.
    #[serde(rename = "Premium (051-086)")]
    Premium,
    /// Ultra-high-ticket delivery 1.
    #[serde(rename = "UHT Entrega 1 (087-111)")]
    UhtEntrega1,
    /// Ultra-high-ticket delivery 2.
    #[serde(rename = "UHT Entrega 2 (112-136)")]
    UhtEntrega2,
    /// Ultra-high-ticket delivery 3.
    #[serde(rename = "UHT Entrega 3 (137-161)")]
    UhtEntrega3,
    /// Proprietary series II.
    #[serde(rename = "Serie II Propietaria")]
    Serie2Propietaria,
}

/// Visual effect family of a style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StyleEffectKind {
    /// Flat surfaces.
    #[serde(rename = "flat")]
    Flat,
    /// Glassmorphism.
    #[serde(rename = "glass")]
    Glass,
    /// Neubrutalism.
    #[serde(rename = "brutal")]
    Brutal,
    /// Technical blueprint.
    #[serde(rename = "blueprint")]
    Blueprint,
    /// Editorial print.
    #[serde(rename = "editorial")]
    Editorial,
    /// Neon glow.
    #[serde(rename = "neon")]
    Neon,
    /// Organic shapes.
    #[serde(rename = "organic")]
    Organic,
    /// Metallic finish.
    #[serde(rename = "metallic")]
    Metallic,
    /// Monastic restraint.
    #[serde(rename = "monastic")]
    Monastic,
    /// Geometric construction.
    #[serde(rename = "geometric")]
    Geometric,
}

/// Design tokens of a visual style.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VisualStyleTokens {
    /// Background color.
    pub bg: String,
    /// Surface color.
    pub surface: String,
    /// Card color.
    pub card: String,
    /// Primary text color.
    pub text: String,
    /// Muted text color.
    pub muted_text: String,
    /// Accent color.
    pub accent: String,
    /// Secondary accent color.
    pub accent_secondary: String,
    /// Border color.
    pub border_color: String,
    /// Display font family.
    pub display_font: String,
    /// Body font family.
    pub body_font: String,
    /// Monospace font family.
    pub mono_font: String,
    /// Corner radius in pixels.
    pub radius_px: f64,
    /// Border width in pixels.
    pub border_width_px: f64,
    /// Shadow CSS.
    pub shadow_css: String,
    /// Grid specification.
    pub grid_spec: String,
    /// Spacing scale.
    pub spacing_scale: String,
    /// Whether the style is dark.
    pub is_dark: bool,
    /// Effect family.
    pub effect_style: StyleEffectKind,
}

/// Minimum-style-description notes of a visual style.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VisualStyleMsd {
    /// Palette note.
    pub palette_note: String,
    /// Typography note.
    pub typography_note: String,
    /// Grid note.
    pub grid_note: String,
    /// Effects note.
    pub effects_note: String,
    /// Core components of the style.
    pub core_components: Vec<String>,
}

/// One CSS custom property of a visual style.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CssVariableEntry {
    /// CSS property name.
    pub property: String,
    /// CSS property value.
    pub value: String,
    /// Human description.
    pub description: String,
}

/// Visual style of the catalog.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VisualStyle {
    /// Stable identifier.
    pub id: String,
    /// Style code.
    pub code: String,
    /// Display name.
    pub name: String,
    /// Collection membership.
    pub collection: VisualStyleCollection,
    /// Category.
    pub category: String,
    /// Commercial rating.
    pub commercial_rating: f64,
    /// Exclusivity note.
    pub exclusivity: String,
    /// Difficulty note.
    pub difficulty: String,
    /// Ticket range, pre-formatted.
    pub ticket_range: String,
    /// Minimum price in euros.
    pub min_price_eur: f64,
    /// Generation prompt.
    pub prompt: String,
    /// Niche tags.
    pub niches: Vec<String>,
    /// Ideal products.
    pub ideal_products: Vec<String>,
    /// Buyer profile.
    pub buyer_profile: String,
    /// Minimum style description.
    pub msd_specs: VisualStyleMsd,
    /// Design tokens.
    pub tokens: VisualStyleTokens,
    /// Optional CSS variable map.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub css_variables_map: Option<Vec<CssVariableEntry>>,
}

/// Part of the catalog a compatibility entry belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CompatibilityPart {
    /// Base part.
    #[serde(rename = "Base (001-050)")]
    Base,
    /// Premium part.
    #[serde(rename = "Premium (051-111)")]
    Premium,
    /// Ultra-high-ticket part.
    #[serde(rename = "UHT (112-161)")]
    Uht,
}

/// Compatibility entry pairing a product with visual styles.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompatibilityMatch {
    /// Stable identifier.
    pub id: String,
    /// Product name.
    pub product_name: String,
    /// Price range, pre-formatted.
    pub price_range: String,
    /// Product category.
    pub category: String,
    /// Catalog part.
    pub part: CompatibilityPart,
    /// Primary style identifier.
    pub primary_style_id: String,
    /// Primary style name.
    pub primary_style_name: String,
    /// Secondary style identifier.
    pub secondary_style_id: String,
    /// Secondary style name.
    pub secondary_style_name: String,
    /// Alternative style identifier.
    pub alternative_style_id: String,
    /// Alternative style name.
    pub alternative_style_name: String,
    /// Compatibility rationale.
    pub rationale: String,
    /// Optional linked product identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub linked_product_id: Option<String>,
}
