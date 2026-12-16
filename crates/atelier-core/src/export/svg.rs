//! Vector SVG exporter.
//!
//! Ports `CodeExporter.buildVectorSvg` from `code-exporter.ts`.

use crate::model::{
    VectorAssetItem, VectorCategory, VectorPaintMode, VectorPrimitive, VectorPrimitiveKind,
    VisualStyleTokens,
};
use crate::tokens::js_number;

/// Default square size of the exported SVG, mirroring the TypeScript `size = 256`.
pub const DEFAULT_VECTOR_SVG_SIZE: u32 = 256;

/// Interpolates an optional number like a TypeScript template literal, which
/// prints `undefined` for a missing value.
fn js_optional_number(value: Option<f64>) -> String {
    value.map_or_else(|| "undefined".to_string(), js_number)
}

/// Resolves a paint mode against the tokens, mirroring the TypeScript `resolve`.
fn resolve_paint(mode: VectorPaintMode, tokens: &VisualStyleTokens) -> &str {
    match mode {
        VectorPaintMode::Accent => &tokens.accent,
        VectorPaintMode::Secondary => &tokens.accent_secondary,
        VectorPaintMode::Text => &tokens.text,
        VectorPaintMode::None => "none",
    }
}

/// Canonical wire string of [`VectorCategory`], as printed in the SVG comment.
fn category_str(category: VectorCategory) -> &'static str {
    match category {
        VectorCategory::SellosYEmblemas => "Sellos y Emblemas",
        VectorCategory::BotanicoYSkincare => "Botánico y Skincare",
        VectorCategory::GeometricoYTech => "Geométrico y Tech",
        VectorCategory::EditorialYComercio => "Editorial y Comercio",
    }
}

/// Renders one primitive as an indented, self-closing SVG element.
fn shape(primitive: &VectorPrimitive, tokens: &VisualStyleTokens) -> String {
    let fill = resolve_paint(primitive.fill_mode, tokens);
    let stroke = primitive
        .stroke_mode
        .map_or("none", |mode| resolve_paint(mode, tokens));
    // TypeScript truthiness: a stroke width of `0` is omitted.
    let stroke_width = match primitive.stroke_width {
        Some(width) if width != 0.0 => format!(" stroke-width=\"{}\"", js_number(width)),
        _ => String::new(),
    };
    // `opacity !== undefined && opacity !== 1`: `0` is kept, `1` is omitted.
    let opacity = match primitive.opacity {
        Some(opacity) if opacity != 1.0 => format!(" opacity=\"{}\"", js_number(opacity)),
        _ => String::new(),
    };

    match primitive.kind {
        VectorPrimitiveKind::Path => format!(
            "  <path d=\"{}\" fill=\"{fill}\" stroke=\"{stroke}\"{stroke_width}{opacity} stroke-linecap=\"round\" stroke-linejoin=\"round\" />",
            primitive.d.as_deref().unwrap_or("undefined"),
        ),
        VectorPrimitiveKind::Circle => format!(
            "  <circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{fill}\" stroke=\"{stroke}\"{stroke_width}{opacity} />",
            js_optional_number(primitive.cx),
            js_optional_number(primitive.cy),
            js_optional_number(primitive.r),
        ),
        VectorPrimitiveKind::Rect => format!(
            "  <rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"{fill}\" stroke=\"{stroke}\"{stroke_width}{opacity} />",
            js_optional_number(primitive.x),
            js_optional_number(primitive.y),
            js_optional_number(primitive.width),
            js_optional_number(primitive.height),
            // `rx ?? 0`: a missing radius becomes `0`, an explicit `0` stays.
            js_number(primitive.rx.unwrap_or(0.0)),
        ),
        VectorPrimitiveKind::Polygon => format!(
            "  <polygon points=\"{}\" fill=\"{fill}\" stroke=\"{stroke}\"{stroke_width}{opacity} stroke-linejoin=\"round\" />",
            primitive.points.as_deref().unwrap_or("undefined"),
        ),
    }
}

/// Renders a vector asset as a 64-unit square SVG.
///
/// `vector_assets` replaces the `VECTOR_ASSETS` import of the Angular service.
/// The lookup falls back to the first asset, like the TypeScript
/// `?? VECTOR_ASSETS[0]`. An empty library panics: the TypeScript version would
/// throw while reading `primitives` of `undefined`.
pub fn build_vector_svg(
    vector_asset_id: &str,
    tokens: &VisualStyleTokens,
    size: u32,
    vector_assets: &[VectorAssetItem],
) -> String {
    let asset = vector_assets
        .iter()
        .find(|asset| asset.id == vector_asset_id)
        .or_else(|| vector_assets.first())
        .expect("vector asset library must contain at least one asset");

    let shapes = asset
        .primitives
        .iter()
        .map(|primitive| shape(primitive, tokens))
        .collect::<Vec<_>>()
        .join("\n");

    format!(
        "<svg width=\"{size}\" height=\"{size}\" viewBox=\"0 0 64 64\" fill=\"none\" xmlns=\"http://www.w3.org/2000/svg\">\n  <!-- {} ({}) -->\n{shapes}\n</svg>",
        asset.name,
        category_str(asset.category),
    )
}
