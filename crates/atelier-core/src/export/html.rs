//! Standalone HTML exporter.
//!
//! Ports `CodeExporter.buildStandaloneHtml` from `code-exporter.ts`, together
//! with its `encodeURIComponent` font link. The CSS variable block comes from
//! [`crate::tokens::build_css_variables`] and the header emblem from
//! [`crate::export::svg::build_vector_svg`], exactly like the Angular service.

use crate::model::VectorAssetItem;
use crate::tokens::{build_css_variables, js_number};

use super::escape::esc;
use super::svg::build_vector_svg;
use super::ExportPayload;

/// Paragraph used by a module card when no deliverable can be cycled in.
///
/// Mirrors the TypeScript `|| 'Sistema estructurado listo para personalizar e
/// implementar.'`: it applies when the deliverables list is empty, when the
/// cycled index is out of range, and when the cycled deliverable is the empty
/// string (falsy in JavaScript).
const DELIVERABLE_FALLBACK: &str = "Sistema estructurado listo para personalizar e implementar.";

/// Escapes a string like the JavaScript `encodeURIComponent`.
///
/// `A-Z`, `a-z`, `0-9`, `-`, `_`, `.`, `!`, `~`, `*`, `'`, `(` and `)` are kept;
/// every other byte of the UTF-8 encoding becomes uppercase `%XX` hex. The
/// unescaped set is exactly the one of the ECMAScript built-in, so `!'()*`
/// survive and a space becomes `%20`, never `+`.
pub fn js_encode_uri_component(input: &str) -> String {
    let mut encoded = String::with_capacity(input.len());
    for &byte in input.as_bytes() {
        if is_uri_component_unreserved(byte) {
            encoded.push(char::from(byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

/// Characters `encodeURIComponent` leaves untouched.
fn is_uri_component_unreserved(byte: u8) -> bool {
    byte.is_ascii_alphanumeric()
        || matches!(
            byte,
            b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
        )
}

/// Renders the module cards, cycling the product deliverables by index.
fn module_cards(payload: &ExportPayload) -> String {
    let deliverables = &payload.product.sample_content.deliverables;
    // `deliverables?.length || 1`: an empty list cycles with a modulus of 1.
    let cycle = if deliverables.is_empty() {
        1
    } else {
        deliverables.len()
    };
    payload
        .module_titles
        .iter()
        .enumerate()
        .map(|(index, title)| {
            let deliverable = deliverables
                .get(index % cycle)
                .filter(|deliverable| !deliverable.is_empty())
                .map_or(DELIVERABLE_FALLBACK, String::as_str);
            format!(
                "\n      <article class=\"card\">\n        <span class=\"mono-kicker\">MÓDULO 0{}</span>\n        <h3>{}</h3>\n        <p>{}</p>\n      </article>",
                js_number((index + 1) as f64),
                esc(title),
                esc(deliverable),
            )
        })
        .collect::<Vec<_>>()
        .join("")
}

/// Renders the metrics strip from the sample content.
fn metrics(payload: &ExportPayload) -> String {
    payload
        .product
        .sample_content
        .metrics
        .iter()
        .map(|metric| {
            format!(
                "\n      <div class=\"metric\">\n        <div class=\"metric-value\">{}</div>\n        <div class=\"metric-label\">{}</div>\n      </div>",
                esc(&metric.value),
                esc(&metric.label),
            )
        })
        .collect::<Vec<_>>()
        .join("")
}

/// Renders a complete standalone landing page for a payload.
///
/// `vector_assets` replaces the `VECTOR_ASSETS` import of the Angular service,
/// following the same convention as
/// [`crate::export::prompt::build_architectural_prompt`]: the payload carries
/// the selected id but not the library, and this crate embeds no data. The
/// lookup falls back to the first asset, and an empty library panics because
/// the TypeScript version would throw reading `primitives` of `undefined`.
///
/// The document is byte-exact with the TypeScript template literal: fixed
/// `lang="es"`, the Google Fonts link, the raw optional growth tag and campaign
/// block (empty strings are falsy and therefore omitted, but their indented
/// line remains), the CSS variable block, the fixed shell CSS, the 36px SVG
/// emblem, the hero, the metrics, the module grid, and the footer, with every
/// interpolated text going through [`esc`].
pub fn build_standalone_html(payload: &ExportPayload, vector_assets: &[VectorAssetItem]) -> String {
    let tokens = &payload.tokens;
    let css_vars = build_css_variables(
        &payload.style,
        tokens,
        payload.text_effect,
        payload.text_tracking,
    );
    let svg_icon = build_vector_svg(&payload.vector_asset_id, tokens, 36, vector_assets);
    // `${t.isDark ? '#0B0D11' : '#FFFFFF'}`
    let button_color = if tokens.is_dark { "#0B0D11" } else { "#FFFFFF" };
    let shell_css = SHELL_CSS.replace("__BTN_COLOR__", button_color);
    let modules = module_cards(payload);
    let metrics = metrics(payload);

    // `encodeURIComponent(displayFont) + ':wght@...' + encodeURIComponent(bodyFont) + ':wght@...'`
    let font_import = format!(
        "{}:wght@500;600;700;800&family={}:wght@400;500;700",
        js_encode_uri_component(&tokens.display_font),
        js_encode_uri_component(&tokens.body_font),
    );
    // `${tag ? tag : ''}`: `None` and `Some("")` both render nothing.
    let growth = payload.growth_tracking_tag.as_deref().unwrap_or("");
    // `${embed ? `<div ...>${embed}</div>` : ''}`
    let campaign = payload
        .campaign_embed_html
        .as_deref()
        .filter(|embed| !embed.is_empty())
        .map(|embed| format!("<div style=\"padding:16px 32px 0;\">{embed}</div>"))
        .unwrap_or_default();

    let brand = esc(&payload.brand_name);
    let headline = esc(&payload.headline);
    let badge = esc(&payload.badge);
    let style_name = esc(&payload.style.name);

    format!(
        r##"<!DOCTYPE html>
<html lang="es">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>{brand} — {headline}</title>
  <link rel="preconnect" href="https://fonts.googleapis.com" />
  <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin />
  <link href="https://fonts.googleapis.com/css2?family={font_import}&family=JetBrains+Mono:wght@400;600&display=swap" rel="stylesheet" />
  {growth}
  <style>
{css_vars}
{shell_css}
  </style>
</head>
<body>
  <main class="shell">
    <header>
      <div class="brand-lockup">
        {svg_icon}
        <div class="brand">{brand}</div>
      </div>
      <div class="nav-meta">{badge} · {style_name}</div>
    </header>
    {campaign}
    <section class="hero">
      <span class="kicker">{badge}</span>
      <h1 class="atelier-display-effect">{headline}</h1>
      <p class="lead">{subheadline}</p>
      <div class="actions">
        <a href="#modulos" data-atelier-event="checkout_start" class="btn-primary">{cta_primary}</a>
        <a href="#modulos" data-atelier-event="lead_download" class="btn-secondary">{cta_secondary}</a>
      </div>
    </section>
    <section class="metrics">{metrics}</section>
    <section id="modulos" class="grid">{modules}</section>
    <footer>
      <span>{author}</span>
      <span>Estilo {style_code} · {style_name}</span>
    </footer>
  </main>
</body>
</html>"##,
        brand = brand,
        headline = headline,
        font_import = font_import,
        growth = growth,
        css_vars = css_vars,
        shell_css = shell_css,
        svg_icon = svg_icon,
        badge = badge,
        style_name = style_name,
        campaign = campaign,
        subheadline = esc(&payload.subheadline),
        cta_primary = esc(&payload.cta_primary),
        cta_secondary = esc(&payload.cta_secondary),
        metrics = metrics,
        modules = modules,
        author = esc(&payload.author),
        style_code = esc(&payload.style.code),
    )
}

/// Fixed shell styles of the standalone page.
///
/// Transcribed byte for byte from the template literal, including the single
/// `__BTN_COLOR__` placeholder that [`build_standalone_html`] substitutes with
/// the dark/light button text color.
const SHELL_CSS: &str = r#"    * { box-sizing: border-box; margin: 0; padding: 0; }
    body {
      background: var(--color-bg);
      color: var(--color-text);
      font-family: var(--font-body);
      line-height: 1.6;
      padding: 24px;
    }
    .shell {
      max-width: 1120px;
      margin: 0 auto;
      background: var(--color-surface);
      border: var(--border-width) solid var(--border-color);
      border-radius: var(--radius-base);
      box-shadow: var(--shadow-elevation);
      overflow: hidden;
    }
    header {
      display: flex;
      justify-content: space-between;
      align-items: center;
      padding: 20px 32px;
      border-bottom: var(--border-width) solid var(--border-color);
    }
    .brand-lockup {
      display: flex;
      align-items: center;
      gap: 12px;
    }
    .brand {
      font-family: var(--font-display);
      font-weight: 700;
      font-size: 18px;
      letter-spacing: -0.02em;
    }
    .nav-meta {
      font-family: var(--font-mono);
      font-size: 12px;
      color: var(--color-muted);
    }
    .hero {
      padding: 64px 32px;
      border-bottom: var(--border-width) solid var(--border-color);
    }
    .kicker {
      font-family: var(--font-mono);
      font-size: 12px;
      color: var(--color-accent);
      margin-bottom: 14px;
      display: block;
    }
    h1 {
      font-family: var(--font-display);
      font-size: clamp(32px, 5vw, 56px);
      line-height: 1.08;
      letter-spacing: var(--display-tracking);
      margin-bottom: 20px;
      max-width: 18ch;
    }
    .lead {
      color: var(--color-muted);
      font-size: 18px;
      max-width: 60ch;
      margin-bottom: 32px;
    }
    .actions { display: flex; gap: 12px; flex-wrap: wrap; }
    .btn-primary {
      background: var(--color-accent);
      color: __BTN_COLOR__;
      font-weight: 600;
      padding: 12px 24px;
      border-radius: var(--radius-base);
      text-decoration: none;
      border: none;
    }
    .btn-secondary {
      background: transparent;
      color: var(--color-text);
      padding: 12px 24px;
      border-radius: var(--radius-base);
      border: var(--border-width) solid var(--border-color);
      text-decoration: none;
    }
    .metrics {
      display: grid;
      grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
      border-bottom: var(--border-width) solid var(--border-color);
    }
    .metric {
      padding: 24px 32px;
      border-right: var(--border-width) solid var(--border-color);
    }
    .metric-value {
      font-family: var(--font-display);
      font-size: 28px;
      font-weight: 700;
    }
    .metric-label {
      font-size: 13px;
      color: var(--color-muted);
    }
    .grid {
      display: grid;
      grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
      gap: 20px;
      padding: 32px;
    }
    .card {
      background: var(--color-card);
      border: var(--border-width) solid var(--border-color);
      border-radius: var(--radius-base);
      padding: 24px;
    }
    .mono-kicker {
      font-family: var(--font-mono);
      font-size: 11px;
      color: var(--color-accent);
      display: block;
      margin-bottom: 8px;
    }
    .card h3 {
      font-family: var(--font-display);
      font-size: 18px;
      margin-bottom: 8px;
    }
    .card p { font-size: 14px; color: var(--color-muted); }
    footer {
      padding: 20px 32px;
      border-top: var(--border-width) solid var(--border-color);
      font-size: 13px;
      color: var(--color-muted);
      display: flex;
      justify-content: space-between;
      flex-wrap: wrap;
      gap: 12px;
    }"#;
