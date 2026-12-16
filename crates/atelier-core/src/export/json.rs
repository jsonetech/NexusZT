//! Design-token JSON exporter.
//!
//! Ports `CodeExporter.buildDesignTokensJson` from `code-exporter.ts`.

use serde::Serialize;

use crate::model::{
    LiveTemplateArchetype, MarketingSubFormat, TextEffectPreset, VisualStyleMsd, VisualStyleTokens,
};

use super::ExportPayload;

/// `meta` object of the document, in TypeScript declaration order.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Meta<'a> {
    generator: &'static str,
    product_id: &'a str,
    product_title: &'a str,
    style_id: &'a str,
    style_name: &'a str,
    format: LiveTemplateArchetype,
    marketing_sub_format: MarketingSubFormat,
    text_effect: TextEffectPreset,
    text_tracking_em: f64,
    vector_asset_id: &'a str,
}

/// `content` object of the document, in TypeScript declaration order.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Content<'a> {
    brand_name: &'a str,
    badge: &'a str,
    headline: &'a str,
    subheadline: &'a str,
    cta_primary: &'a str,
    cta_secondary: &'a str,
    author: &'a str,
    module_titles: &'a [String],
}

/// Top-level document, in TypeScript declaration order.
#[derive(Serialize)]
struct Document<'a> {
    meta: Meta<'a>,
    tokens: &'a VisualStyleTokens,
    msd: &'a VisualStyleMsd,
    content: Content<'a>,
}

/// Renders the design-token document as pretty 2-space JSON.
///
/// The key order follows the TypeScript object literal (`meta`, `tokens`,
/// `msd`, `content`, and the declaration order inside each object). Numbers are
/// `f64`, so `serde_json` writes `14.0` where `JSON.stringify` writes `14`; the
/// values themselves are identical.
pub fn build_design_tokens_json(payload: &ExportPayload) -> String {
    let document = Document {
        meta: Meta {
            generator: "Atelier Digital Studio",
            product_id: &payload.product.id,
            product_title: &payload.product.title,
            style_id: &payload.style.id,
            style_name: &payload.style.name,
            format: payload.format,
            marketing_sub_format: payload.marketing_sub_format,
            text_effect: payload.text_effect,
            text_tracking_em: payload.text_tracking,
            vector_asset_id: &payload.vector_asset_id,
        },
        tokens: &payload.tokens,
        msd: &payload.style.msd_specs,
        content: Content {
            brand_name: &payload.brand_name,
            badge: &payload.badge,
            headline: &payload.headline,
            subheadline: &payload.subheadline,
            cta_primary: &payload.cta_primary,
            cta_secondary: &payload.cta_secondary,
            author: &payload.author,
            module_titles: &payload.module_titles,
        },
    };

    serde_json::to_string_pretty(&document)
        .expect("design token document has only string keys and finite numbers")
}
