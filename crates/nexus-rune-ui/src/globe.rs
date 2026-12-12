//! Additive orthographic globe panel, inspired by the reference
//! global-operations site (site-4 in `research/web-inspiration/`).
//!
//! Pure static projection: rotation comes from [`GlobeState`]
//! (default Atlantic-centered). Spin/drag interaction is backlog;
//! the header says so honestly ("STATIC VIEW"). Landmasses are a
//! sampled point grid (`crate::land_data`), not fabricated polygons.
//! Hubs/arcs are illustrative logistics routes, labeled as such.

use crate::land_data::LAND_POINTS;
use rune::tok;
use rune::{
    canvas, oklch, oklcha, row, spacer, text, AppSpec, Color, Cx, El, Shape, TextStyle, col,
};
use rune_kit::Kit;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobeState {
    pub rot_lat: f32,
    pub rot_lon: f32,
}

impl Default for GlobeState {
    fn default() -> Self {
        Self {
            rot_lat: 18.0,
            rot_lon: -30.0,
        }
    }
}

/// Illustrative logistics hubs `(label, lat_deg, lon_deg)` — sample
/// data for the panel, inspired by site-4's trunk routes.
pub const HUBS: &[(&str, f32, f32)] = &[
    ("Shenzhen", 22.5, 114.1),
    ("Singapore", 1.35, 103.8),
    ("Dubai", 25.2, 55.3),
    ("Rotterdam", 51.9, 4.5),
    ("Los Angeles", 34.0, -118.2),
    ("New York", 40.7, -74.0),
    ("Hamburg", 53.5, 10.0),
    ("Santos", -23.9, -46.3),
    ("Lagos", 6.5, 3.4),
    ("Tokyo", 35.7, 139.7),
];

/// Great-circle arcs between hub indices (see [`HUBS`]).
pub const ARCS: &[(usize, usize)] = &[(0, 4), (1, 3), (2, 3), (3, 5), (9, 4), (8, 7)];

fn sea_color() -> Color {
    oklch(0.16, 0.04, 255.0)
}

/// Land color depth-dimmed toward the sea color by `cosc` ∈ [0,1]
/// (limb points fade, center points keep the full land tone).
fn land_color(cosc: f32) -> Color {
    let m = 0.35 + 0.65 * cosc.clamp(0.0, 1.0);
    oklch(
        0.16 + (0.62 - 0.16) * m,
        0.04 + (0.12 - 0.04) * m,
        245.0,
    )
}

fn graticule_color() -> Color {
    oklcha(0.45, 0.06, 240.0, 0.35)
}

fn arc_color() -> Color {
    oklch(0.70, 0.13, 240.0)
}

fn hub_color() -> Color {
    oklch(0.78, 0.14, 75.0)
}

/// Orthographic projection. Returns `(x, y, cosc)` on the visible
/// hemisphere (`cosc > 0`), `None` behind the limb. Screen y is
/// flipped: `cy - y * r`.
pub fn project(
    lat_deg: f32,
    lon_deg: f32,
    rot_lat: f32,
    rot_lon: f32,
    cx: f32,
    cy: f32,
    r: f32,
) -> Option<(f32, f32, f32)> {
    let phi = lat_deg.to_radians();
    let lam = lon_deg.to_radians();
    let phi0 = rot_lat.to_radians();
    let lam0 = rot_lon.to_radians();
    let dlam = lam - lam0;
    let cosc = phi.sin() * phi0.sin() + phi.cos() * phi0.cos() * dlam.cos();
    if cosc <= 0.0 {
        return None;
    }
    let x = phi.cos() * dlam.sin();
    let y = phi0.cos() * phi.sin() - phi0.sin() * phi.cos() * dlam.cos();
    Some((cx + x * r, cy - y * r, cosc))
}

fn unit(lat_deg: f32, lon_deg: f32) -> [f32; 3] {
    let phi = lat_deg.to_radians();
    let lam = lon_deg.to_radians();
    [phi.cos() * lam.cos(), phi.cos() * lam.sin(), phi.sin()]
}

fn latlon(v: [f32; 3]) -> (f32, f32) {
    (
        v[2].clamp(-1.0, 1.0).asin().to_degrees(),
        v[1].atan2(v[0]).to_degrees(),
    )
}

fn great_circle(a: [f32; 3], b: [f32; 3], n: usize) -> Vec<[f32; 3]> {
    let dot = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]).clamp(-1.0, 1.0);
    let theta = dot.acos();
    let sin_t = theta.sin();
    if sin_t.abs() < 1e-6 {
        return vec![a];
    }
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let wa = ((1.0 - t) * theta).sin() / sin_t;
            let wb = (t * theta).sin() / sin_t;
            [
                a[0] * wa + b[0] * wb,
                a[1] * wa + b[1] * wb,
                a[2] * wa + b[2] * wb,
            ]
        })
        .collect()
}

/// Split a sampled `(lat, lon)` polyline into visible runs at the limb.
fn visible_runs(
    samples: &[(f32, f32)],
    rot_lat: f32,
    rot_lon: f32,
    cx: f32,
    cy: f32,
    r: f32,
) -> Vec<Vec<[f32; 2]>> {
    let mut runs = Vec::new();
    let mut cur: Vec<[f32; 2]> = Vec::new();
    for &(lat, lon) in samples {
        match project(lat, lon, rot_lat, rot_lon, cx, cy, r) {
            Some((x, y, _)) => cur.push([x, y]),
            None => {
                if cur.len() >= 2 {
                    runs.push(std::mem::take(&mut cur));
                } else {
                    cur.clear();
                }
            }
        }
    }
    if cur.len() >= 2 {
        runs.push(cur);
    }
    runs
}

/// Build the whole globe as ONE `Shape` (sea disc, graticule, land
/// dots, great-circle arcs, hub markers) in that paint order.
/// Cost: ~4.7k projections per call — fine for a static panel;
/// live re-render (spin) is backlog.
pub fn build_globe_shape(rot_lat: f32, rot_lon: f32, w: f32, h: f32) -> Shape {
    let cx = w / 2.0;
    let cy = h / 2.0;
    let r = (w.min(h) / 2.0) - 8.0;
    let mut shape = Shape::new();

    // 1. Sea disc.
    let mut disc = Vec::with_capacity(64);
    for i in 0..64 {
        let a = i as f32 * std::f32::consts::TAU / 64.0;
        disc.push([cx + a.cos() * r, cy + a.sin() * r]);
    }
    shape = shape.fill(disc, sea_color());

    // 2. Graticule: latitude circles + meridians every 20°.
    let grat = graticule_color();
    for lat in (-80..=80).step_by(20) {
        let samples: Vec<(f32, f32)> = (-180..=180)
            .step_by(4)
            .map(|lon| (lat as f32, lon as f32))
            .collect();
        for run in visible_runs(&samples, rot_lat, rot_lon, cx, cy, r) {
            shape = shape.stroke(run, 0.75, grat);
        }
    }
    for lon360 in (0..360).step_by(20) {
        let lon = lon360 as f32 - 180.0;
        let samples: Vec<(f32, f32)> = (-90..=90)
            .step_by(4)
            .map(|lat| (lat as f32, lon))
            .collect();
        for run in visible_runs(&samples, rot_lat, rot_lon, cx, cy, r) {
            shape = shape.stroke(run, 0.75, grat);
        }
    }

    // 3. Land dots: one triangles op, depth-dimmed per point.
    let half = (r * 0.012).clamp(0.9, 2.2) / 2.0;
    let mut pts: Vec<[f32; 2]> = Vec::new();
    let mut cols: Vec<Color> = Vec::new();
    for &(lat, lon) in LAND_POINTS {
        if let Some((x, y, z)) = project(lat, lon, rot_lat, rot_lon, cx, cy, r) {
            let s = half;
            pts.extend_from_slice(&[
                [x - s, y - s],
                [x + s, y - s],
                [x + s, y + s],
                [x - s, y - s],
                [x + s, y + s],
                [x - s, y + s],
            ]);
            let c = land_color(z);
            cols.push(c);
            cols.push(c);
        }
    }
    if !pts.is_empty() {
        shape = shape.triangles(pts, cols);
    }

    // 4. Great-circle arcs between hubs.
    let arc = arc_color();
    for &(ai, bi) in ARCS {
        let (_, alat, alon) = HUBS[ai];
        let (_, blat, blon) = HUBS[bi];
        let pts3 = great_circle(unit(alat, alon), unit(blat, blon), 24);
        let samples: Vec<(f32, f32)> = pts3.iter().map(|&v| latlon(v)).collect();
        for run in visible_runs(&samples, rot_lat, rot_lon, cx, cy, r) {
            shape = shape.stroke(run, 1.25, arc);
        }
    }

    // 5. Hub markers: dot + ring.
    let hub = hub_color();
    for &(_, lat, lon) in HUBS {
        if let Some((x, y, _)) = project(lat, lon, rot_lat, rot_lon, cx, cy, r) {
            let s = 3.0;
            shape = shape.triangles(
                vec![
                    [x - s, y - s],
                    [x + s, y - s],
                    [x + s, y + s],
                    [x - s, y - s],
                    [x + s, y + s],
                    [x - s, y + s],
                ],
                vec![hub, hub],
            );
            let mut ring = Vec::with_capacity(13);
            for i in 0..=12 {
                let a = i as f32 * std::f32::consts::TAU / 12.0;
                ring.push([x + a.cos() * 6.0, y + a.sin() * 6.0]);
            }
            shape = shape.stroke(ring, 1.0, hub);
        }
    }

    shape
}

pub fn globe_view(s: &GlobeState, _cx: &mut Cx<GlobeState>) -> El {
    let _k = Kit::neutral(true);
    let t = tok::theme(true);
    col()
        .key("nexus-rune-globe")
        .w_full()
        .padding(14.0)
        .gap(12.0)
        .radius(14.0)
        .fill(oklch(0.11, 0.012, 255.0))
        .border(1.0, oklcha(0.72, 0.15, 245.0, 0.35))
        .child(
            row()
                .w_full()
                .center_y()
                .child(
                    text("GLOBAL NETWORK · ILLUSTRATIVE HUBS")
                        .font(TextStyle::new(11.0, 700.0).mono())
                        .color(t.text),
                )
                .child(spacer())
                .child(
                    text("STATIC VIEW")
                        .font(TextStyle::new(11.0, 700.0).mono())
                        .color(t.text),
                ),
        )
        .child(canvas(build_globe_shape(s.rot_lat, s.rot_lon, 560.0, 420.0)).size(560.0, 420.0))
}

pub fn globe_spec() -> AppSpec<GlobeState> {
    AppSpec::new(
        "NEXUS-ZT Rune Globe",
        (920.0, 520.0),
        GlobeState::default,
        globe_view,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn center_front_projects_to_middle() {
        let p = project(18.0, -30.0, 18.0, -30.0, 280.0, 210.0, 200.0)
            .expect("center point must be visible");
        assert!((p.2 - 1.0).abs() < 0.01, "cosc ≈ 1, got {}", p.2);
        assert!((p.0 - 280.0).abs() < 0.01 && (p.1 - 210.0).abs() < 0.01);
    }

    #[test]
    fn antipode_is_hidden() {
        assert!(project(18.0, 150.0, 18.0, -30.0, 0.0, 0.0, 100.0).is_none());
    }

    #[test]
    fn globe_shape_is_not_empty() {
        assert!(!build_globe_shape(18.0, -30.0, 560.0, 420.0).is_empty());
    }

    #[test]
    fn hub_coords_are_valid() {
        for &(_, lat, lon) in HUBS {
            assert!((-90.0..=90.0).contains(&lat), "bad lat {lat}");
            assert!((-180.0..=180.0).contains(&lon), "bad lon {lon}");
        }
    }
}
