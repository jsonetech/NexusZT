//! Resource catalog payloads and document rendering modes.
//!
//! Ports the resource-facing types of `studio.models.ts`: theme and pattern
//! metadata, bundle payloads, style snippets, and the paper/color/ink modes
//! used by the exporters.

use serde::{Deserialize, Serialize};

/// Paper format of a rendered document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PaperFormat {
    /// ISO A4.
    #[serde(rename = "A4")]
    A4,
    /// US Letter.
    #[serde(rename = "Letter")]
    Letter,
    /// US Legal.
    #[serde(rename = "Legal")]
    Legal,
    /// ISO A5.
    #[serde(rename = "A5")]
    A5,
    /// ISO A3.
    #[serde(rename = "A3")]
    A3,
    /// Landscape orientation.
    #[serde(rename = "landscape")]
    Landscape,
}

/// Color scheme mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ColorSchemeMode {
    /// Light scheme.
    #[serde(rename = "light")]
    Light,
    /// Dark scheme.
    #[serde(rename = "dark")]
    Dark,
}

/// Ink coverage mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InkCoverageMode {
    /// Low coverage.
    #[serde(rename = "low")]
    Low,
    /// Medium coverage.
    #[serde(rename = "medium")]
    Medium,
    /// High coverage.
    #[serde(rename = "high")]
    High,
}

/// Sub-mode of the system documentation export.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SystemDocSubMode {
    /// Editorial document.
    #[serde(rename = "editorial-doc")]
    EditorialDoc,
    /// Interactive CSS.
    #[serde(rename = "interactive-css")]
    InteractiveCss,
    /// Pattern showcase.
    #[serde(rename = "pattern-showcase")]
    PatternShowcase,
}

/// Theme metadata of the resource catalog.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceThemeMeta {
    /// Stable identifier.
    pub id: String,
    /// Display title.
    pub title: String,
    /// Contrast note.
    pub contrast_note: String,
    /// Ink coverage.
    pub ink_coverage: InkCoverageMode,
}

/// Pattern metadata of the resource catalog.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourcePatternMeta {
    /// Stable identifier.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Style hint.
    pub style_hint: String,
    /// Description.
    pub description: String,
}

/// Catalog payload listing themes, patterns, and core layers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceCatalogPayload {
    /// Available themes.
    pub themes: Vec<ResourceThemeMeta>,
    /// Available patterns.
    pub patterns: Vec<ResourcePatternMeta>,
    /// Core CSS layers.
    pub core_layers: Vec<String>,
}

/// Resolved CSS payload for one theme and pattern pair.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceBundlePayload {
    /// Theme identifier.
    pub theme_id: String,
    /// Theme title.
    pub theme_title: String,
    /// Theme CSS.
    pub theme_css: String,
    /// Pattern identifier.
    pub pattern_id: String,
    /// Pattern title.
    pub pattern_title: String,
    /// Pattern CSS.
    pub pattern_css: String,
    /// Core CSS.
    pub core_css: String,
}

/// Rendered style snippet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StyleSnippetResult {
    /// Style identifier.
    pub style_id: String,
    /// Snippet title.
    pub title: String,
    /// Snippet subtitle.
    pub subtitle: String,
    /// Snippet category.
    pub category: String,
    /// Token CSS.
    pub tokens_css: String,
    /// Layout CSS.
    pub layout_css: String,
    /// Component HTML.
    pub component_html: String,
    /// Component CSS.
    pub component_css: String,
    /// Source block.
    pub source_block: String,
}
