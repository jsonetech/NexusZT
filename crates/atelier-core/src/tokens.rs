//! Design-token resolution and CSS variable export.
//!
//! Ports the token-facing half of the Angular oracle:
//!
//! - [`resolve_tokens`] ports `StudioState.resolvedTokens`.
//! - [`build_css_variables`] and [`build_text_effect_css`] port
//!   `CodeExporter.buildCssVariables` and `CodeExporter.buildTextEffectCss`.
//!
//! Everything here is pure: no I/O, no browser APIs, no signals.

use crate::model::{FontFoundryCollection, TextEffectPreset, VisualStyle, VisualStyleTokens};

/// Editable token overrides of the studio.
///
/// Mirrors the four Angular signals read by `resolvedTokens`:
/// `customAccent`, `customSecondaryAccent`, `customRadiusPx`, and
/// `fontCollectionId`. The accent fields are plain strings because the
/// TypeScript signals are `string` with an empty default; an empty or
/// whitespace-only value simply fails the hex check. `radius_px` is
/// `number | null` and `font_collection_id` is `string | null`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TokenOverrides {
    /// Custom accent color, applied only when it matches `^#[0-9A-Fa-f]{6}$`.
    pub accent: String,
    /// Custom secondary accent, same validation as [`Self::accent`].
    pub secondary_accent: String,
    /// Corner radius in pixels; `Some(0)` is a valid override.
    pub radius_px: Option<f64>,
    /// Font collection identifier; fonts change only when it resolves.
    pub font_collection_id: Option<String>,
}

/// Returns whether `value` matches the JavaScript `/^#[0-9A-Fa-f]{6}$/` test.
///
/// The check is ASCII-only on purpose: `#` followed by exactly six ASCII hex
/// digits. Callers pass an already-trimmed value, like the TypeScript code.
pub fn is_hex_color(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 7 && bytes[0] == b'#' && bytes[1..].iter().all(u8::is_ascii_hexdigit)
}

/// Resolves the effective tokens of a style, applying overrides.
///
/// Matches the TypeScript merge exactly:
///
/// - `accent` and `accent_secondary` are trimmed and replace the base value
///   only when they match [`is_hex_color`];
/// - `radius_px` replaces the base value whenever it is `Some`, including
///   `Some(0.0)`, and keeps the base value on `None`;
/// - `display_font`, `body_font`, and `mono_font` come from the font
///   collection whose `id` equals `font_collection_id`, and only when that id
///   is non-empty and resolves; otherwise they keep the base value;
/// - every other field is copied from `base` unchanged.
pub fn resolve_tokens(
    base: &VisualStyleTokens,
    overrides: &TokenOverrides,
    font_collections: &[FontFoundryCollection],
) -> VisualStyleTokens {
    let accent_override = overrides.accent.trim();
    let secondary_override = overrides.secondary_accent.trim();
    let font_collection = overrides
        .font_collection_id
        .as_deref()
        .filter(|id| !id.is_empty())
        .and_then(|id| {
            font_collections
                .iter()
                .find(|collection| collection.id == id)
        });

    VisualStyleTokens {
        bg: base.bg.clone(),
        surface: base.surface.clone(),
        card: base.card.clone(),
        text: base.text.clone(),
        muted_text: base.muted_text.clone(),
        accent: if is_hex_color(accent_override) {
            accent_override.to_string()
        } else {
            base.accent.clone()
        },
        accent_secondary: if is_hex_color(secondary_override) {
            secondary_override.to_string()
        } else {
            base.accent_secondary.clone()
        },
        border_color: base.border_color.clone(),
        display_font: font_collection.map_or_else(
            || base.display_font.clone(),
            |collection| collection.display_font.clone(),
        ),
        body_font: font_collection.map_or_else(
            || base.body_font.clone(),
            |collection| collection.body_font.clone(),
        ),
        mono_font: font_collection.map_or_else(
            || base.mono_font.clone(),
            |collection| collection.mono_font.clone(),
        ),
        radius_px: overrides.radius_px.unwrap_or(base.radius_px),
        border_width_px: base.border_width_px,
        shadow_css: base.shadow_css.clone(),
        grid_spec: base.grid_spec.clone(),
        spacing_scale: base.spacing_scale.clone(),
        is_dark: base.is_dark,
        effect_style: base.effect_style,
    }
}

/// Formats an `f64` the way JavaScript's `Number.prototype.toString` does.
///
/// Rust's `Display` for floats uses the same shortest round-trip digits but
/// never switches to exponent notation, and it prints `-0` for negative zero.
/// JavaScript prints `0` for negative zero and uses exponent notation outside
/// `1e-6 <= |x| < 1e21`. This formatter follows the ECMAScript
/// `Number::toString` algorithm (ECMA-262, section 6.1.6.1.20) so template
/// output matches the TypeScript oracle byte for byte: `2`, not `2.0`.
pub fn js_number(value: f64) -> String {
    if value.is_nan() {
        return "NaN".to_string();
    }
    if value.is_infinite() {
        return if value.is_sign_negative() {
            "-Infinity"
        } else {
            "Infinity"
        }
        .to_string();
    }
    // Covers both `0.0` and `-0.0`: JavaScript stringifies negative zero as `0`.
    if value == 0.0 {
        return "0".to_string();
    }
    if value < 0.0 {
        return format!("-{}", js_number(-value));
    }

    // Rust's `LowerExp` emits the shortest round-trip digits, e.g. `1.2345e3`.
    let scientific = format!("{value:e}");
    let (mantissa, exponent) = scientific
        .split_once('e')
        .expect("LowerExp always emits an exponent");
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    let exponent: i32 = exponent
        .parse()
        .expect("LowerExp emits an integer exponent");
    let k = digits.len() as i32;
    // `n` is the position of the decimal point: value = digits * 10^(n - k).
    let n = exponent + 1;

    if k <= n && n <= 21 {
        format!("{digits}{}", "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        format!("{}.{}", &digits[..n as usize], &digits[n as usize..])
    } else if -6 < n && n <= 0 {
        format!("0.{}{digits}", "0".repeat((-n) as usize))
    } else {
        let sign = if n >= 1 { "+" } else { "-" };
        let exponent = (n - 1).abs();
        if k == 1 {
            format!("{digits}e{sign}{exponent}")
        } else {
            format!("{}.{}e{sign}{exponent}", &digits[..1], &digits[1..])
        }
    }
}

/// Wraps effect lines in the shared `.atelier-display-effect` rule.
fn effect_block(lines: &[String]) -> String {
    let mut css = String::from(".atelier-display-effect {\n");
    for line in lines {
        css.push_str("  ");
        css.push_str(line);
        css.push('\n');
    }
    css.push('}');
    css
}

/// Builds the `:root` block and the text-effect rule for a style.
///
/// Byte-exact port of `CodeExporter.buildCssVariables`: the `:root` comment,
/// every custom property in source order, the quoted font families with their
/// generic fallbacks, `--display-tracking: {tracking}em`, a blank line, and
/// then [`build_text_effect_css`]. Numbers go through [`js_number`] so `14`
/// and `-0.02` match JavaScript instead of Rust's float `Display`.
pub fn build_css_variables(
    style: &VisualStyle,
    tokens: &VisualStyleTokens,
    effect: TextEffectPreset,
    tracking_em: f64,
) -> String {
    let lines = [
        ":root {".to_string(),
        format!("  /* Estilo {}: {} */", style.code, style.name),
        format!("  --color-bg: {};", tokens.bg),
        format!("  --color-surface: {};", tokens.surface),
        format!("  --color-card: {};", tokens.card),
        format!("  --color-text: {};", tokens.text),
        format!("  --color-muted: {};", tokens.muted_text),
        format!("  --color-accent: {};", tokens.accent),
        format!("  --color-accent-secondary: {};", tokens.accent_secondary),
        format!("  --border-color: {};", tokens.border_color),
        format!("  --border-width: {}px;", js_number(tokens.border_width_px)),
        format!("  --radius-base: {}px;", js_number(tokens.radius_px)),
        format!("  --shadow-elevation: {};", tokens.shadow_css),
        format!("  --font-display: '{}', sans-serif;", tokens.display_font),
        format!("  --font-body: '{}', sans-serif;", tokens.body_font),
        format!("  --font-mono: '{}', monospace;", tokens.mono_font),
        format!("  --display-tracking: {}em;", js_number(tracking_em)),
        "}".to_string(),
    ];
    format!(
        "{}\n\n{}",
        lines.join("\n"),
        build_text_effect_css(tokens, effect)
    )
}

/// Builds the `.atelier-display-effect` rule for one text-effect preset.
///
/// Ports the `switch` of `CodeExporter.buildTextEffectCss`. `arch` and `none`
/// fall to the default arm, exactly like the TypeScript `default`.
pub fn build_text_effect_css(tokens: &VisualStyleTokens, effect: TextEffectPreset) -> String {
    match effect {
        TextEffectPreset::Shadow3d => effect_block(&[format!(
            "text-shadow: 2px 2px 0 {}, 4px 4px 0 {}, 6px 6px 14px rgba(0, 0, 0, 0.35);",
            tokens.accent, tokens.accent_secondary
        )]),
        TextEffectPreset::Outline => effect_block(&[
            "color: transparent;".to_string(),
            format!("-webkit-text-stroke: 1.5px {};", tokens.text),
            format!("text-shadow: 3px 3px 0 {};", tokens.accent),
        ]),
        TextEffectPreset::DoubleLayer => effect_block(&[format!(
            "text-shadow: -2px -2px 0 {}, 3px 3px 0 {};",
            tokens.accent, tokens.accent_secondary
        )]),
        TextEffectPreset::Metallic => effect_block(&[
            format!(
                "background: linear-gradient(135deg, {} 0%, {} 45%, #ffffff 55%, {} 100%);",
                tokens.text, tokens.accent, tokens.accent_secondary
            ),
            "-webkit-background-clip: text;".to_string(),
            "background-clip: text;".to_string(),
            "color: transparent;".to_string(),
        ]),
        TextEffectPreset::None | TextEffectPreset::Arch => {
            effect_block(&["color: var(--color-text);".to_string()])
        }
    }
}
