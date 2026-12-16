//! Vector library, template archetypes, text effects, and marketing formats.
//!
//! Ports the template/vector half of `studio.models.ts`, used by
//! `vector-library.data.ts`.

use serde::{Deserialize, Serialize};

/// Archetype of a live template.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LiveTemplateArchetype {
    /// Web page.
    #[serde(rename = "web")]
    Web,
    /// Application screen.
    #[serde(rename = "app")]
    App,
    /// Editorial document.
    #[serde(rename = "editorial")]
    Editorial,
    /// Brand kit.
    #[serde(rename = "brandkit")]
    Brandkit,
    /// Marketing piece.
    #[serde(rename = "marketing")]
    Marketing,
    /// System documentation.
    #[serde(rename = "system-doc")]
    SystemDoc,
}

/// Marketing sub-format of a template.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MarketingSubFormat {
    /// Poster bundle.
    #[serde(rename = "poster-bundle")]
    PosterBundle,
    /// Etsy banner.
    #[serde(rename = "etsy-banner")]
    EtsyBanner,
    /// Brochure.
    #[serde(rename = "brochure")]
    Brochure,
    /// Skincare label.
    #[serde(rename = "skincare-label")]
    SkincareLabel,
    /// Business card.
    #[serde(rename = "business-card")]
    BusinessCard,
    /// Menu or calendar.
    #[serde(rename = "menu-calendar")]
    MenuCalendar,
}

/// Text effect preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TextEffectPreset {
    /// No effect.
    #[serde(rename = "none")]
    None,
    /// 3D shadow.
    #[serde(rename = "shadow-3d")]
    Shadow3d,
    /// Outline.
    #[serde(rename = "outline")]
    Outline,
    /// Arch distortion.
    #[serde(rename = "arch")]
    Arch,
    /// Double layer.
    #[serde(rename = "double-layer")]
    DoubleLayer,
    /// Metallic finish.
    #[serde(rename = "metallic")]
    Metallic,
}

/// Category of a vector asset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VectorCategory {
    /// Stamps and emblems.
    #[serde(rename = "Sellos y Emblemas")]
    SellosYEmblemas,
    /// Botanical and skincare.
    #[serde(rename = "Botánico y Skincare")]
    BotanicoYSkincare,
    /// Geometric and tech.
    #[serde(rename = "Geométrico y Tech")]
    GeometricoYTech,
    /// Editorial and commerce.
    #[serde(rename = "Editorial y Comercio")]
    EditorialYComercio,
}

/// Shape kind of a vector primitive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VectorPrimitiveKind {
    /// SVG path.
    #[serde(rename = "path")]
    Path,
    /// Circle.
    #[serde(rename = "circle")]
    Circle,
    /// Rectangle.
    #[serde(rename = "rect")]
    Rect,
    /// Polygon.
    #[serde(rename = "polygon")]
    Polygon,
}

/// Paint mode of a vector primitive fill or stroke.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VectorPaintMode {
    /// Accent color.
    #[serde(rename = "accent")]
    Accent,
    /// Secondary color.
    #[serde(rename = "secondary")]
    Secondary,
    /// Text color.
    #[serde(rename = "text")]
    Text,
    /// No paint.
    #[serde(rename = "none")]
    None,
}

/// One drawing primitive of a vector asset.
///
/// Every geometry field is optional in the source because each shape kind uses
/// a different subset (`path` uses `d`, `circle` uses `cx`/`cy`/`r`, `rect`
/// uses `x`/`y`/`width`/`height`/`rx`, and `polygon` uses `points`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VectorPrimitive {
    /// Shape kind.
    pub kind: VectorPrimitiveKind,
    /// SVG path data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d: Option<String>,
    /// Circle center X.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cx: Option<f64>,
    /// Circle center Y.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cy: Option<f64>,
    /// Circle radius.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r: Option<f64>,
    /// Rectangle origin X.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x: Option<f64>,
    /// Rectangle origin Y.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub y: Option<f64>,
    /// Rectangle width.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<f64>,
    /// Rectangle height.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<f64>,
    /// Rectangle corner radius.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rx: Option<f64>,
    /// Polygon points.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub points: Option<String>,
    /// Fill paint.
    pub fill_mode: VectorPaintMode,
    /// Optional stroke paint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroke_mode: Option<VectorPaintMode>,
    /// Optional stroke width.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroke_width: Option<f64>,
    /// Optional opacity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opacity: Option<f64>,
}

/// Vector asset of the library.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VectorAssetItem {
    /// Stable identifier.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Category.
    pub category: VectorCategory,
    /// Search tags.
    pub tags: Vec<String>,
    /// Drawing primitives.
    pub primitives: Vec<VectorPrimitive>,
}

/// Font foundry collection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FontFoundryCollection {
    /// Stable identifier.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Subtitle.
    pub subtitle: String,
    /// Display font family.
    pub display_font: String,
    /// Body font family.
    pub body_font: String,
    /// Monospace font family.
    pub mono_font: String,
    /// Specimen text.
    pub specimen: String,
}

/// Metadata of a text effect preset.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TextEffectSpec {
    /// Preset identifier.
    pub id: TextEffectPreset,
    /// Display name.
    pub name: String,
    /// Description.
    pub description: String,
}

/// Metadata of a marketing sub-format.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarketingFormatMeta {
    /// Sub-format identifier.
    pub id: MarketingSubFormat,
    /// Display name.
    pub name: String,
    /// Aspect ratio label.
    pub ratio_label: String,
    /// Description.
    pub description: String,
    /// Material icon name.
    pub icon: String,
}

/// AI flow preset.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiFlowPreset {
    /// Stable identifier.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Subtitle.
    pub subtitle: String,
    /// Material icon name.
    pub icon: String,
    /// Default creative brief.
    pub default_brief: String,
    /// Target template archetype.
    pub target_format: LiveTemplateArchetype,
    /// Target marketing sub-format.
    pub target_marketing_sub_format: MarketingSubFormat,
}
