//! Self-contained Paged Media document shell.
//!
//! Ports `DesignSystemResources.buildSystemDocHtml` and its three private body
//! builders (`buildEditorialDocBody`, `buildInteractiveModeBody`,
//! `buildPatternModeBody`) from the Atelier Angular service. The structural
//! pattern markup is delegated to [`crate::paged::pattern`], which is still a
//! stub until P1-8b: this module only owns the shell.
//!
//! Two JavaScript details are reproduced on purpose, because the source
//! interpolates them directly into the HTML:
//!
//! - Numbers use `String(number)` formatting, not Rust's `Display` for every
//!   range: values at or above `1e21` or below `1e-6` switch to exponential
//!   notation, and `-0` prints as `0`.
//! - `Math.round` rounds halves towards positive infinity, so `-2.5` becomes
//!   `-2`, not `-3`.
//!
//! Escaping reuses [`crate::export::escape::esc`]: the TypeScript variant only
//! differs by `String(value)` on non-string inputs, and every value interpolated
//! here is already a `&str` or is formatted explicitly (`esc` of an enum label,
//! [`js_number_to_string`] for numbers).

use serde::{Deserialize, Serialize};

use crate::export::escape::esc;
use crate::model::{
    ColorSchemeMode, InfoproductTemplate, InkCoverageMode, PaperFormat, ProductNiche,
    ResourceBundlePayload, StyleSnippetResult, SystemDocSubMode,
};
use crate::paged::pattern::build_pattern_markup;

/// Everything the Paged Media shell needs to render one document.
///
/// Mirrors the TypeScript `SystemDocRenderInput` of
/// `design-system-resources.ts`. The product and bundle carry the catalog data;
/// the snippet is optional and only used by the editorial and interactive
/// bodies.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemDocRenderInput {
    /// Resolved theme identifier, already mapped from the visual style.
    pub theme_id: String,
    /// Structural pattern identifier.
    pub pattern_id: String,
    /// Document body mode.
    pub sub_mode: SystemDocSubMode,
    /// Paper format of the print contract.
    pub paper: PaperFormat,
    /// Color scheme mode.
    pub scheme: ColorSchemeMode,
    /// Ink coverage mode.
    pub ink_coverage: InkCoverageMode,
    /// Brand name shown across the document.
    pub brand_name: String,
    /// Badge line of the header.
    pub badge: String,
    /// Document headline.
    pub headline: String,
    /// Document subheadline.
    pub subheadline: String,
    /// Primary call to action.
    pub cta_primary: String,
    /// Author line.
    pub author: String,
    /// Module titles used by the table of contents and the invoice.
    pub module_titles: Vec<String>,
    /// Active catalog product.
    pub product: InfoproductTemplate,
    /// Resolved CSS bundle of theme, pattern, and core layers.
    pub bundle: ResourceBundlePayload,
    /// Optional style snippet embedded in the document.
    pub snippet: Option<StyleSnippetResult>,
}

/// Renders the full self-contained HTML document.
///
/// Byte-for-byte port of `buildSystemDocHtml`: the paper/orientation contract,
/// the nine font families, the three CSS layers plus the sandbox shell, and the
/// body selected by [`SystemDocSubMode`].
pub fn build_system_doc_html(input: &SystemDocRenderInput) -> String {
    let paper_attr = match input.paper {
        PaperFormat::Landscape => "data-paper=\"A4\" data-orientation=\"landscape\"".to_string(),
        paper => format!("data-paper=\"{}\"", esc(paper_str(paper))),
    };

    let safe_component_css = match &input.snippet {
        Some(snippet) => format!(
            "{}\n{}\n{}",
            snippet.tokens_css, snippet.layout_css, snippet.component_css
        ),
        None => String::new(),
    };
    let safe_component_html = match &input.snippet {
        Some(snippet) => sanitize_snippet_html(&snippet.component_html),
        None => String::new(),
    };

    let pattern_markup = build_pattern_markup(&input.pattern_id, input);
    let body_markup = match input.sub_mode {
        SystemDocSubMode::InteractiveCss => {
            build_interactive_mode_body(input, &safe_component_html, &pattern_markup)
        }
        SystemDocSubMode::PatternShowcase => build_pattern_mode_body(input, &pattern_markup),
        SystemDocSubMode::EditorialDoc => {
            build_editorial_doc_body(input, &pattern_markup, &safe_component_html)
        }
    };

    let style = format!(
        "{core_css}\n\n{theme_css}\n\n{pattern_css}\n\n{SHELL_CSS}\n{safe_component_css}\n  </style>",
        core_css = input.bundle.core_css,
        theme_css = input.bundle.theme_css,
        pattern_css = input.bundle.pattern_css,
    );

    format!(
        r##"<!DOCTYPE html>
<html lang="es" data-theme="{theme}" data-scheme="{scheme}" data-ink-coverage="{ink}">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>{brand} — {headline}</title>
  <link rel="preconnect" href="https://fonts.googleapis.com" />
  <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin />
  <link href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700;800&family=Space+Grotesk:wght@500;700&family=Playfair+Display:ital,wght@0,600;0,700;1,600&family=Source+Serif+4:ital,wght@0,400;0,600;1,400&family=EB+Garamond:ital,wght@0,500;0,700;1,500&family=Cinzel:wght@600;700&family=JetBrains+Mono:wght@400;600&family=Barlow+Condensed:wght@600;700&family=Cormorant+Garamond:ital,wght@0,500;0,700;1,500&display=swap" rel="stylesheet" />
  <style>
{style}
</head>
<body>
  <article data-component="doc" {paper_attr} data-running-title="{brand} · {theme_title}" data-footer-note="Atelier Digital · Tema {theme} · Formato {paper}">
    {body_markup}
  </article>
</body>
</html>"##,
        theme = esc(&input.theme_id),
        scheme = scheme_str(input.scheme),
        ink = ink_coverage_str(input.ink_coverage),
        brand = esc(&input.brand_name),
        headline = esc(&input.headline),
        theme_title = esc(&input.bundle.theme_title),
        paper = esc(paper_str(input.paper)),
    )
}

/// Sandbox shell and interactive snippet overrides appended after the three CSS
/// layers. Kept as one literal so the CSS braces never collide with `format!`.
const SHELL_CSS: &str = r#"/* Sandbox shell & interactive snippet overrides */
body {
  padding: 20px;
  background-color: var(--sys-surface-sunken);
}
@media print {
  body { padding: 0; background: none; }
}
.atelier-snippet-stage {
  display: grid;
  place-items: center;
  padding: 28px;
  border: 1px dashed var(--sys-border-strong);
  border-radius: var(--sys-radius-base);
  background: var(--sys-surface-sunken);
  margin-block: 16px;
}"#;

/// Editorial document body: cover, TOC, KPIs, WCAG callout, pattern section,
/// optional snippet section, invoice, print checkbox, signature, and footer.
fn build_editorial_doc_body(
    input: &SystemDocRenderInput,
    pattern_markup: &str,
    snippet_html: &str,
) -> String {
    let kpis: String = input
        .product
        .sample_content
        .metrics
        .iter()
        .enumerate()
        .map(|(idx, metric)| {
            format!(
                r##"
      <div data-component="kpi">
        <span data-part="label">{label}</span>
        <strong data-part="value">{value}</strong>
        <span data-part="delta" data-direction="up">+{delta}% verificado</span>
      </div>"##,
                label = esc(&metric.label),
                value = esc(&metric.value),
                delta = 14 + idx * 9,
            )
        })
        .collect();

    let toc_entries: String = input
        .module_titles
        .iter()
        .enumerate()
        .map(|(idx, module)| {
            format!(
                r##"
      <a href="#sec-0{anchor}" data-part="entry" data-level="1">
        <span data-part="title">{title}</span>
        <span data-part="leader"></span>
        <span data-part="page">0{page}</span>
      </a>"##,
                anchor = idx + 1,
                title = esc(module),
                page = idx + 2,
            )
        })
        .collect();

    let unit = js_number_to_string(js_math_round(
        input.product.price_eur / input.module_titles.len().max(1) as f64,
    ));
    let deliverables = &input.product.sample_content.deliverables;
    let invoice_rows: String = input
        .module_titles
        .iter()
        .enumerate()
        .map(|(idx, module)| {
            let deliverable = deliverables
                .get(idx % deliverables.len().max(1))
                .filter(|value| !value.is_empty())
                .map(String::as_str)
                .unwrap_or("Implementación completa");
            format!(
                r##"
      <tr>
        <td data-part="description">
          <strong>{module}</strong>
          <span data-part="note">{deliverable}</span>
        </td>
        <td data-part="qty">01</td>
        <td data-part="unit">€{unit}</td>
        <td data-part="amount">€{unit}</td>
      </tr>"##,
                module = esc(module),
                deliverable = esc(deliverable),
            )
        })
        .collect();

    let snippet = input.snippet.as_ref();
    let snippet_section = if snippet_html.is_empty() {
        String::new()
    } else {
        format!(
            r##"<section data-component="doc-section" data-numbered id="sec-04">
      <span data-part="eyebrow">Componente Interactivo Nativo ({source_block})</span>
      <h2>{title}</h2>
      <div class="atelier-snippet-stage">
        {snippet_html}
      </div>
    </section>"##,
            source_block = esc(js_or(
                snippet.map(|snippet| snippet.source_block.as_str()),
                "CSS Vanilla",
            )),
            title = esc(js_or(
                snippet.map(|snippet| snippet.title.as_str()),
                "Componente del Estilo",
            )),
        )
    };

    let price = js_number_to_string(input.product.price_eur);

    format!(
        r##"
    <header data-component="doc-header">
      <span>{brand} · {badge}</span>
      <span data-part="folio">TEMA {theme} · {paper_upper}</span>
    </header>

    <section data-component="doc-cover">
      <div style="display:flex;justify-content:space-between;align-items:center;gap:16px;">
        <span data-component="badge" data-variant="outline">{theme_title}</span>
        <div data-component="stamp">
          <span>CERTIFICADO</span>
          <span data-part="sub">PAGED MEDIA · {theme}</span>
        </div>
      </div>
      <div data-part="principal">
        <h1 data-part="title">{headline}</h1>
        <p data-part="subtitle">{subheadline}</p>
      </div>
      <div data-part="meta">
        <span>Producto #{product_id} ({niche})</span>
        <span>·</span>
        <span>{author}</span>
        <span>·</span>
        <span>Patrón: {pattern_title}</span>
      </div>
    </section>

    <section data-component="doc-section" data-numbered id="sec-01">
      <span data-part="eyebrow">Índice y Estructura del Entregable</span>
      <h2>Tabla de Contenidos</h2>
      <nav data-component="doc-toc" aria-label="Tabla de contenidos">
        {toc_entries}
      </nav>
    </section>

    <section data-component="doc-section" data-numbered id="sec-02">
      <span data-part="eyebrow">Métricas Clave y Diagnóstico</span>
      <h2>Indicadores de Rendimiento</h2>
      <div data-primitive="grid-auto" style="--grid-min: 180px;">
        {kpis}
      </div>
      <div data-component="callout">
        <div data-part="icon">✦</div>
        <div data-part="body">
          <div data-part="title">Sistema Auditado WCAG AA y Paged Media</div>
          <p>Este documento utiliza tokens semánticos <code>--sys-*</code> con inversión automática <code>light-dark()</code>, líderes tipográficos reales en tabla de contenidos y reglas <code>@page</code> calibradas para impresión profesional.</p>
        </div>
      </div>
    </section>

    <section data-component="doc-section" data-numbered id="sec-03">
      <span data-part="eyebrow">Patrón Estructural Integrado</span>
      <h2>Arquitectura Visual: {pattern_title}</h2>
      {pattern_markup}
    </section>

    {snippet_section}

    <section data-component="doc-section" data-numbered id="sec-05">
      <span data-part="eyebrow">Desglose Comercial y Formalización</span>
      <h2>Hoja de Valoración y Aceptación</h2>
      <div data-component="invoice-lines" data-component-table>
        <div data-component="table" data-variant="zebra">
          <table>
            <thead>
              <tr>
                <th>Módulo / Entregable</th>
                <th data-numeric>Cant.</th>
                <th data-numeric>Unitario</th>
                <th data-numeric>Total</th>
              </tr>
            </thead>
            <tbody>
              {invoice_rows}
            </tbody>
          </table>
        </div>
      </div>

      <dl data-component="totals">
        <dt>Subtotal del Sistema</dt>
        <dd>€{price}.00</dd>
        <dt>Licencia Comercial Incluida</dt>
        <dd>Incluida</dd>
        <dt data-part="grand">Valor Total Pack</dt>
        <dd data-part="grand">€{price}.00</dd>
      </dl>

      <div style="display:flex;flex-wrap:wrap;justify-content:space-between;align-items:flex-end;gap:24px;margin-top:24px;">
        <label data-component="checkbox-print">
          <input type="checkbox" checked />
          <span>Aprobación de diseño, tipografía y exportación Print/PDF verificada</span>
        </label>
        <div data-component="signature-line">
          <div data-part="space"></div>
          <div data-part="rule"></div>
          <div data-part="label">Firma Autorizada · {brand}</div>
        </div>
      </div>
    </section>

    <footer data-component="doc-footer">
      <span>{author}</span>
      <span data-part="folio">ATELIER DIGITAL · PÁG. 01</span>
    </footer>"##,
        brand = esc(&input.brand_name),
        badge = esc(&input.badge),
        theme = esc(&input.theme_id),
        paper_upper = paper_str(input.paper).to_uppercase(),
        theme_title = esc(&input.bundle.theme_title),
        headline = esc(&input.headline),
        subheadline = esc(&input.subheadline),
        product_id = esc(&input.product.id),
        niche = esc(niche_str(input.product.niche)),
        author = esc(&input.author),
        pattern_title = esc(&input.bundle.pattern_title),
    )
}

/// Interactive CSS body: one live snippet stage plus the pattern compatibility
/// section.
fn build_interactive_mode_body(
    input: &SystemDocRenderInput,
    snippet_html: &str,
    pattern_markup: &str,
) -> String {
    let snippet = input.snippet.as_ref();
    let preview = if snippet_html.is_empty() {
        format!(
            r##"<div data-component="callout"><div data-part="icon">!</div><div data-part="body"><div data-part="title">Vista previa del tema {theme}</div><p>Este tema usa los tokens semánticos del sistema.</p></div></div>"##,
            theme = esc(&input.theme_id),
        )
    } else {
        snippet_html.to_string()
    };

    format!(
        r##"
    <header data-component="doc-header">
      <span>COMPONENTE CSS VANILLA PURO · ESTILO {style_id}</span>
      <span data-part="folio">{source_block}</span>
    </header>

    <section data-component="doc-section">
      <span data-part="eyebrow">{category}</span>
      <h1>{title}</h1>
      <p class="u-lead">{subtitle}</p>

      <div class="atelier-snippet-stage" style="min-height:260px;">
        {preview}
      </div>

      <div data-component="callout" data-variant="outline">
        <div data-part="icon">⚡</div>
        <div data-part="body">
          <div data-part="title">Interactúa directamente arriba</div>
          <p>Pasa el cursor, haz clic en los interruptores, pestañas o acordeones: toda la micro-interacción funciona con CSS nativo puro (<code>:hover</code>, <code>:checked</code>, <code>:focus-visible</code>, <code>@keyframes</code>).</p>
        </div>
      </div>
    </section>

    <section data-component="doc-section">
      <span data-part="eyebrow">Compatibilidad con Patrón Estructural</span>
      <h3>Patrón Activo: {pattern_title}</h3>
      {pattern_markup}
    </section>

    <footer data-component="doc-footer">
      <span>{brand} · {cta_primary}</span>
      <span data-part="folio">0% TAILWIND · 100% CSS</span>
    </footer>"##,
        style_id = esc(js_or(
            snippet.map(|snippet| snippet.style_id.as_str()),
            &input.theme_id,
        )),
        source_block = esc(js_or(
            snippet.map(|snippet| snippet.source_block.as_str()),
            "CSS Nativo",
        )),
        category = esc(js_or(
            snippet.map(|snippet| snippet.category.as_str()),
            "Micro-Interacción Nativa",
        )),
        title = esc(js_or(
            snippet.map(|snippet| snippet.title.as_str()),
            &input.bundle.theme_title,
        )),
        subtitle = esc(js_or(
            snippet.map(|snippet| snippet.subtitle.as_str()),
            &input.subheadline,
        )),
        pattern_title = esc(&input.bundle.pattern_title),
        brand = esc(&input.brand_name),
        cta_primary = esc(&input.cta_primary),
    )
}

/// Pattern showcase body: header, composition architecture section, and footer.
fn build_pattern_mode_body(input: &SystemDocRenderInput, pattern_markup: &str) -> String {
    format!(
        r##"
    <header data-component="doc-header">
      <span>PATRÓN ESTRUCTURAL · {pattern_upper}</span>
      <span data-part="folio">TEMA {theme} · {paper_upper}</span>
    </header>

    <section data-component="doc-section">
      <span data-part="eyebrow">Arquitectura de Composición ({pattern_id})</span>
      <h1>{headline}</h1>
      <p class="u-lead">{subheadline}</p>
      <div style="margin-block: 24px;">
        {pattern_markup}
      </div>
    </section>

    <footer data-component="doc-footer">
      <span>{brand} · {author}</span>
      <span data-part="folio">{pattern_id_upper}</span>
    </footer>"##,
        pattern_upper = input.bundle.pattern_title.to_uppercase(),
        theme = esc(&input.theme_id),
        paper_upper = paper_str(input.paper).to_uppercase(),
        pattern_id = esc(&input.pattern_id),
        headline = esc(&input.headline),
        subheadline = esc(&input.subheadline),
        brand = esc(&input.brand_name),
        author = esc(&input.author),
        pattern_id_upper = input.pattern_id.to_uppercase(),
    )
}

/// Serialized label of a paper format, matching the TypeScript union member.
fn paper_str(paper: PaperFormat) -> &'static str {
    match paper {
        PaperFormat::A4 => "A4",
        PaperFormat::Letter => "Letter",
        PaperFormat::Legal => "Legal",
        PaperFormat::A5 => "A5",
        PaperFormat::A3 => "A3",
        PaperFormat::Landscape => "landscape",
    }
}

/// Serialized label of a color scheme.
fn scheme_str(scheme: ColorSchemeMode) -> &'static str {
    match scheme {
        ColorSchemeMode::Light => "light",
        ColorSchemeMode::Dark => "dark",
    }
}

/// Serialized label of an ink coverage mode.
fn ink_coverage_str(ink: InkCoverageMode) -> &'static str {
    match ink {
        InkCoverageMode::Low => "low",
        InkCoverageMode::Medium => "medium",
        InkCoverageMode::High => "high",
    }
}

/// Display label of a product niche, matching the TypeScript union member.
fn niche_str(niche: ProductNiche) -> &'static str {
    match niche {
        ProductNiche::Consultoria => "Consultoría",
        ProductNiche::Branding => "Branding",
        ProductNiche::Creadores => "Creadores",
        ProductNiche::Educacion => "Educación",
        ProductNiche::Finanzas => "Finanzas",
        ProductNiche::SaludYCoaching => "Salud y Coaching",
        ProductNiche::MarketingYGrowth => "Marketing y Growth",
    }
}

/// JavaScript `value || fallback`: `None` and the empty string are falsy.
fn js_or<'a>(value: Option<&'a str>, fallback: &'a str) -> &'a str {
    match value {
        Some(value) if !value.is_empty() => value,
        _ => fallback,
    }
}

/// JavaScript `String(number)` for finite doubles.
///
/// Rust's `Display` already prints the shortest round-trip digits, which is the
/// same digit string JavaScript uses; only the notation differs. JavaScript
/// switches to exponential form at `1e21` and below `1e-6`, and prints `-0` as
/// `0`.
fn js_number_to_string(value: f64) -> String {
    if value.is_nan() {
        return "NaN".to_string();
    }
    if value.is_infinite() {
        return if value > 0.0 { "Infinity" } else { "-Infinity" }.to_string();
    }
    if value == 0.0 {
        return "0".to_string();
    }
    let magnitude = value.abs();
    if magnitude >= 1e21 || magnitude < 1e-6 {
        let scientific = format!("{value:e}");
        let (mantissa, exponent) = scientific
            .split_once('e')
            .expect("LowerExp always emits an exponent");
        if exponent.starts_with('-') {
            format!("{mantissa}e{exponent}")
        } else {
            format!("{mantissa}e+{exponent}")
        }
    } else {
        format!("{value}")
    }
}

/// JavaScript `Math.round`: halves round towards positive infinity.
///
/// The only caller formats the result through [`js_number_to_string`], so the
/// signed zero of `Math.round(-0.5)` is unobservable: both print `0`.
fn js_math_round(value: f64) -> f64 {
    if !value.is_finite() || value.fract() == 0.0 {
        return value;
    }
    let floor = value.floor();
    if value - floor >= 0.5 {
        floor + 1.0
    } else {
        floor
    }
}

/// Strips script blocks and inline event handlers from snippet HTML.
///
/// Byte-for-byte port of the TypeScript sanitizer:
///
/// - `/<script[\s\S]*?<\/script>/gi` removes from the first `<script` through the
///   next `</script>`; an unterminated `<script` is left untouched, exactly like
///   the non-greedy regex that needs its closing tag.
/// - `/\son[a-z]+\s*=\s*("[^"]*"|'[^']*'|[^\s>]+)/gi` removes one leading
///   whitespace character, the `on…` name, and the attribute value. The value
///   alternatives are tried in order, so an unterminated quoted value falls back
///   to the unquoted branch.
///
/// Both expressions are case-insensitive with JavaScript semantics: matching
/// is ASCII case folding only, so a non-ASCII character never joins an ASCII
/// class (see [`js_ci_matches_ascii`]).
pub fn sanitize_snippet_html(html: &str) -> String {
    strip_event_attributes(&strip_script_blocks(html))
}

/// Removes `<script…>…</script>` blocks, case-insensitively.
fn strip_script_blocks(html: &str) -> String {
    const OPEN: &str = "<script";
    const CLOSE: &str = "</script>";

    let chars: Vec<char> = html.chars().collect();
    let mut out = String::with_capacity(html.len());
    let mut index = 0;
    while index < chars.len() {
        if matches_literal_ci(&chars, index, OPEN) {
            if let Some(close) = find_literal_ci(&chars, index + OPEN.chars().count(), CLOSE) {
                index = close + CLOSE.chars().count();
                continue;
            }
        }
        out.push(chars[index]);
        index += 1;
    }
    out
}

/// Removes `on…="…"` attributes, case-insensitively.
fn strip_event_attributes(html: &str) -> String {
    let chars: Vec<char> = html.chars().collect();
    let mut out = String::with_capacity(html.len());
    let mut index = 0;
    while index < chars.len() {
        match match_event_attribute(&chars, index) {
            Some(end) => index = end,
            None => {
                out.push(chars[index]);
                index += 1;
            }
        }
    }
    out
}

/// End of the event-attribute match starting at `start`, if any.
fn match_event_attribute(chars: &[char], start: usize) -> Option<usize> {
    if !is_js_whitespace(*chars.get(start)?) {
        return None;
    }
    let mut index = start + 1;
    if !js_ci_matches_ascii(*chars.get(index)?, 'o') {
        return None;
    }
    if !js_ci_matches_ascii(*chars.get(index + 1)?, 'n') {
        return None;
    }
    index += 2;

    let mut letters = 0;
    while index < chars.len() && is_js_alpha_ci(chars[index]) {
        index += 1;
        letters += 1;
    }
    if letters == 0 {
        return None;
    }

    while index < chars.len() && is_js_whitespace(chars[index]) {
        index += 1;
    }
    if chars.get(index) != Some(&'=') {
        return None;
    }
    index += 1;
    while index < chars.len() && is_js_whitespace(chars[index]) {
        index += 1;
    }

    match chars.get(index) {
        Some('"') => {
            if let Some(close) = chars[index + 1..].iter().position(|&ch| ch == '"') {
                return Some(index + 1 + close + 1);
            }
            // The JS regex tries the alternatives in order: when the quoted
            // branch has no closing quote, `[^\s>]+` still matches from the
            // opening quote.
            unquoted_end(chars, index)
        }
        Some('\'') => {
            if let Some(close) = chars[index + 1..].iter().position(|&ch| ch == '\'') {
                return Some(index + 1 + close + 1);
            }
            unquoted_end(chars, index)
        }
        _ => unquoted_end(chars, index),
    }
}

/// End of the unquoted `[^\s>]+` alternative starting at `start`, if non-empty.
fn unquoted_end(chars: &[char], start: usize) -> Option<usize> {
    let mut end = start;
    while end < chars.len() && !is_js_whitespace(chars[end]) && chars[end] != '>' {
        end += 1;
    }
    if end == start {
        None
    } else {
        Some(end)
    }
}

/// Whether `expected` (an ASCII letter) matches `ch` under JavaScript `/i`.
///
/// JavaScript's non-Unicode `/i` matching never folds a non-ASCII character
/// into an ASCII class (verified with Node/V8: `ſ` does not match `s`), so only
/// ASCII letters participate. That is also the safe direction for a sanitizer:
/// an attribute named `onſclick` is not an event handler to an HTML parser.
fn js_ci_matches_ascii(ch: char, expected: char) -> bool {
    ch.is_ascii() && ch.eq_ignore_ascii_case(&expected)
}

/// Whether `ch` satisfies `[a-z]` under JavaScript `/i`.
fn is_js_alpha_ci(ch: char) -> bool {
    ch.is_ascii_alphabetic()
}

/// JavaScript `\s`: Unicode whitespace plus the byte-order mark.
fn is_js_whitespace(ch: char) -> bool {
    ch.is_whitespace() || ch == '\u{FEFF}'
}

/// Whether the ASCII literal `needle` starts at `start`, ignoring case like `/i`.
fn matches_literal_ci(chars: &[char], start: usize, needle: &str) -> bool {
    needle.chars().enumerate().all(|(offset, expected)| {
        chars
            .get(start + offset)
            .is_some_and(|&ch| js_ci_matches_ascii(ch, expected))
    })
}

/// First index at or after `from` where the ASCII literal `needle` matches.
fn find_literal_ci(chars: &[char], from: usize, needle: &str) -> Option<usize> {
    (from..chars.len()).find(|&index| matches_literal_ci(chars, index, needle))
}

#[cfg(test)]
mod tests {
    use super::{js_math_round, js_number_to_string, niche_str};
    use crate::model::ProductNiche;

    #[test]
    fn numbers_match_javascript_string_conversion() {
        // Expected values captured with Node: String(value).
        let cases = [
            (0.0, "0"),
            (-0.0, "0"),
            (1.0, "1"),
            (-1.0, "-1"),
            (0.5, "0.5"),
            (1.5, "1.5"),
            (2.5, "2.5"),
            (-2.5, "-2.5"),
            (14.0, "14"),
            (23.0, "23"),
            (32.0, "32"),
            (499.0, "499"),
            (1997.0, "1997"),
            (0.1, "0.1"),
            (0.30000000000000004, "0.30000000000000004"),
            (1e20, "100000000000000000000"),
            (1e21, "1e+21"),
            (1.5e21, "1.5e+21"),
            (1e-6, "0.000001"),
            (1e-7, "1e-7"),
            (1.2345678901234568e20, "123456789012345680000"),
            (123.456, "123.456"),
            (4503599627370495.0, "4503599627370495"),
            (5e-324, "5e-324"),
            (f64::NAN, "NaN"),
            (f64::INFINITY, "Infinity"),
            (f64::NEG_INFINITY, "-Infinity"),
        ];
        for (value, expected) in cases {
            assert_eq!(js_number_to_string(value), expected, "value {value:?}");
        }
    }

    #[test]
    fn rounding_matches_javascript_math_round() {
        // Expected values captured with Node: String(Math.round(value)).
        let cases = [
            (2.5, "3"),
            (-2.5, "-2"),
            (499.25, "499"),
            (0.49999999999999994, "0"),
            (4503599627370495.0, "4503599627370495"),
            (0.5, "1"),
            (-0.5, "0"),
            (1.5, "2"),
            (2.4999999999999996, "2"),
        ];
        for (value, expected) in cases {
            assert_eq!(
                js_number_to_string(js_math_round(value)),
                expected,
                "value {value:?}"
            );
        }
    }

    #[test]
    fn niche_labels_match_the_serde_representation() {
        for niche in [
            ProductNiche::Consultoria,
            ProductNiche::Branding,
            ProductNiche::Creadores,
            ProductNiche::Educacion,
            ProductNiche::Finanzas,
            ProductNiche::SaludYCoaching,
            ProductNiche::MarketingYGrowth,
        ] {
            let serialized = serde_json::to_value(niche).expect("niche serializes");
            assert_eq!(serialized, serde_json::Value::from(niche_str(niche)));
        }
    }
}
