//! Structural pattern markup for the Paged Media document.
//!
//! Ports `buildPatternMarkup` and `buildGenericDiagramPattern` from the
//! Atelier Angular `DesignSystemResources` service. Every string is the
//! original TypeScript template literal: whitespace, punctuation and the
//! deliberately raw interpolations are preserved byte for byte.
//!
//! Two escaping rules differ per interpolation and are reproduced on purpose:
//!
//! - Most values are escaped once with [`esc`] before interpolation.
//! - `print-marks` interpolates `input.themeId` and `talmudic` interpolates
//!   `input.author` without escaping, exactly like the source.
//!
//! JavaScript `String.prototype.slice` counts UTF-16 code units, not Unicode
//! scalar values, so the two slices (`vertical-cjk` seal and the generic
//! headline clip) go through [`utf16_prefix`].

use crate::export::escape::esc;
use crate::paged::document::{js_number_to_string, SystemDocRenderInput};

/// Renders the structural pattern markup for `pattern_id`.
///
/// The sixteen named patterns mirror the TypeScript switch; any other
/// identifier falls back to the generic diagram.
pub fn build_pattern_markup(pattern_id: &str, input: &SystemDocRenderInput) -> String {
    let b = esc(&input.brand_name);
    let h = esc(&input.headline);
    let sub = esc(&input.subheadline);
    let m0 = esc(or_default(
        input.module_titles.first().map(String::as_str),
        "Sistema Base",
    ));
    let m1 = esc(or_default(
        input.module_titles.get(1).map(String::as_str),
        "Arquitectura",
    ));
    let m2 = esc(or_default(
        input.module_titles.get(2).map(String::as_str),
        "Implementación",
    ));
    let m3 = esc(or_default(
        input.module_titles.get(3).map(String::as_str),
        "Entrega Final",
    ));
    let metrics = &input.product.sample_content.metrics;
    let price = euro_price(input);
    let v0 = esc(or_default(
        metrics.first().map(|metric| metric.value.as_str()),
        "98%",
    ));
    let l0 = esc(or_default(
        metrics.first().map(|metric| metric.label.as_str()),
        "Eficiencia",
    ));
    let v1 = esc(or_default(
        metrics.get(1).map(|metric| metric.value.as_str()),
        &price,
    ));
    let l1 = esc(or_default(
        metrics.get(1).map(|metric| metric.label.as_str()),
        "Valor",
    ));
    let theme_raw = &input.theme_id;
    let author_raw = &input.author;

    match pattern_id {
        "split" => format!(
            r#"<div data-pattern="split" data-ratio="golden">
          <div data-part="panel" data-field="dark">
            <span data-component="badge" data-variant="outline">{b}</span>
            <h3 data-part="title">{h}</h3>
            <p>{sub}</p>
          </div>
          <div data-part="hinge"></div>
          <div data-part="panel" data-field="light">
            <h4>{m0}</h4>
            <p>{m1} · {m2} · {m3}</p>
            <div data-component="stat"><span data-part="label">{l0}</span><strong data-part="value">{v0}</strong></div>
            <div data-component="stat"><span data-part="label">{l1}</span><strong data-part="value">{v1}</strong></div>
          </div>
        </div>"#,
        ),

        "mondrian" => format!(
            r#"<div data-pattern="mondrian">
          <div data-part="cell" data-span="4" data-rows="2" data-plane="red">
            <span data-part="meta">01 · {b}</span>
            <h3 data-part="title">{h}</h3>
          </div>
          <div data-part="cell" data-span="2">
            <span data-part="meta">{l0}</span>
            <strong>{v0}</strong>
          </div>
          <div data-part="cell" data-span="2" data-plane="yellow">
            <span data-part="meta">FASE 02</span>
            <strong>{m0}</strong>
          </div>
          <div data-part="cell" data-span="2" data-plane="blue">
            <span data-part="meta">FASE 03</span>
            <strong>{m1}</strong>
          </div>
          <div data-part="cell" data-span="2" data-plane="black">
            <span data-part="meta">VALOR</span>
            <strong>{v1}</strong>
          </div>
          <div data-part="cell" data-span="2">
            <span data-part="meta">ENTREGABLE</span>
            <strong>{m2}</strong>
          </div>
        </div>"#,
        ),

        "golden-grid" => format!(
            r#"<div data-pattern="golden-grid" data-construction>
          <div data-part="major">
            <span data-part="label">PROPORCIÓN ÁUREA · φ = 1.618</span>
            <h3>{h}</h3>
            <p>{sub}</p>
            <div data-part="figure">
              <svg viewBox="0 0 162 100" aria-hidden="true">
                <rect x="1" y="1" width="160" height="98" data-construction />
                <line x1="100" y1="1" x2="100" y2="99" data-construction />
                <line x1="100" y1="62" x2="161" y2="62" data-construction />
                <path d="M 100 99 A 99 99 0 0 1 1 1 M 100 1 A 61 61 0 0 1 161 62" data-construction />
              </svg>
            </div>
          </div>
          <div data-part="minor">
            <div data-part="ratio">1 : 1.618</div>
            <div data-part="label">{b}</div>
            <div data-part="subdivide">
              <div><strong>{m0}</strong><br/><small>{v0}</small></div>
              <div><strong>{m1}</strong><br/><small>{v1}</small></div>
            </div>
            <p>{m2} · {m3}</p>
          </div>
        </div>"#,
        ),

        "isometric" => format!(
            r#"<div data-pattern="isometric" data-guides style="--iso-columns: 3;">
          <div data-part="scene">
            <div data-part="cube"></div>
          </div>
          <div data-part="label">01 · {m0}</div>
          <div data-part="label">02 · {m1}</div>
          <div data-part="label">03 · {m2}</div>
        </div>"#,
        ),

        "comic-panels" => format!(
            r#"<div data-pattern="comic-panels">
          <div data-part="panel" data-span="4" data-rows="2" data-tone="action">
            <div data-part="halftone"></div>
            <span data-part="caption">{b}</span>
            <div data-part="bubble" data-variant="shout">{h}</div>
          </div>
          <div data-part="panel" data-span="2">
            <span data-part="sfx">{v0}!</span>
            <p>{m0}</p>
          </div>
          <div data-part="panel" data-span="2" data-tone="night">
            <div data-part="speedlines"></div>
            <div data-part="bubble">{m1}</div>
          </div>
          <div data-part="panel" data-span="6">
            <span data-part="caption">RESUMEN · {m2} · {m3}</span>
          </div>
        </div>"#,
        ),

        "print-marks" => format!(
            r#"<div data-pattern="print-marks">
          <div data-part="registration" data-corner="tl"></div>
          <div data-part="registration" data-corner="tr"></div>
          <div data-part="registration" data-corner="bl"></div>
          <div data-part="registration" data-corner="br"></div>
          <div data-part="crop"></div>
          <div data-part="sheet">
            <h3>{b} — Prueba de Preimpresión CMYK</h3>
            <p>{sub}</p>
            <div data-part="halftone">
              <strong>{m0}</strong> · {m1} · {m2}
            </div>
            <div data-part="color-bar">
              <div data-ink="c"></div>
              <div data-ink="m"></div>
              <div data-ink="y"></div>
              <div data-ink="k"></div>
              <div data-ink="overprint"></div>
            </div>
            <div data-part="slug">REGISTRO {theme_raw} · {b} · {v0}</div>
          </div>
        </div>"#,
        ),

        "talmudic" => format!(
            r#"<div data-pattern="talmudic" data-variant="131">
          <div data-part="rashi">
            <span data-part="voice">Glosa Crítica · {m1}</span>
            <p data-part="gloss"><strong>[a]</strong> {m2}: Estructura modular pensada para lectura analítica en paralelo.</p>
          </div>
          <div data-part="central">
            <span data-part="voice">Texto Principal · {b}</span>
            <p data-part="passage">{h}<span data-part="anchor">[a]</span>. {sub}</p>
          </div>
          <div data-part="tosafot">
            <span data-part="voice">Notas Ejecutivas · {m3}</span>
            <p data-part="gloss">{l0}: <strong>{v0}</strong> · {l1}: <strong>{v1}</strong></p>
          </div>
          <div data-part="marginalia">Edición Crítica · {author_raw}</div>
        </div>"#,
        ),

        "telemetry" => format!(
            r#"<div data-pattern="telemetry">
          <div data-part="circuit">
            <svg viewBox="0 0 220 140" aria-hidden="true">
              <path data-part="track-outline" d="M 30 105 C 20 35, 95 20, 145 35 C 195 50, 200 105, 140 115 C 90 120, 65 95, 30 105 Z" />
              <path data-sector="1" d="M 30 105 C 20 35, 95 20, 145 35" />
              <path data-sector="2" d="M 145 35 C 195 50, 200 105, 140 115" />
              <path data-sector="3" d="M 140 115 C 90 120, 65 95, 30 105" />
              <circle data-part="speed-trap" cx="145" cy="35" r="4" />
              <text data-part="corner-label" x="24" y="128">S1 / {m0}</text>
            </svg>
          </div>
          <div data-part="channels">
            <div data-part="channel">
              <span data-part="channel-name">THROTTLE</span>
              <svg viewBox="0 0 180 28"><path data-trace="throttle" d="M0,22 L40,6 L90,6 L130,18 L180,4" /></svg>
              <span data-part="channel-value">99%</span>
            </div>
            <div data-part="channel">
              <span data-part="channel-name">BRAKE</span>
              <svg viewBox="0 0 180 28"><path data-trace="brake" d="M0,24 L90,24 L110,6 L140,24 L180,24" /></svg>
              <span data-part="channel-value">4.2 G</span>
            </div>
            <div data-part="channel">
              <span data-part="channel-name">DELTA</span>
              <svg viewBox="0 0 180 28"><path data-trace="delta" d="M0,14 L60,10 L120,16 L180,7" /></svg>
              <span data-part="channel-value">-0.34s</span>
            </div>
          </div>
          <div data-part="lap">
            <div data-part="split" data-state="best"><span data-part="split-term">S1 · {m0}</span><span data-part="split-time">{v0}</span></div>
            <div data-part="split" data-state="personal"><span data-part="split-term">S2 · {m1}</span><span data-part="split-time">{v1}</span></div>
            <div data-part="split"><span data-part="split-term">S3 · {m2}</span><span data-part="split-time">1:18.402</span></div>
          </div>
        </div>"#,
        ),

        "tokamak" => format!(
            r#"<div data-pattern="tokamak">
          <div data-part="vessel"></div>
          <div data-part="plasma"></div>
          <div data-part="canvas">
            <svg viewBox="0 0 200 200" aria-hidden="true">
              <circle cx="100" cy="100" r="72" data-field="toroidal" data-running />
              <ellipse cx="100" cy="100" rx="58" ry="38" data-field="poloidal" data-running />
              <ellipse cx="100" cy="100" rx="38" ry="58" data-field="poloidal" />
              <text x="100" y="103" text-anchor="middle" data-part="energy">{b}</text>
            </svg>
          </div>
          <dl data-part="readout">
            <dt>{l0}</dt><dd data-critical>{v0}</dd>
            <dt>{l1}</dt><dd>{v1}</dd>
          </dl>
        </div>"#,
        ),

        "chessboard" => {
            let squares: String = (0..16)
                .map(|index| {
                    let dark = (index / 4 + index % 4) % 2 == 1;
                    let shade = if dark { "data-shade=\"dark\"" } else { "" };
                    let (piece, symbol) = match index {
                        5 => ("data-piece=\"gold\"", "♔"),
                        10 => ("data-piece=\"ink\"", "♛"),
                        _ => ("", ""),
                    };
                    format!("<div data-part=\"square\" {shade} {piece}>{symbol}</div>")
                })
                .collect();
            format!(
                r#"<div data-pattern="chessboard">
          <div data-part="board">
            {squares}
          </div>
          <div data-part="notation">
            <div data-part="move"><span data-part="move-no">01.</span> <strong data-critical>{m0}</strong></div>
            <div data-part="move"><span data-part="move-no">02.</span> <span>{m1}</span></div>
            <div data-part="move"><span data-part="move-no">03.</span> <span>{m2}</span></div>
            <div data-part="eval">{b} · {v0}</div>
          </div>
        </div>"#,
            )
        }

        "ticker-tape" => format!(
            r#"<div data-pattern="ticker-tape">
          <div data-part="roll" data-running>
            <div data-part="quote"><span data-part="symbol">{b}</span><span data-part="price">{v1}</span><span data-part="change" data-direction="up">+{v0}</span></div>
            <div data-part="quote"><span data-part="symbol">{m0}</span><span data-part="price">100.4</span><span data-part="change" data-direction="up">+4.2%</span></div>
            <div data-part="quote"><span data-part="symbol">{m1}</span><span data-part="price">84.1</span><span data-part="change" data-direction="down">-0.8%</span></div>
          </div>
          <div data-part="stamp">{h}</div>
        </div>"#,
        ),

        "vertical-cjk" => {
            let seal = utf16_prefix(&b, 2).to_uppercase();
            format!(
                r#"<div data-pattern="vertical-cjk">
          <div data-part="scroll">
            <div data-part="analect">
              <span data-part="number">01</span>
              <p>{h}</p>
              <span data-part="seal">{seal}</span>
            </div>
            <div data-part="translation">
              <p>{sub}</p>
              <span data-part="ref">{m0} · {m1}</span>
            </div>
          </div>
        </div>"#,
            )
        }

        "spectrum-band" => format!(
            r#"<div data-pattern="spectrum-band">
          <div data-part="prism"><strong>{b}</strong> · {h}</div>
          <div data-part="dispersion">
            <div data-part="band" data-variant="continuous"></div>
          </div>
          <div data-part="scale">
            <span data-band="1">380 nm · {m0}</span>
            <span data-band="2">520 nm · {m1}</span>
            <span data-band="3">680 nm · {m2}</span>
          </div>
          <div data-part="caption">{sub}</div>
        </div>"#,
        ),

        "metaballs" => format!(
            r#"<div data-pattern="metaballs" data-viscosity="high">
          <div data-part="goo">
            <div data-part="blob" data-size="lg" data-at="tl"></div>
            <div data-part="blob" data-tone="secondary" data-size="sm" data-at="br"></div>
            <div data-part="blob" data-tone="tertiary" data-at="c"></div>
          </div>
          <div data-part="content">
            <span data-part="meta">{b} · {v0}</span>
            <h3 data-part="title">{h}</h3>
            <p>{sub}</p>
          </div>
        </div>"#,
        ),

        "peirce" => format!(
            r#"<div data-pattern="peirce">
          <div data-part="figure">
            <svg viewBox="0 0 260 150" aria-hidden="true">
              <line x1="130" y1="24" x2="40" y2="126" data-edge="implication" />
              <line x1="130" y1="24" x2="220" y2="126" data-edge="contrariety" />
              <line x1="40" y1="126" x2="220" y2="126" data-edge="contradiction" />
              <circle cx="130" cy="24" r="10" data-vertex="representamen" />
              <circle cx="40" cy="126" r="10" data-vertex="object" />
              <circle cx="220" cy="126" r="10" data-vertex="interpretant" />
              <text x="130" y="10" text-anchor="middle" data-part="term">{m0}</text>
              <text x="40" y="146" text-anchor="middle" data-part="term">{m1}</text>
              <text x="220" y="146" text-anchor="middle" data-part="term">{m2}</text>
            </svg>
          </div>
          <div data-part="caption">
            <div data-part="title">{b} — Triada Semiótica</div>
            <p>{sub}</p>
          </div>
        </div>"#,
        ),

        "radial-yantra" => format!(
            r#"<div data-pattern="radial-yantra">
          <div data-part="bhupura">
            <div data-part="ring">
              <div data-part="ring" data-depth="2">
                <div data-part="canvas">
                  <svg viewBox="0 0 200 200" aria-hidden="true">
                    <polygon points="100,25 165,145 35,145" data-triangle="shiva" />
                    <polygon points="100,175 165,55 35,55" data-triangle="shakti" />
                    <circle cx="100" cy="100" r="8" data-bindu />
                    <text x="100" y="192" text-anchor="middle" data-part="bindu-label">{b}</text>
                  </svg>
                </div>
              </div>
            </div>
          </div>
          <div data-part="register">
            <div data-part="level"><span>NÚCLEO</span><strong>{h}</strong></div>
            <div data-part="level"><span>ORDEN</span><strong>{m0} · {m1}</strong></div>
          </div>
        </div>"#,
        ),

        _ => build_generic_diagram_pattern(pattern_id, input),
    }
}

/// Generic diagram fallback for pattern identifiers without a dedicated markup.
fn build_generic_diagram_pattern(pattern_id: &str, input: &SystemDocRenderInput) -> String {
    let b = esc(&input.brand_name);
    let h = esc(&input.headline);
    let m0 = esc(or_default(
        input.module_titles.first().map(String::as_str),
        "Módulo 01",
    ));
    let m1 = esc(or_default(
        input.module_titles.get(1).map(String::as_str),
        "Módulo 02",
    ));
    let m2 = esc(or_default(
        input.module_titles.get(2).map(String::as_str),
        "Módulo 03",
    ));
    let metrics = &input.product.sample_content.metrics;
    let price = euro_price(input);
    let v0 = esc(or_default(
        metrics.first().map(|metric| metric.value.as_str()),
        "96%",
    ));
    let v1 = esc(or_default(
        metrics.get(1).map(|metric| metric.value.as_str()),
        &price,
    ));
    let pattern_esc = esc(pattern_id);
    let pattern_upper_esc = esc(&pattern_id.to_uppercase());
    let headline_clip = utf16_prefix(&h, 32);

    format!(
        r#"<div data-pattern="{pattern_esc}">
      <div data-part="canvas" data-part-root="true">
        <svg viewBox="0 0 320 170" aria-hidden="true" style="width:100%;height:auto;max-height:220px;">
          <rect x="8" y="8" width="304" height="154" fill="none" stroke="var(--sys-border-strong)" stroke-width="1" />
          <circle cx="160" cy="85" r="56" fill="none" stroke="var(--sys-accent)" stroke-width="1.5" stroke-dasharray="6 4" />
          <circle cx="160" cy="85" r="32" fill="none" stroke="var(--sys-border-strong)" stroke-width="1" />
          <line x1="24" y1="85" x2="296" y2="85" stroke="var(--sys-border-subtle)" stroke-width="1" />
          <line x1="160" y1="16" x2="160" y2="154" stroke="var(--sys-border-subtle)" stroke-width="1" />
          <circle cx="160" cy="85" r="5" fill="var(--sys-accent)" />
          <text x="160" y="42" text-anchor="middle" fill="var(--sys-on-surface)" font-family="var(--sys-font-mono)" font-size="10">{pattern_upper_esc} · {b}</text>
          <text x="160" y="138" text-anchor="middle" fill="var(--sys-on-surface-muted)" font-family="var(--sys-font-mono)" font-size="9">{m0} · {v0} · {v1}</text>
        </svg>
      </div>
      <div data-part="readout" data-part-meta="true" style="margin-top:12px;">
        <div data-component="stat"><span data-part="label">Arquitectura Activa</span><strong data-part="value">{pattern_esc}</strong></div>
        <div data-component="stat"><span data-part="label">{m0}</span><strong data-part="value">{v0}</strong></div>
        <div data-component="stat"><span data-part="label">{m1} / {m2}</span><strong data-part="value">{headline_clip}</strong></div>
      </div>
    </div>"#,
    )
}

/// JavaScript `value || fallback`: `None` and the empty string are falsy.
fn or_default<'a>(value: Option<&'a str>, fallback: &'a str) -> &'a str {
    match value {
        Some(value) if !value.is_empty() => value,
        _ => fallback,
    }
}

/// `€` plus the JavaScript string form of the product price.
fn euro_price(input: &SystemDocRenderInput) -> String {
    format!("€{}", js_number_to_string(input.product.price_eur))
}

/// First `units` UTF-16 code units of `value`, like JavaScript `slice(0, units)`.
///
/// A boundary inside a surrogate pair drops the dangling high surrogate: a lone
/// surrogate has no UTF-8 encoding and Rust strings are UTF-8. Every other
/// boundary matches the TypeScript output exactly.
fn utf16_prefix(value: &str, units: usize) -> String {
    let mut out = String::new();
    let mut used = 0;
    for ch in value.chars() {
        let len = ch.len_utf16();
        if used + len > units {
            break;
        }
        out.push(ch);
        used += len;
    }
    out
}
