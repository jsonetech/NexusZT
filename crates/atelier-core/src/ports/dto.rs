//! Request and response payloads exchanged through the ports.
//!
//! Types that already exist in [`crate::model`] are reused as-is; this module
//! only adds the shapes the port traits need on top of them. All types use
//! `camelCase` on the wire to stay compatible with the Atelier browser payloads.

use serde::{Deserialize, Serialize};

use super::error::GrowthError;
use crate::model::vector::LiveTemplateArchetype;

/// Favorite catalog entries of the studio.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Favorites {
    /// Favorite product identifiers.
    pub product_ids: Vec<String>,
    /// Favorite visual-style identifiers.
    pub style_ids: Vec<String>,
}

/// Incoming payload of one growth event.
///
/// Mirrors the body accepted by `POST /api/growth/collect`. Optional fields are
/// omitted when empty, and free-form hints are kept as strings because the
/// collector sanitizes and classifies them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrowthEventInput {
    /// Site the event belongs to.
    pub site_id: String,
    /// Event name, for example `page_view` or `purchase`.
    pub event_name: String,
    /// Page path where the event happened.
    #[serde(default)]
    pub path: String,
    /// Referrer of the visit.
    #[serde(default)]
    pub referrer: String,
    /// UTM source.
    #[serde(default)]
    pub utm_source: String,
    /// UTM medium.
    #[serde(default)]
    pub utm_medium: String,
    /// UTM campaign.
    #[serde(default)]
    pub utm_campaign: String,
    /// UTM content.
    #[serde(default)]
    pub utm_content: String,
    /// UTM term.
    #[serde(default)]
    pub utm_term: String,
    /// Visitor locale, for example `es`.
    #[serde(default)]
    pub locale: String,
    /// Optional device hint: `desktop`, `tablet`, or `mobile`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_hint: Option<String>,
    /// Optional bot hint used to simulate a crawler, scraper, or monitor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bot_hint: Option<String>,
    /// Optional HTTP status code; integral by nature, so it is a [`u16`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status_code: Option<u16>,
    /// Optional error message attached to an error event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
    /// User-Agent header of the request, filled by the HTTP handler.
    ///
    /// It is not part of the JSON body, so it never deserializes from it; the
    /// collector uses it for bot classification.
    #[serde(skip)]
    pub user_agent: Option<String>,
}

/// Acknowledgement returned after a growth event is stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CollectedEvent {
    /// Identifier assigned to the stored event.
    pub id: String,
    /// Traffic classification assigned by the collector.
    pub quality: crate::model::growth::GrowthTrafficClass,
}

/// Identity of the principal that owns growth sites.
///
/// The server supplies it from its authentication layer; it is never derived
/// from a request body. Construction validates the value, so an instance is
/// always non-empty, trimmed, and at most [`GrowthOwnerId::MAX_LEN`] characters
/// long. Serialization is transparent: on the wire it is a plain string.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct GrowthOwnerId(String);

impl GrowthOwnerId {
    /// Longest accepted owner identifier, in characters.
    pub const MAX_LEN: usize = 128;

    /// Validates and normalizes an owner identifier.
    ///
    /// Surrounding whitespace is trimmed; an empty result or one longer than
    /// [`Self::MAX_LEN`] characters is rejected with
    /// [`GrowthError::InvalidOwner`].
    pub fn new(raw: impl Into<String>) -> Result<Self, GrowthError> {
        let raw = raw.into();
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(GrowthError::InvalidOwner(
                "owner id must not be empty".to_string(),
            ));
        }
        if trimmed.chars().count() > Self::MAX_LEN {
            return Err(GrowthError::InvalidOwner(format!(
                "owner id must be at most {} characters",
                Self::MAX_LEN
            )));
        }
        Ok(Self(trimmed.to_string()))
    }

    /// Borrows the normalized identifier.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for GrowthOwnerId {
    type Error = GrowthError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl From<GrowthOwnerId> for String {
    fn from(value: GrowthOwnerId) -> Self {
        value.0
    }
}

/// One registered growth site and the owner it belongs to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrowthSite {
    /// Site identifier, unique across owners.
    pub site_id: String,
    /// Owner that registered the site.
    pub owner_id: GrowthOwnerId,
    /// Human-readable label.
    pub label: String,
    /// Registration timestamp, ISO-8601.
    pub created_at: String,
}

/// One catalog entry offered to the creative agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComposeCatalogEntry {
    /// Product identifier.
    pub id: String,
    /// Product title.
    pub title: String,
    /// Product niche.
    pub niche: String,
    /// Default template archetype of the product.
    pub default_archetype: LiveTemplateArchetype,
}

/// One visual-style entry offered to the creative agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComposeStyleEntry {
    /// Style identifier.
    pub id: String,
    /// Style name.
    pub name: String,
    /// Style category.
    pub category: String,
    /// Pre-formatted ticket range.
    pub ticket_range: String,
}

/// Request sent to the creative agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComposeRequest {
    /// Creative brief written by the user.
    pub brief: String,
    /// Optional AI flow preset identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flow_id: Option<String>,
    /// Catalog entries the agent may choose from.
    #[serde(default)]
    pub catalog_summary: Vec<ComposeCatalogEntry>,
    /// Visual-style entries the agent may choose from.
    #[serde(default)]
    pub style_summary: Vec<ComposeStyleEntry>,
    /// Vector asset identifiers the agent may choose from.
    #[serde(default)]
    pub vector_ids: Vec<String>,
}

/// One visual-style entry offered to the brand extractor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrandStyleEntry {
    /// Style identifier.
    pub id: String,
    /// Style name.
    pub name: String,
    /// Style category.
    pub category: String,
}

/// Reference to a font collection offered to the brand extractor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FontCollectionRef {
    /// Collection identifier.
    pub id: String,
    /// Collection name.
    pub name: String,
}

/// Request sent to the brand extractor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrandExtractRequest {
    /// Public URL or free-form brand description.
    pub input: String,
    /// Visual styles the extractor may recommend.
    #[serde(default)]
    pub style_summary: Vec<BrandStyleEntry>,
    /// Font collections the extractor may recommend.
    #[serde(default)]
    pub font_collections: Vec<FontCollectionRef>,
    /// Vector asset identifiers the extractor may choose from.
    #[serde(default)]
    pub vector_ids: Vec<String>,
}

/// Brand identity synthesized by the extractor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrandExtractResult {
    /// Clean brand name.
    pub brand_name: String,
    /// Short tagline.
    pub tagline: String,
    /// Primary color, `#RRGGBB`.
    pub primary_color: String,
    /// Secondary color, `#RRGGBB`.
    pub secondary_color: String,
    /// Recommended font collection.
    pub font_collection_id: String,
    /// Recommended visual style.
    pub recommended_style_id: String,
    /// Recommended vector asset.
    pub vector_asset_id: String,
    /// Voice and tone notes.
    pub voice_notes: String,
}
