//! Golden and structural tests for the standalone HTML exporter.
//!
//! The two goldens were produced by running the TypeScript
//! `buildStandaloneHtml` template literal verbatim in Node, feeding it the
//! Rust-produced `buildCssVariables` and `buildVectorSvg` strings for the same
//! payload. The Angular application itself was NOT executed: `tmp/Atelier-
//! Digital` has no `node_modules`, so full runtime-oracle confirmation stays
//! pending. The fixed shell CSS is additionally compared against the
//! TypeScript source.

use atelier_core::*;

const PRODUCTS: &str = include_str!("fixtures/atelier-angular/products.json");
const STYLES: &str = include_str!("fixtures/atelier-angular/styles.json");
const VECTOR_LIBRARY: &str = include_str!("fixtures/atelier-angular/vector-library.json");

const FULL_GOLDEN: &str = include_str!("fixtures/standalone-html/full.golden.html");
const MINIMAL_GOLDEN: &str = include_str!("fixtures/standalone-html/minimal.golden.html");

const GROWTH_TAG: &str =
    "<script async src=\"https://tracker.atelier.example/t.js?siteId=abc\"></script>";
const CAMPAIGN: &str =
    "<iframe src=\"https://campaign.example/embed\" width=\"100%\" height=\"120\" title=\"Campaña\"></iframe>";

fn fixture(raw: &str) -> serde_json::Value {
    serde_json::from_str(raw).expect("fixture must be valid JSON")
}

fn first_product() -> InfoproductTemplate {
    serde_json::from_value(fixture(PRODUCTS)["INFOPRODUCT_CATALOG"][0].clone())
        .expect("product 001 must match the Rust model")
}

fn first_style() -> VisualStyle {
    serde_json::from_value(fixture(STYLES)["VISUAL_STYLES"][0].clone())
        .expect("style 001 must match the Rust model")
}

fn vector_assets() -> Vec<VectorAssetItem> {
    serde_json::from_value(fixture(VECTOR_LIBRARY)["VECTOR_ASSETS"].clone())
        .expect("vector assets must match the Rust model")
}

fn payload() -> ExportPayload {
    let product = first_product();
    let style = first_style();
    let tokens = style.tokens.clone();
    ExportPayload {
        brand_name: "Atelier Kinetix".to_string(),
        badge: "Branding · Edición 021".to_string(),
        headline: "Brand Kit Completo".to_string(),
        subheadline: "Sistema visual completo para marcas y creadores.".to_string(),
        cta_primary: "Explorar Sistema".to_string(),
        cta_secondary: "Ver Especificaciones".to_string(),
        author: "Atelier Kinetix · Sistema Certificado".to_string(),
        module_titles: vec![
            "01. Sistema de Logotipo".to_string(),
            "02. Cromática y Tokens".to_string(),
            "03. Aplicaciones".to_string(),
        ],
        format: LiveTemplateArchetype::Brandkit,
        marketing_sub_format: MarketingSubFormat::PosterBundle,
        text_effect: TextEffectPreset::None,
        text_tracking: -0.02,
        vector_asset_id: "vec-atelier-crest".to_string(),
        product,
        style,
        tokens,
        growth_tracking_tag: None,
        campaign_embed_html: None,
    }
}

fn full_payload() -> ExportPayload {
    let mut payload = payload();
    payload.growth_tracking_tag = Some(GROWTH_TAG.to_string());
    payload.campaign_embed_html = Some(CAMPAIGN.to_string());
    payload
}

fn render(payload: &ExportPayload) -> String {
    build_standalone_html(payload, &vector_assets())
}

// ---------------------------------------------------------------------------
// Goldens
// ---------------------------------------------------------------------------

#[test]
fn golden_with_optional_blocks() {
    assert_eq!(render(&full_payload()), FULL_GOLDEN);
}

#[test]
fn golden_without_optional_blocks() {
    assert_eq!(render(&payload()), MINIMAL_GOLDEN);
}

// ---------------------------------------------------------------------------
// Structure
// ---------------------------------------------------------------------------

#[test]
fn document_has_a_single_spanish_html_root() {
    let html = render(&payload());
    assert_eq!(html.matches("<html").count(), 1, "exactly one html root");
    assert_eq!(html.matches("</html>").count(), 1);
    assert_eq!(html.matches("<!DOCTYPE html>").count(), 1);
    assert!(html.starts_with("<!DOCTYPE html>\n<html lang=\"es\">\n<head>"));
    assert!(html.contains("<html lang=\"es\">"));
    assert!(html.ends_with("</html>"));
    assert!(
        !html.ends_with('\n'),
        "the template literal has no trailing newline"
    );
}

#[test]
fn header_emblem_is_rendered_at_36px() {
    let html = render(&payload());
    assert!(html.contains("<svg width=\"36\" height=\"36\" viewBox=\"0 0 64 64\""));
}

#[test]
fn malicious_content_is_escaped_through_esc() {
    let raw = "<script>alert(\"x\")&'y'</script>";
    let escaped = "&lt;script&gt;alert(&quot;x&quot;)&amp;'y'&lt;/script&gt;";
    let mut payload = payload();
    payload.brand_name = raw.to_string();
    payload.headline = raw.to_string();
    payload.badge = raw.to_string();
    payload.cta_primary = raw.to_string();
    payload.author = raw.to_string();
    payload.module_titles[0] = raw.to_string();

    let html = render(&payload);
    assert!(!html.contains("<script>alert"), "raw payload survived");
    assert!(html.contains(escaped), "escaped payload missing");
    // The ported `esc` leaves apostrophes alone, exactly like the source.
    assert!(html.contains("&amp;'y'"));
}

#[test]
fn growth_tag_is_raw_only_when_present() {
    let full = render(&full_payload());
    assert_eq!(full.matches(GROWTH_TAG).count(), 1);
    // Inserted raw: the injected `<script` is not escaped.
    assert!(full.contains("\n  <script async src=\"https://tracker.atelier.example"));

    let minimal = render(&payload());
    assert!(!minimal.contains("tracker.atelier.example"));
    // The indented line of the empty interpolation survives as two spaces.
    assert!(minimal.contains("display=swap\" rel=\"stylesheet\" />\n  \n  <style>"));
}

#[test]
fn campaign_block_is_raw_only_when_present() {
    let full = render(&full_payload());
    assert!(full.contains(&format!(
        "\n    <div style=\"padding:16px 32px 0;\">{CAMPAIGN}</div>\n"
    )));

    let minimal = render(&payload());
    assert!(!minimal.contains("campaign.example"));
    // The indented line of the empty interpolation survives as four spaces.
    assert!(minimal.contains("    </header>\n    \n    <section class=\"hero\">"));
}

#[test]
fn module_cards_count_and_deliverable_cycling() {
    let mut payload = payload();
    payload.product.sample_content.deliverables = vec!["Alpha".to_string(), "Beta".to_string()];

    let html = render(&payload);
    assert_eq!(html.matches("<article class=\"card\">").count(), 3);
    assert_eq!(html.matches("<p>Alpha</p>").count(), 2);
    assert_eq!(html.matches("<p>Beta</p>").count(), 1);
    // Order: index 0 -> Alpha, 1 -> Beta, 2 -> Alpha again.
    let first = html.find("<p>Alpha</p>").expect("alpha card");
    let beta = html.find("<p>Beta</p>").expect("beta card");
    let second = html.rfind("<p>Alpha</p>").expect("second alpha card");
    assert!(first < beta && beta < second);
    assert!(html.contains("MÓDULO 01"));
    assert!(html.contains("MÓDULO 02"));
    assert!(html.contains("MÓDULO 03"));
}

#[test]
fn module_kicker_keeps_the_zero_prefix_past_nine() {
    // The TypeScript is `MÓDULO 0${idx + 1}`, so the tenth card reads `010`.
    let mut payload = payload();
    payload.module_titles = (0..10).map(|index| format!("M{index}")).collect();
    let html = render(&payload);
    assert!(html.contains("MÓDULO 09"));
    assert!(html.contains("MÓDULO 010"));
}

#[test]
fn empty_deliverables_use_the_fallback() {
    let mut payload = payload();
    payload.product.sample_content.deliverables.clear();
    let html = render(&payload);
    assert_eq!(
        html.matches("Sistema estructurado listo para personalizar e implementar.")
            .count(),
        payload.module_titles.len()
    );
}

#[test]
fn empty_string_deliverable_uses_the_fallback() {
    // JavaScript `||`: the empty string is falsy and falls back.
    let mut payload = payload();
    payload.product.sample_content.deliverables = vec![String::new()];
    let html = render(&payload);
    assert_eq!(
        html.matches("Sistema estructurado listo para personalizar e implementar.")
            .count(),
        payload.module_titles.len()
    );
}

#[test]
fn one_metric_block_per_sample_metric() {
    let payload = payload();
    let html = render(&payload);
    assert_eq!(
        html.matches("<div class=\"metric\">").count(),
        payload.product.sample_content.metrics.len()
    );
    let metric = &payload.product.sample_content.metrics[0];
    assert!(html.contains(&format!(
        "<div class=\"metric-value\">{}</div>",
        esc(&metric.value)
    )));
    assert!(html.contains(&format!(
        "<div class=\"metric-label\">{}</div>",
        esc(&metric.label)
    )));
}

#[test]
fn button_text_color_follows_is_dark() {
    let mut payload = payload();
    payload.tokens.is_dark = true;
    assert!(render(&payload).contains("      color: #0B0D11;\n"));
    payload.tokens.is_dark = false;
    assert!(render(&payload).contains("      color: #FFFFFF;\n"));
}

#[test]
fn font_link_uses_encode_uri_component_semantics() {
    // Style 001: display `Fraunces`, body `DM Sans`.
    let html = render(&payload());
    assert!(html.contains(
        "family=Fraunces:wght@500;600;700;800&family=DM%20Sans:wght@400;500;700&family=JetBrains+Mono:wght@400;600&display=swap"
    ));
}

// ---------------------------------------------------------------------------
// js_encode_uri_component
// ---------------------------------------------------------------------------

#[test]
fn js_encode_uri_component_keeps_the_unreserved_set() {
    let unreserved = "ABCxyz0189-_.!~*'()";
    assert_eq!(js_encode_uri_component(unreserved), unreserved);
}

#[test]
fn js_encode_uri_component_cases() {
    let cases = [
        ("", ""),
        ("space here", "space%20here"),
        ("!", "!"),
        ("'", "'"),
        ("(", "("),
        (")", ")"),
        ("*", "*"),
        ("~", "~"),
        ("-_.", "-_."),
        ("&", "%26"),
        ("=", "%3D"),
        (";", "%3B"),
        ("+", "%2B"),
        ("/", "%2F"),
        ("@", "%40"),
        ("#", "%23"),
        ("%", "%25"),
        ("a+b&c=d", "a%2Bb%26c%3Dd"),
        ("ñ", "%C3%B1"),
        ("é", "%C3%A9"),
        ("漢", "%E6%BC%A2"),
        ("🙂", "%F0%9F%99%82"),
        ("DM Sans", "DM%20Sans"),
        ("a b!c'd(e)f*g", "a%20b!c'd(e)f*g"),
    ];
    for (input, expected) in cases {
        assert_eq!(
            js_encode_uri_component(input),
            expected,
            "encoding {input:?}"
        );
    }
}

#[test]
fn js_encode_uri_component_always_uses_uppercase_hex_and_utf8_bytes() {
    for input in ["ñ", "é", "漢", "🙂", " ", "\u{1F600}&\u{00E9}"] {
        let encoded = js_encode_uri_component(input);
        for escape in encoded.split('%').skip(1) {
            let hex = &escape[..2];
            assert_eq!(hex, hex.to_uppercase(), "lowercase hex in {encoded:?}");
            assert!(hex.chars().all(|c| c.is_ascii_hexdigit()));
        }
        // Every kept character is ASCII, so the encoded length is the number
        // of UTF-8 bytes plus two extra characters per escaped byte.
        let escaped = input
            .bytes()
            .filter(|&byte| {
                !(byte.is_ascii_alphanumeric()
                    || matches!(
                        byte,
                        b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
                    ))
            })
            .count();
        assert_eq!(encoded.len(), input.len() + 2 * escaped);
    }
}
