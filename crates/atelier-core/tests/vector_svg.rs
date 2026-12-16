//! Structural and golden tests for the vector SVG exporter.
//!
//! Runtime-oracle confirmation is pending: `tmp/Atelier-Digital` has no
//! `node_modules`, so the Angular app cannot run. The expected strings below
//! were derived by hand from the template literals in `code-exporter.ts`; they
//! are not captured output of the Angular app.

use atelier_core::*;
use serde_json::Value;

const STYLES: &str = include_str!("fixtures/atelier-angular/styles.json");
const VECTOR_LIBRARY: &str = include_str!("fixtures/atelier-angular/vector-library.json");

const SIZE: u32 = DEFAULT_VECTOR_SVG_SIZE;

fn fixture(raw: &str) -> Value {
    serde_json::from_str(raw).expect("fixture must be valid JSON")
}

fn tokens() -> VisualStyleTokens {
    let fixture = fixture(STYLES);
    let style: VisualStyle = serde_json::from_value(fixture["VISUAL_STYLES"][0].clone())
        .expect("style 001 must match the Rust model");
    style.tokens
}

fn vector_assets() -> Vec<VectorAssetItem> {
    let fixture = fixture(VECTOR_LIBRARY);
    serde_json::from_value(fixture["VECTOR_ASSETS"].clone())
        .expect("vector assets must match the Rust model")
}

fn render(assets: &[VectorAssetItem], id: &str) -> String {
    build_vector_svg(id, &tokens(), SIZE, assets)
}

fn assert_golden(id: &str, expected: &str) {
    let assets = vector_assets();
    assert_eq!(render(&assets, id), expected, "golden mismatch for {id}");
}

// ---------------------------------------------------------------------------
// Structural invariants
// ---------------------------------------------------------------------------

#[test]
fn every_vector_asset_renders_one_well_formed_svg_root() {
    let assets = vector_assets();
    let tokens = tokens();
    assert_eq!(assets.len(), 20);

    for asset in &assets {
        let svg = build_vector_svg(&asset.id, &tokens, SIZE, &assets);
        let context = format!("asset {}", asset.id);

        assert!(
            svg.starts_with(
                "<svg width=\"256\" height=\"256\" viewBox=\"0 0 64 64\" fill=\"none\" xmlns=\"http://www.w3.org/2000/svg\">\n"
            ),
            "bad header for {context}"
        );
        assert!(svg.ends_with("\n</svg>"), "bad closing root for {context}");
        assert_eq!(svg.matches("<svg").count(), 1, "single root for {context}");
        assert_eq!(
            svg.matches("</svg>").count(),
            1,
            "single closing root for {context}"
        );
        assert!(
            !svg.to_lowercase().contains("<script"),
            "raw script in {context}"
        );
        assert!(!svg.contains("undefined"), "missing geometry in {context}");
        // JS number formatting: `2` must never render as `2.0`.
        assert!(!svg.contains(".0\""), "float artifact in {context}");

        let category = serde_json::to_value(asset.category)
            .expect("category must serialize")
            .as_str()
            .expect("category is a string")
            .to_string();
        assert!(
            svg.contains(&format!("  <!-- {} ({category}) -->", asset.name)),
            "missing asset comment for {context}"
        );

        let elements: Vec<&str> = svg
            .lines()
            .filter(|line| line.starts_with("  <") && !line.starts_with("  <!--"))
            .collect();
        assert_eq!(
            elements.len(),
            asset.primitives.len(),
            "primitive count for {context}"
        );
        for element in &elements {
            assert!(
                element.ends_with(" />"),
                "not self-closing in {context}: {element}"
            );
        }

        for kind in [
            VectorPrimitiveKind::Path,
            VectorPrimitiveKind::Circle,
            VectorPrimitiveKind::Rect,
            VectorPrimitiveKind::Polygon,
        ] {
            let tag = match kind {
                VectorPrimitiveKind::Path => "path",
                VectorPrimitiveKind::Circle => "circle",
                VectorPrimitiveKind::Rect => "rect",
                VectorPrimitiveKind::Polygon => "polygon",
            };
            let expected = asset
                .primitives
                .iter()
                .filter(|primitive| primitive.kind == kind)
                .count();
            let rendered = svg.matches(&format!("  <{tag} ")).count();
            assert_eq!(rendered, expected, "{tag} count for {context}");
        }
    }
}

// ---------------------------------------------------------------------------
// Byte-exact goldens
// ---------------------------------------------------------------------------

#[test]
fn golden_atelier_crest_covers_rect_path_and_circle() {
    assert_golden(
        "vec-atelier-crest",
        r##"<svg width="256" height="256" viewBox="0 0 64 64" fill="none" xmlns="http://www.w3.org/2000/svg">
  <!-- Escudo Arquitectónico (Sellos y Emblemas) -->
  <rect x="8" y="8" width="48" height="48" rx="12" fill="none" stroke="#6366F1" stroke-width="2.5" />
  <path d="M32 15 L46 47 H38 L35 39 H29 L26 47 H18 Z M32 24 L30 33 H34 Z" fill="#F8FAFC" stroke="none" stroke-linecap="round" stroke-linejoin="round" />
  <circle cx="48" cy="16" r="4" fill="#6366F1" stroke="none" />
</svg>"##,
    );
}

#[test]
fn golden_seal_sunburst_covers_stroke_width_and_opacity() {
    assert_golden(
        "vec-seal-sunburst",
        r##"<svg width="256" height="256" viewBox="0 0 64 64" fill="none" xmlns="http://www.w3.org/2000/svg">
  <!-- Sello Estrella Certificada (Sellos y Emblemas) -->
  <circle cx="32" cy="32" r="24" fill="none" stroke="#6366F1" stroke-width="2" />
  <circle cx="32" cy="32" r="18" fill="none" stroke="#B45309" stroke-width="1.5" opacity="0.7" />
  <path d="M32 10 L36 25 L51 25 L39 34 L43 49 L32 40 L21 49 L25 34 L13 25 L28 25 Z" fill="#6366F1" stroke="none" stroke-linecap="round" stroke-linejoin="round" />
</svg>"##,
    );
}

#[test]
fn golden_monogram_diamond_covers_polygons() {
    assert_golden(
        "vec-monogram-diamond",
        r##"<svg width="256" height="256" viewBox="0 0 64 64" fill="none" xmlns="http://www.w3.org/2000/svg">
  <!-- Monograma Diamante (Sellos y Emblemas) -->
  <polygon points="32,6 58,32 32,58 6,32" fill="none" stroke="#6366F1" stroke-width="2.5" stroke-linejoin="round" />
  <polygon points="32,14 50,32 32,50 14,32" fill="#B45309" stroke="none" opacity="0.25" stroke-linejoin="round" />
  <circle cx="32" cy="32" r="7" fill="#F8FAFC" stroke="none" />
</svg>"##,
    );
}

#[test]
fn golden_bolt_growth_covers_polygon_fill_and_rect_opacity() {
    assert_golden(
        "vec-bolt-growth",
        r##"<svg width="256" height="256" viewBox="0 0 64 64" fill="none" xmlns="http://www.w3.org/2000/svg">
  <!-- Impulso Vectorial (Geométrico y Tech) -->
  <polygon points="36,8 14,36 30,36 26,56 50,26 34,26" fill="#6366F1" stroke="none" stroke-linejoin="round" />
  <rect x="8" y="8" width="48" height="48" rx="8" fill="none" stroke="#F8FAFC" stroke-width="1.5" opacity="0.35" />
</svg>"##,
    );
}

// ---------------------------------------------------------------------------
// Lookup and edge cases
// ---------------------------------------------------------------------------

#[test]
fn unknown_asset_id_falls_back_to_the_first_asset() {
    let assets = vector_assets();
    let unknown = render(&assets, "vec-does-not-exist");
    let first = render(&assets, &assets[0].id);
    assert_eq!(unknown, first);
}

#[test]
fn rect_missing_rx_defaults_to_zero_and_falsy_modifiers_are_omitted() {
    let mut assets = vector_assets();
    assets[0].primitives.truncate(1);
    let rect = &mut assets[0].primitives[0];
    assert_eq!(rect.kind, VectorPrimitiveKind::Rect);
    rect.rx = None;
    rect.stroke_width = Some(0.0); // falsy in TypeScript: omitted
    rect.opacity = Some(0.0); // `!== 1`: kept

    let svg = render(&assets, &assets[0].id);
    let element = svg
        .lines()
        .find(|line| line.starts_with("  <rect "))
        .expect("the rect must render");
    assert_eq!(
        element,
        r##"  <rect x="8" y="8" width="48" height="48" rx="0" fill="none" stroke="#6366F1" opacity="0" />"##
    );
}

#[test]
#[should_panic(expected = "vector asset library must contain at least one asset")]
fn empty_library_panics_like_the_typescript_undefined_access() {
    let _ = build_vector_svg("vec-atelier-crest", &tokens(), SIZE, &[]);
}
