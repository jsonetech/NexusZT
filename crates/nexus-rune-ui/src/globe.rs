//! Additive orthographic globe panel, inspired by the reference
//! global-operations site (site-4 in `research/web-inspiration/`).
//!
//! Rotation is user-driven: drag to rotate, scroll or pinch to
//! zoom, twist to spin longitude — all through a live canvas
//! (`canvas_with_live`) repainted from [`GlobeState`] on `LiveRev`
//! bumps. Auto-spin is backlog (no frame hook on the app spec).
//! Landmasses are a sampled point grid (`crate::land_data`), not
//! fabricated polygons. Hubs/arcs are illustrative logistics
//! routes, labeled as such.

use crate::land_data::LAND_POINTS;
use rune::tok;
use rune::{
    canvas_with_live, oklch, oklcha, row, spacer, text, AppSpec, Color, Cx, Drag, El,
    GesturePhase, LiveRev, MagnifyEvent, Phase, RotateEvent, Shape, TextStyle, WheelEvent, col,
};
use rune_kit::Kit;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

/// Zoom clamp range for the globe radius scale.
pub const ZOOM_MIN: f32 = 0.5;
pub const ZOOM_MAX: f32 = 3.0;

/// Live-mirror geometry read by the `canvas_with_live` closure.
/// Kept in sync with [`GlobeState`] on every gesture.
#[derive(Debug, Clone, Copy)]
pub struct GlobeGeom {
    pub rot_lat: f32,
    pub rot_lon: f32,
    pub zoom: f32,
}

impl Default for GlobeGeom {
    fn default() -> Self {
        Self {
            rot_lat: 18.0,
            rot_lon: -30.0,
            zoom: 1.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobeState {
    pub rot_lat: f32,
    pub rot_lon: f32,
    pub zoom: f32,
    /// Previous drag position, for per-event deltas (`Drag::dx` is
    /// cumulative since the press, so we diff positions ourselves).
    #[serde(skip)]
    pub last_drag: Option<(f32, f32)>,
    #[serde(skip)]
    pub geom: Arc<Mutex<GlobeGeom>>,
    #[serde(skip)]
    pub rev: LiveRev,
}

impl Default for GlobeState {
    fn default() -> Self {
        Self {
            rot_lat: 18.0,
            rot_lon: -30.0,
            zoom: 1.0,
            last_drag: None,
            geom: Arc::new(Mutex::new(GlobeGeom::default())),
            rev: LiveRev::default(),
        }
    }
}

impl GlobeState {
    /// Mirror the authoritative rotation/zoom into the live geom
    /// and wake the canvas. Called by every gesture handler.
    fn sync_live(&self) {
        if let Ok(mut g) = self.geom.lock() {
            g.rot_lat = self.rot_lat;
            g.rot_lon = self.rot_lon;
            g.zoom = self.zoom;
        }
        self.rev.bump();
    }
}

/// Wrap a longitude into [-180, 180].
fn wrap_lon(lon: f32) -> f32 {
    let w = lon.rem_euclid(360.0);
    if w > 180.0 {
        w - 360.0
    } else {
        w
    }
}

/// Grab semantics: dragging right moves features right
/// (`rot_lon` decreases), dragging down moves features down
/// (`rot_lat` increases, clamped to ±80°). `diameter` is the
/// canvas width in points the drag spans.
pub fn drag_rotate(rot_lat: f32, rot_lon: f32, dx: f32, dy: f32, diameter: f32) -> (f32, f32) {
    let d = if diameter.is_finite() && diameter > 1.0 {
        diameter
    } else {
        1.0
    };
    let lon = wrap_lon(rot_lon - dx * (180.0 / d));
    let lat = (rot_lat + dy * (90.0 / d)).clamp(-80.0, 80.0);
    (lat, lon)
}

/// Scale `zoom` by `factor`, clamped to [`ZOOM_MIN`]..=[`ZOOM_MAX`].
/// Non-finite or non-positive factors leave zoom unchanged.
pub fn apply_zoom(zoom: f32, factor: f32) -> f32 {
    if !factor.is_finite() || factor <= 0.0 || !zoom.is_finite() {
        return zoom;
    }
    (zoom * factor).clamp(ZOOM_MIN, ZOOM_MAX)
}

/// Mouse-wheel zoom: scroll up (negative `dy`) zooms in.
pub fn apply_wheel(zoom: f32, dy: f32) -> f32 {
    if !dy.is_finite() {
        return zoom;
    }
    apply_zoom(zoom, (1.0 - dy * 0.001).clamp(0.8, 1.25))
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
/// `zoom` scales the disc radius. Cost: ~4.7k projections per
/// call — fine for drag-rate repaints through `canvas_with_live`.
pub fn build_globe_shape(rot_lat: f32, rot_lon: f32, zoom: f32, w: f32, h: f32) -> Shape {
    let cx = w / 2.0;
    let cy = h / 2.0;
    let r = ((w.min(h) / 2.0) - 8.0) * zoom;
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
    let dot = 3.0 * zoom.sqrt().max(0.25);
    for &(_, lat, lon) in HUBS {
        if let Some((x, y, _)) = project(lat, lon, rot_lat, rot_lon, cx, cy, r) {
            let s = dot;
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
    let geom = s.geom.clone();
    let globe_canvas = canvas_with_live(&s.rev, move |size, _scale, _buf| {
        let g = geom
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        build_globe_shape(g.rot_lat, g.rot_lon, g.zoom, size[0], size[1])
    })
    .size(560.0, 420.0)
    .clip_soft(0.0)
    .on_drag(|st: &mut GlobeState, d: &mut Drag, tx| {
        match d.phase {
            Phase::Down => {
                st.last_drag = Some((d.x, d.y));
            }
            Phase::Move => {
                if let Some((px, py)) = st.last_drag {
                    let (nlat, nlon) =
                        drag_rotate(st.rot_lat, st.rot_lon, d.x - px, d.y - py, d.w.max(1.0));
                    st.rot_lat = nlat;
                    st.rot_lon = nlon;
                    st.last_drag = Some((d.x, d.y));
                    st.sync_live();
                    tx.live_only();
                }
            }
            Phase::Up => {
                st.last_drag = None;
            }
        }
    })
    .on_wheel(|st: &mut GlobeState, e: WheelEvent, tx| {
        if e.touch || e.precise {
            let (nlat, nlon) = drag_rotate(st.rot_lat, st.rot_lon, e.dx, e.dy, 560.0);
            st.rot_lat = nlat;
            st.rot_lon = nlon;
        } else {
            st.zoom = apply_wheel(st.zoom, e.dy);
        }
        st.sync_live();
        tx.live_only();
        true
    })
    .on_magnify(|st: &mut GlobeState, e: MagnifyEvent, tx| {
        st.zoom = apply_zoom(st.zoom, 1.0 + e.delta);
        st.sync_live();
        tx.live_only();
        true
    })
    .on_rotate(|st: &mut GlobeState, e: RotateEvent, tx| {
        if e.phase == GesturePhase::Moved {
            st.rot_lon = wrap_lon(st.rot_lon + e.degrees);
            st.sync_live();
            tx.live_only();
        }
        true
    });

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
                    text("DRAG TO ROTATE · SCROLL TO ZOOM")
                        .font(TextStyle::new(11.0, 700.0).mono())
                        .color(t.text),
                ),
        )
        .child(globe_canvas)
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
        assert!(!build_globe_shape(18.0, -30.0, 1.0, 560.0, 420.0).is_empty());
        assert!(!build_globe_shape(0.0, 120.0, 2.0, 560.0, 420.0).is_empty());
    }

    #[test]
    fn hub_coords_are_valid() {
        for &(_, lat, lon) in HUBS {
            assert!((-90.0..=90.0).contains(&lat), "bad lat {lat}");
            assert!((-180.0..=180.0).contains(&lon), "bad lon {lon}");
        }
    }

    #[test]
    fn drag_right_moves_features_right_and_down_moves_down() {
        // 360pt diameter: 180pt right drag = 90° of longitude.
        let (lat, lon) = drag_rotate(18.0, -30.0, 180.0, 0.0, 360.0);
        assert!((lon - (-120.0)).abs() < 0.01, "lon {lon}");
        assert!((lat - 18.0).abs() < 0.01, "lat {lat}");
        // 360pt down = 90° of latitude, clamped at +80.
        let (lat, _) = drag_rotate(18.0, -30.0, 0.0, 360.0, 360.0);
        assert!((lat - 80.0).abs() < 0.01, "lat clamp {lat}");
        let (lat, _) = drag_rotate(18.0, -30.0, 0.0, -720.0, 360.0);
        assert!((lat - (-80.0)).abs() < 0.01, "lat clamp {lat}");
    }

    #[test]
    fn drag_wraps_longitude() {
        // Dragging far right past -180 wraps to positive longitude.
        let (_, lon) = drag_rotate(0.0, -170.0, 360.0, 0.0, 360.0);
        assert!(lon > 0.0 && lon <= 180.0, "wrapped lon {lon}");
        assert!((wrap_lon(190.0) - (-170.0)).abs() < 0.01);
        assert!((wrap_lon(-190.0) - 170.0).abs() < 0.01);
    }

    #[test]
    fn zoom_helpers_clamp_and_guard() {
        assert!((apply_zoom(2.9, 2.0) - ZOOM_MAX).abs() < 0.01);
        assert!((apply_zoom(0.6, 0.5) - ZOOM_MIN).abs() < 0.01);
        assert!((apply_zoom(1.0, 1.5) - 1.5).abs() < 0.01);
        assert!((apply_zoom(1.0, f32::NAN) - 1.0).abs() < 0.01);
        assert!((apply_zoom(1.0, 0.0) - 1.0).abs() < 0.01);
        // Scroll up (negative dy) zooms in; scroll down zooms out.
        assert!(apply_wheel(1.0, -120.0) > 1.0);
        assert!(apply_wheel(1.0, 120.0) < 1.0);
        assert!((apply_wheel(1.0, f32::INFINITY) - 1.0).abs() < 0.01);
    }

    #[test]
    fn pinch_touch_zooms_the_globe() {
        use rune::{Env, Runtime, TouchPhase};
        let mut rt = Runtime::new(
            GlobeState::default(),
            globe_view,
            (920.0, 520.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        rt.touch(1, TouchPhase::Started, 360.0, 260.0, 0.0);
        rt.touch(2, TouchPhase::Started, 440.0, 260.0, 0.01);
        rt.touch(2, TouchPhase::Moved, 520.0, 260.0, 0.02);
        rt.touch(2, TouchPhase::Ended, 520.0, 260.0, 0.03);
        rt.touch(1, TouchPhase::Ended, 360.0, 260.0, 0.04);
        rt.frame(1.0 / 60.0);
        assert!(
            rt.state.zoom > 1.0,
            "pinch out must zoom in, got {}",
            rt.state.zoom
        );
    }

    #[test]
    fn globe_builds_a11y_tree() {
        use rune::{Env, Runtime};
        let mut rt = Runtime::new(
            GlobeState::default(),
            globe_view,
            (920.0, 520.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.016);
        let tree = rt.accessibility_json().to_string();
        assert!(
            tree.contains("GLOBAL NETWORK"),
            "missing header in a11y tree: {tree}"
        );
    }
}
