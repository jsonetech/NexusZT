#![forbid(unsafe_code)]

pub mod agentarch;
pub mod datapreview;
pub mod gfx;
pub mod globe;
pub mod heatmap;
pub mod land_data;
pub mod ops_matrix;
pub mod reader;
pub mod verdict;

pub use agentarch::agentarch_spec;
pub use datapreview::datapreview_spec;
pub use globe::{globe_spec, GlobeState};
pub use heatmap::heatmap_spec;
pub use ops_matrix::ops_matrix_spec;
pub use reader::reader_spec;
pub use verdict::verdict_spec;

use std::fmt::Write as _;

use rune::tok;
use rune::{
    AppSpec, Color, Cx, El, Spring, TextStyle, col, el, oklch, oklcha, row, spacer, text,
};
use rune_kit::{Kit, RollingText};
use rune_knobs::{Group, Knob, Knobs, Preset};
use serde::{Deserialize, Serialize};

const USAGE_SPRING: Spring = Spring::new(0.3, 0.0);

const MOTION_SPEED: Knob = Knob::new("Motion speed", 0.25, 2.5, 1.0).step(0.05);
const CARD_RADIUS: Knob = Knob::new("HUD radius", 6.0, 24.0, 14.0).step(1.0);
pub const GROUPS: &[Group] = &[Group::new("Telemetry HUD", "hud", &[MOTION_SPEED, CARD_RADIUS])
    .presets(&[
        Preset {
            name: "Instrument",
            values: &[("Motion speed", 1.0), ("HUD radius", 14.0)],
        },
        Preset {
            name: "Snappy",
            values: &[("Motion speed", 1.8), ("HUD radius", 10.0)],
        },
    ])];

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct TelemetrySnapshot {
    pub tokens_saved: u64,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub hit_ratio_pct: f64,
    pub o3_violations: u64,
    pub acp_receipts: u64,
    pub active_agents: u64,
    pub health_ok: bool,
}

#[cfg(target_pointer_width = "64")]
const _: () = assert!(std::mem::size_of::<TelemetrySnapshot>() <= 64);

impl Default for TelemetrySnapshot {
    #[inline]
    fn default() -> Self {
        Self {
            tokens_saved: 0,
            cache_hits: 0,
            cache_misses: 0,
            hit_ratio_pct: 0.0,
            o3_violations: 0,
            acp_receipts: 0,
            active_agents: 0,
            health_ok: true,
        }
    }
}

#[derive(Default)]
pub struct HudState {
    pub telemetry: TelemetrySnapshot,
    pub knobs: Knobs,
}

struct TileSpec {
    key: Box<str>,
    title: Box<str>,
    value_str: Box<str>,
    numeric: f64,
    accent: Color,
    radius: f32,
    spring: Spring,
}

#[inline]
fn format_ratio(pct: f64, buf: &mut String) -> Box<str> {
    buf.clear();
    write!(buf, "{pct:.1}%").ok();
    buf.as_str().into()
}

#[inline]
fn format_u64(val: u64, buf: &mut String) -> Box<str> {
    buf.clear();
    write!(buf, "{val}").ok();
    buf.as_str().into()
}

/// Thin generic-free wrapper (`momo` split) delegating to non-generic `bento_tile_inner`.
#[inline]
fn bento_tile(k: &Kit, spec: TileSpec) -> El {
    bento_tile_inner(k, spec)
}

fn bento_tile_inner(k: &Kit, tile: TileSpec) -> El {
    let label_style = TextStyle::new(11.0, 600.0).mono();
    let val_style = TextStyle::new(22.0, 700.0).mono();
    let mut val_key = String::with_capacity(tile.key.len() + 4);
    val_key.push_str(&tile.key);
    val_key.push_str("-val");

    let rolling = RollingText::new(val_key, tile.value_str.as_ref())
        .value(tile.numeric)
        .font(val_style)
        .color(tile.accent)
        .spring(tile.spring)
        .build(k);

    col()
        .key(tile.key.into_string())
        .grow(1.0)
        .padding(12.0)
        .gap(6.0)
        .radius(tile.radius)
        .fill(oklch(0.16, 0.015, 255.0))
        .border(1.0, oklcha(0.75, 0.12, 240.0, 0.24))
        .motion(tile.spring)
        .child(
            row()
                .w_full()
                .center_y()
                .child(text(tile.title.into_string()).font(label_style).color(k.c.text_weak))
                .child(spacer())
                .child(el().size(7.0, 7.0).radius(3.5).fill(tile.accent)),
        )
        .child(rolling)
}

#[cold]
#[inline(never)]
fn degraded_badge_color() -> Color {
    oklch(0.68, 0.22, 25.0)
}

pub fn view(s: &HudState, _cx: &mut Cx<HudState>) -> El {
    let k = Kit::neutral(true);
    let t = tok::theme(true);
    let radius = s.knobs.get(&CARD_RADIUS);
    let speed = s.knobs.get(&MOTION_SPEED).max(0.25);
    let spring = Spring::new((USAGE_SPRING.duration / speed).clamp(0.08, 1.2), 0.0);
    let cobalt = oklch(0.74, 0.14, 245.0);
    let emerald = oklch(0.78, 0.16, 155.0);
    let alert = if s.telemetry.o3_violations > 0 {
        degraded_badge_color()
    } else {
        emerald
    };

    let mut scratch = String::with_capacity(24);
    let tokens_str = format_u64(s.telemetry.tokens_saved, &mut scratch);
    let hits_str = format_u64(s.telemetry.cache_hits, &mut scratch);
    let ratio_str = format_ratio(s.telemetry.hit_ratio_pct, &mut scratch);
    let o3_str = format_u64(s.telemetry.o3_violations, &mut scratch);

    col()
        .key("nexus-rune-hud")
        .w_full()
        .padding(14.0)
        .gap(12.0)
        .radius(radius)
        .fill(oklch(0.11, 0.012, 255.0))
        .border(1.0, oklcha(0.72, 0.15, 245.0, 0.35))
        .child(
            row()
                .w_full()
                .center_y()
                .child(
                    text("RUNE LIQUID METAL · ODOMETER + SPRING BENTO")
                        .font(TextStyle::new(11.0, 700.0).mono())
                        .color(t.text),
                )
                .child(spacer())
                .child(
                    text(if s.telemetry.health_ok { "ONLINE" } else { "DEGRADED" })
                        .font(TextStyle::new(10.0, 700.0).mono())
                        .color(if s.telemetry.health_ok { emerald } else { alert }),
                ),
        )
        .child(
            row()
                .w_full()
                .gap(10.0)
                .child(bento_tile(
                    &k,
                    TileSpec {
                        key: "tokens-saved".into(),
                        title: "TOKENS SAVED".into(),
                        value_str: tokens_str,
                        numeric: s.telemetry.tokens_saved as f64,
                        accent: cobalt,
                        radius,
                        spring,
                    },
                ))
                .child(bento_tile(
                    &k,
                    TileSpec {
                        key: "cache-hits".into(),
                        title: "CACHE HITS".into(),
                        value_str: hits_str,
                        numeric: s.telemetry.cache_hits as f64,
                        accent: emerald,
                        radius,
                        spring,
                    },
                ))
                .child(bento_tile(
                    &k,
                    TileSpec {
                        key: "hit-ratio".into(),
                        title: "HIT RATIO".into(),
                        value_str: ratio_str,
                        numeric: s.telemetry.hit_ratio_pct,
                        accent: cobalt,
                        radius,
                        spring,
                    },
                ))
                .child(bento_tile(
                    &k,
                    TileSpec {
                        key: "o3-violations".into(),
                        title: "O3 VIOLATIONS".into(),
                        value_str: o3_str,
                        numeric: s.telemetry.o3_violations as f64,
                        accent: alert,
                        radius,
                        spring,
                    },
                )),
        )
        .child(rune::effect(gfx::SLOT).key("liquid-metal-fx").w_full().h(22.0))
}

pub fn spec() -> AppSpec<HudState> {
    AppSpec::new("NEXUS-ZT Rune HUD", (920.0, 184.0), HudState::default, view)
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    let _ = rune::App::new(spec())
        .canvas_id("rune-live")
        .fit_content_height()
        .try_run();
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    #[test]
    fn rune_hud_builds_bento_and_odometer_accessibility_tree() {
        let mut rt = Runtime::new(
            HudState {
                telemetry: TelemetrySnapshot {
                    tokens_saved: 4210,
                    cache_hits: 89,
                    cache_misses: 11,
                    hit_ratio_pct: 89.0,
                    o3_violations: 0,
                    acp_receipts: 14,
                    active_agents: 5,
                    health_ok: true,
                },
                knobs: Knobs::default(),
            },
            view,
            (920.0, 184.0),
            Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        rt.frame(0.016);
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("TOKENS SAVED"), "missing TOKENS SAVED in a11y tree: {tree}");
        assert!(tree.contains("4210"), "missing odometer value in a11y tree: {tree}");
        assert!(tree.contains("89.0%"), "missing hit ratio in a11y tree: {tree}");

        let comp = gfx::SpectrumCompositor::new();
        let layers = comp.liquid_metal_layers(gfx::MetalFinish::Chrome, 340.0, 112.0);
        assert_eq!(layers.len(), 2);
    }
}
