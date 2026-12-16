//! Token resolution laws, JS number formatting, and byte-exact CSS goldens.
//!
//! The base tokens come from style `001` of the static Angular fixture, and
//! the font collections come from the vector-library fixture, so every golden
//! uses real oracle values.

use atelier_core::*;
use serde_json::Value;

const STYLES: &str = include_str!("fixtures/atelier-angular/styles.json");
const VECTOR_LIBRARY: &str = include_str!("fixtures/atelier-angular/vector-library.json");

fn fixture(raw: &str) -> Value {
    serde_json::from_str(raw).expect("fixture must be valid JSON")
}

fn first_style() -> VisualStyle {
    let fixture = fixture(STYLES);
    serde_json::from_value(fixture["VISUAL_STYLES"][0].clone())
        .expect("style 001 must match the Rust model")
}

fn font_collections() -> Vec<FontFoundryCollection> {
    let fixture = fixture(VECTOR_LIBRARY);
    serde_json::from_value(fixture["FONT_FOUNDRY_COLLECTIONS"].clone())
        .expect("font collections must match the Rust model")
}

fn base_tokens() -> VisualStyleTokens {
    first_style().tokens
}

fn no_overrides() -> TokenOverrides {
    TokenOverrides::default()
}

// ---------------------------------------------------------------------------
// resolve_tokens
// ---------------------------------------------------------------------------

#[test]
fn resolve_tokens_without_overrides_returns_the_base() {
    let base = base_tokens();
    assert_eq!(
        resolve_tokens(&base, &no_overrides(), &font_collections()),
        base
    );
}

#[test]
fn resolve_tokens_accepts_hex_accent_overrides() {
    let base = base_tokens();
    let fonts = font_collections();
    for color in ["#A1b2C3", "#000000", "#FFFFFF", "#abcdef", "#123ABC"] {
        let overrides = TokenOverrides {
            accent: color.to_string(),
            secondary_accent: color.to_string(),
            ..no_overrides()
        };
        let resolved = resolve_tokens(&base, &overrides, &fonts);
        assert_eq!(resolved.accent, color, "accent override {color}");
        assert_eq!(
            resolved.accent_secondary, color,
            "secondary override {color}"
        );

        let mut expected = base.clone();
        expected.accent = color.to_string();
        expected.accent_secondary = color.to_string();
        assert_eq!(
            resolved, expected,
            "only the accents may change for {color}"
        );
    }
}

#[test]
fn resolve_tokens_trims_accent_overrides_before_validating() {
    let base = base_tokens();
    let overrides = TokenOverrides {
        accent: "  #A1b2C3\t".to_string(),
        ..no_overrides()
    };
    let resolved = resolve_tokens(&base, &overrides, &font_collections());
    assert_eq!(resolved.accent, "#A1b2C3");
}

#[test]
fn resolve_tokens_rejects_invalid_accent_overrides() {
    let base = base_tokens();
    let fonts = font_collections();
    for color in [
        "", "   ", "#FFF", "#GGGGGG", "A1B2C3", "#12345G", "#1234567", "##A1B2C", "#A1B2C3Z", "red",
    ] {
        let overrides = TokenOverrides {
            accent: color.to_string(),
            secondary_accent: color.to_string(),
            ..no_overrides()
        };
        let resolved = resolve_tokens(&base, &overrides, &fonts);
        assert_eq!(resolved.accent, base.accent, "accent must reject {color:?}");
        assert_eq!(
            resolved.accent_secondary, base.accent_secondary,
            "secondary must reject {color:?}"
        );
    }
}

#[test]
fn resolve_tokens_applies_radius_whenever_some_including_zero() {
    let base = base_tokens();
    let fonts = font_collections();

    let zero = TokenOverrides {
        radius_px: Some(0.0),
        ..no_overrides()
    };
    assert_eq!(resolve_tokens(&base, &zero, &fonts).radius_px, 0.0);

    let fractional = TokenOverrides {
        radius_px: Some(24.5),
        ..no_overrides()
    };
    assert_eq!(resolve_tokens(&base, &fractional, &fonts).radius_px, 24.5);

    let none = TokenOverrides {
        radius_px: None,
        ..no_overrides()
    };
    assert_eq!(
        resolve_tokens(&base, &none, &fonts).radius_px,
        base.radius_px
    );
}

#[test]
fn resolve_tokens_overrides_fonts_only_when_the_collection_resolves() {
    let base = base_tokens();
    let fonts = font_collections();
    let collection = fonts
        .iter()
        .find(|collection| collection.id == "impact-poster")
        .expect("impact-poster must exist in the fixture");

    let hit = TokenOverrides {
        font_collection_id: Some("impact-poster".to_string()),
        ..no_overrides()
    };
    let resolved = resolve_tokens(&base, &hit, &fonts);
    assert_eq!(resolved.display_font, collection.display_font);
    assert_eq!(resolved.body_font, collection.body_font);
    assert_eq!(resolved.mono_font, collection.mono_font);

    for miss in ["does-not-exist", ""] {
        let overrides = TokenOverrides {
            font_collection_id: Some(miss.to_string()),
            ..no_overrides()
        };
        let resolved = resolve_tokens(&base, &overrides, &fonts);
        assert_eq!(resolved.display_font, base.display_font, "miss {miss:?}");
        assert_eq!(resolved.body_font, base.body_font, "miss {miss:?}");
        assert_eq!(resolved.mono_font, base.mono_font, "miss {miss:?}");
    }
}

#[test]
fn resolve_tokens_changes_only_the_overridden_fields() {
    let base = base_tokens();
    let fonts = font_collections();
    let collection = fonts
        .iter()
        .find(|collection| collection.id == "avant-garde")
        .expect("avant-garde must exist in the fixture");
    let overrides = TokenOverrides {
        accent: "#123456".to_string(),
        secondary_accent: "#654321".to_string(),
        radius_px: Some(0.0),
        font_collection_id: Some("avant-garde".to_string()),
    };

    let mut expected = base.clone();
    expected.accent = "#123456".to_string();
    expected.accent_secondary = "#654321".to_string();
    expected.radius_px = 0.0;
    expected.display_font = collection.display_font.clone();
    expected.body_font = collection.body_font.clone();
    expected.mono_font = collection.mono_font.clone();

    assert_eq!(resolve_tokens(&base, &overrides, &fonts), expected);
}

// ---------------------------------------------------------------------------
// js_number
// ---------------------------------------------------------------------------

#[test]
fn js_number_matches_javascript_number_to_string() {
    let cases: &[(f64, &str)] = &[
        (0.0, "0"),
        (-0.0, "0"),
        (2.0, "2"),
        (14.0, "14"),
        (100.0, "100"),
        (-0.02, "-0.02"),
        (0.1, "0.1"),
        (1.5, "1.5"),
        (1234.5, "1234.5"),
        (0.300_000_000_000_000_04, "0.30000000000000004"),
        (1e-6, "0.000001"),
        (1e-7, "1e-7"),
        (1e21, "1e+21"),
        (1.5e21, "1.5e+21"),
        (5e-324, "5e-324"),
        (f64::NAN, "NaN"),
        (f64::INFINITY, "Infinity"),
        (f64::NEG_INFINITY, "-Infinity"),
    ];
    for (value, expected) in cases {
        assert_eq!(js_number(*value), *expected, "js_number({value:?})");
    }
}

// ---------------------------------------------------------------------------
// build_css_variables / build_text_effect_css
// ---------------------------------------------------------------------------

/// Byte-exact `buildCssVariables` output for style `001`, no effect, and the
/// default tracking. The trailing rule is the `default` arm.
const GOLDEN_STYLE_001_NONE: &str = r#":root {
  /* Estilo EST-001: BENTO GRID */
  --color-bg: #0F0F0F;
  --color-surface: #0F0F0F;
  --color-card: #1A1A2E;
  --color-text: #F8FAFC;
  --color-muted: #94A3B8;
  --color-accent: #6366F1;
  --color-accent-secondary: #B45309;
  --border-color: rgba(255, 255, 255, 0.14);
  --border-width: 1px;
  --radius-base: 14px;
  --shadow-elevation: 0 8px 24px rgba(0, 0, 0, 0.35);
  --font-display: 'Fraunces', sans-serif;
  --font-body: 'DM Sans', sans-serif;
  --font-mono: 'JetBrains Mono', monospace;
  --display-tracking: -0.02em;
}

.atelier-display-effect {
  color: var(--color-text);
}"#;

#[test]
fn css_variables_golden_for_style_001() {
    let style = first_style();
    let tokens = style.tokens.clone();
    assert_eq!(
        build_css_variables(&style, &tokens, TextEffectPreset::None, -0.02),
        GOLDEN_STYLE_001_NONE
    );
}

#[test]
fn arch_falls_to_the_default_effect_arm() {
    let style = first_style();
    let tokens = style.tokens.clone();
    assert_eq!(
        build_css_variables(&style, &tokens, TextEffectPreset::Arch, -0.02),
        GOLDEN_STYLE_001_NONE
    );
    assert_eq!(
        build_text_effect_css(&tokens, TextEffectPreset::Arch),
        build_text_effect_css(&tokens, TextEffectPreset::None)
    );
}

#[test]
fn css_variables_golden_with_integer_tracking_and_metallic_effect() {
    let style = first_style();
    let tokens = style.tokens.clone();
    let expected = GOLDEN_STYLE_001_NONE
        .replace("--display-tracking: -0.02em;", "--display-tracking: 2em;")
        .replace(
            ".atelier-display-effect {\n  color: var(--color-text);\n}",
            ".atelier-display-effect {\n  background: linear-gradient(135deg, #F8FAFC 0%, #6366F1 45%, #ffffff 55%, #B45309 100%);\n  -webkit-background-clip: text;\n  background-clip: text;\n  color: transparent;\n}",
        );
    assert_eq!(
        build_css_variables(&style, &tokens, TextEffectPreset::Metallic, 2.0),
        expected
    );
}

#[test]
fn text_effect_css_goldens() {
    let tokens = base_tokens();
    let cases: &[(TextEffectPreset, &str)] = &[
        (
            TextEffectPreset::Shadow3d,
            ".atelier-display-effect {\n  text-shadow: 2px 2px 0 #6366F1, 4px 4px 0 #B45309, 6px 6px 14px rgba(0, 0, 0, 0.35);\n}",
        ),
        (
            TextEffectPreset::Outline,
            ".atelier-display-effect {\n  color: transparent;\n  -webkit-text-stroke: 1.5px #F8FAFC;\n  text-shadow: 3px 3px 0 #6366F1;\n}",
        ),
        (
            TextEffectPreset::DoubleLayer,
            ".atelier-display-effect {\n  text-shadow: -2px -2px 0 #6366F1, 3px 3px 0 #B45309;\n}",
        ),
        (
            TextEffectPreset::Metallic,
            ".atelier-display-effect {\n  background: linear-gradient(135deg, #F8FAFC 0%, #6366F1 45%, #ffffff 55%, #B45309 100%);\n  -webkit-background-clip: text;\n  background-clip: text;\n  color: transparent;\n}",
        ),
        (
            TextEffectPreset::None,
            ".atelier-display-effect {\n  color: var(--color-text);\n}",
        ),
        (
            TextEffectPreset::Arch,
            ".atelier-display-effect {\n  color: var(--color-text);\n}",
        ),
    ];
    for (effect, expected) in cases {
        assert_eq!(
            build_text_effect_css(&tokens, *effect),
            *expected,
            "{effect:?}"
        );
    }
}
