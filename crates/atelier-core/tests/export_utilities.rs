//! Unit and golden tests for the pure text exporters.
//!
//! The JSON and prompt goldens are built from the static Angular fixtures:
//! product `001`, style `001`, and vector asset `vec-atelier-crest`.

use atelier_core::*;
use serde_json::{json, Value};

const PRODUCTS: &str = include_str!("fixtures/atelier-angular/products.json");
const STYLES: &str = include_str!("fixtures/atelier-angular/styles.json");
const VECTOR_LIBRARY: &str = include_str!("fixtures/atelier-angular/vector-library.json");

fn fixture(raw: &str) -> Value {
    serde_json::from_str(raw).expect("fixture must be valid JSON")
}

fn first_product() -> InfoproductTemplate {
    let fixture = fixture(PRODUCTS);
    serde_json::from_value(fixture["INFOPRODUCT_CATALOG"][0].clone())
        .expect("product 001 must match the Rust model")
}

fn first_style() -> VisualStyle {
    let fixture = fixture(STYLES);
    serde_json::from_value(fixture["VISUAL_STYLES"][0].clone())
        .expect("style 001 must match the Rust model")
}

fn vector_assets() -> Vec<VectorAssetItem> {
    let fixture = fixture(VECTOR_LIBRARY);
    serde_json::from_value(fixture["VECTOR_ASSETS"].clone())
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

// ---------------------------------------------------------------------------
// esc
// ---------------------------------------------------------------------------

#[test]
fn escape_replaces_each_special_character() {
    assert_eq!(esc("&"), "&amp;");
    assert_eq!(esc("<"), "&lt;");
    assert_eq!(esc(">"), "&gt;");
    assert_eq!(esc("\""), "&quot;");
}

#[test]
fn escape_keeps_the_source_order_and_double_escapes() {
    // `&` runs first, so an existing entity is escaped again.
    assert_eq!(esc("&amp;"), "&amp;amp;");
    assert_eq!(esc("&lt;"), "&amp;lt;");
    assert_eq!(esc("&<>\""), "&amp;&lt;&gt;&quot;");
}

#[test]
fn escape_adversarial_corpus() {
    let cases = [
        ("", ""),
        ("plain text", "plain text"),
        ("a & b", "a &amp; b"),
        (
            "<script>alert(\"x\")</script>",
            "&lt;script&gt;alert(&quot;x&quot;)&lt;/script&gt;",
        ),
        ("'single' stays", "'single' stays"),
        ("]]>", "]]&gt;"),
        ("&amp;lt;", "&amp;amp;lt;"),
        ("ñ & 漢", "ñ &amp; 漢"),
        ("line\nbreak", "line\nbreak"),
    ];
    for (input, expected) in cases {
        assert_eq!(esc(input), expected, "escaping {input:?}");
    }
}

#[test]
fn escape_invariants_hold_over_a_corpus() {
    let corpus = [
        "",
        "plain",
        "&",
        "<",
        ">",
        "\"",
        "&amp;",
        "<a href=\"x\">&</a>",
        "ñ漢🙂",
        "a\r\nb\tc",
    ];
    for input in corpus {
        let output = esc(input);
        assert!(!output.contains('<'), "raw '<' survived in {output:?}");
        assert!(!output.contains('>'), "raw '>' survived in {output:?}");
        assert!(!output.contains('"'), "raw '\"' survived in {output:?}");
        for (index, _) in output.match_indices('&') {
            let rest = &output[index..];
            assert!(
                ["&amp;", "&lt;", "&gt;", "&quot;"]
                    .iter()
                    .any(|entity| rest.starts_with(entity)),
                "bare '&' in {output:?}"
            );
        }
    }
}

#[test]
fn escape_is_not_idempotent() {
    // Documented behavior: escaping twice double-escapes the entities.
    assert_eq!(esc(&esc("&")), "&amp;amp;");
    assert_ne!(esc(&esc("&")), esc("&"));
}

// ---------------------------------------------------------------------------
// build_design_tokens_json
// ---------------------------------------------------------------------------

/// Keys of every `"key": ...` line at exactly `indent` spaces, in file order.
fn keys_at_indent(pretty: &str, indent: usize) -> Vec<String> {
    let prefix = " ".repeat(indent);
    pretty
        .lines()
        .filter_map(|line| {
            let rest = line.strip_prefix(&prefix)?;
            if rest.starts_with(' ') {
                return None;
            }
            let (key, _) = rest.split_once(':')?;
            Some(key.trim_matches('"').to_string())
        })
        .collect()
}

#[test]
fn design_tokens_json_keeps_the_typescript_key_order() {
    let pretty = build_design_tokens_json(&payload());

    assert!(
        pretty.starts_with("{\n  \"meta\": {\n    \"generator\": \"Atelier Digital Studio\",\n")
    );
    assert!(pretty.ends_with("\n}"));

    assert_eq!(
        keys_at_indent(&pretty, 2),
        vec!["meta", "tokens", "msd", "content"]
    );

    // Every object key at indentation 4, in document order: 10 meta keys,
    // 18 token keys, 5 msd keys, and 8 content keys.
    assert_eq!(
        keys_at_indent(&pretty, 4),
        vec![
            "generator",
            "productId",
            "productTitle",
            "styleId",
            "styleName",
            "format",
            "marketingSubFormat",
            "textEffect",
            "textTrackingEm",
            "vectorAssetId",
            "bg",
            "surface",
            "card",
            "text",
            "mutedText",
            "accent",
            "accentSecondary",
            "borderColor",
            "displayFont",
            "bodyFont",
            "monoFont",
            "radiusPx",
            "borderWidthPx",
            "shadowCss",
            "gridSpec",
            "spacingScale",
            "isDark",
            "effectStyle",
            "paletteNote",
            "typographyNote",
            "gridNote",
            "effectsNote",
            "coreComponents",
            "brandName",
            "badge",
            "headline",
            "subheadline",
            "ctaPrimary",
            "ctaSecondary",
            "author",
            "moduleTitles",
        ]
    );
}

#[test]
fn design_tokens_json_matches_the_fixture_values() {
    let payload = payload();
    let pretty = build_design_tokens_json(&payload);
    let value: Value = serde_json::from_str(&pretty).expect("output must be valid JSON");

    assert_eq!(value["meta"]["generator"], json!("Atelier Digital Studio"));
    assert_eq!(value["meta"]["productId"], json!("001"));
    assert_eq!(value["meta"]["productTitle"], json!(payload.product.title));
    assert_eq!(value["meta"]["styleId"], json!("001"));
    assert_eq!(value["meta"]["styleName"], json!("BENTO GRID"));
    assert_eq!(value["meta"]["format"], json!("brandkit"));
    assert_eq!(value["meta"]["marketingSubFormat"], json!("poster-bundle"));
    assert_eq!(value["meta"]["textEffect"], json!("none"));
    assert_eq!(value["meta"]["textTrackingEm"], json!(-0.02));
    assert_eq!(value["meta"]["vectorAssetId"], json!("vec-atelier-crest"));

    assert_eq!(value["tokens"]["accent"], json!("#6366F1"));
    assert_eq!(value["tokens"]["accentSecondary"], json!("#B45309"));
    assert_eq!(value["tokens"]["isDark"], json!(true));

    assert_eq!(
        value["msd"]["coreComponents"].as_array().map(Vec::len),
        Some(payload.style.msd_specs.core_components.len())
    );

    assert_eq!(value["content"]["brandName"], json!("Atelier Kinetix"));
    assert_eq!(value["content"]["badge"], json!("Branding · Edición 021"));
    assert_eq!(value["content"]["headline"], json!("Brand Kit Completo"));
    assert_eq!(value["content"]["ctaPrimary"], json!("Explorar Sistema"));
    assert_eq!(
        value["content"]["author"],
        json!("Atelier Kinetix · Sistema Certificado")
    );
    assert_eq!(
        value["content"]["moduleTitles"],
        json!(payload.module_titles)
    );

    // f64 formatting: serde_json keeps the decimal part where JSON.stringify
    // would print `14` and `1`.
    assert!(pretty.contains("\"radiusPx\": 14.0"));
    assert!(pretty.contains("\"borderWidthPx\": 1.0"));
    assert!(pretty.contains("\"textTrackingEm\": -0.02"));
}

// ---------------------------------------------------------------------------
// build_architectural_prompt
// ---------------------------------------------------------------------------

#[test]
fn architectural_prompt_matches_the_spanish_template() {
    let payload = payload();
    let assets = vector_assets();
    let style = &payload.style;
    let tokens = &payload.tokens;
    let asset = &assets[0];

    let expected = format!(
        "SISTEMA DE DISEÑO E IMPLEMENTACIÓN\n\
Producto: [{}] {} ({})\n\
Formato destino: {} ({})\n\
Estilo aplicado: [{}] {} ({})\n\
Efecto Tipográfico: {} | Tracking: {}em\n\
Emblema Vectorial: {} ({})\n\
\n\
PALETA HEXADECIMAL:\n\
- Fondo: {}\n\
- Superficie: {}\n\
- Tarjetas: {}\n\
- Texto principal: {}\n\
- Acento primario: {}\n\
- Acento secundario: {}\n\
\n\
TIPOGRAFÍA Y GEOMETRÍA:\n\
- Display: {}\n\
- Cuerpo: {}\n\
- Tabular: {}\n\
- Radio: {}px | Borde: {}px | Grid: {}\n\
\n\
DIRECCIÓN ARTÍSTICA:\n\
{}\n\
\n\
CONTENIDO DEL PROYECTO:\n\
- Marca: {}\n\
- Titular: {}\n\
- Subtítulo: {}\n\
- CTA Principal: {}",
        payload.product.id,
        payload.product.title,
        "Consultoría",
        "BRANDKIT",
        "poster-bundle",
        style.code,
        style.name,
        "Base (001-050)",
        "none",
        -0.02,
        asset.name,
        asset.id,
        tokens.bg,
        tokens.surface,
        tokens.card,
        tokens.text,
        tokens.accent,
        tokens.accent_secondary,
        tokens.display_font,
        tokens.body_font,
        tokens.mono_font,
        tokens.radius_px,
        tokens.border_width_px,
        tokens.grid_spec,
        style.prompt,
        payload.brand_name,
        payload.headline,
        payload.subheadline,
        payload.cta_primary,
    );

    assert_eq!(build_architectural_prompt(&payload, &assets), expected);
}

#[test]
fn architectural_prompt_falls_back_to_the_first_vector_asset() {
    let mut payload = payload();
    payload.vector_asset_id = "vec-does-not-exist".to_string();
    let assets = vector_assets();

    let prompt = build_architectural_prompt(&payload, &assets);
    assert!(prompt.contains(&format!(
        "Emblema Vectorial: {} ({})\n",
        assets[0].name, assets[0].id
    )));
}

#[test]
fn architectural_prompt_with_an_empty_library_renders_an_empty_emblem() {
    // Documented deviation: the TypeScript version would throw on undefined.
    // The name and id slots are empty, so the line keeps both separators:
    // `Emblema Vectorial: ` + `` + ` (` + `` + `)`.
    let prompt = build_architectural_prompt(&payload(), &[]);
    assert!(prompt.contains("Emblema Vectorial:  ()\n"));
}
