//! Contribution heatmap calendar (B3), inspired by the site-3
//! repository analytics (`research/web-inspiration/site-3.md`):
//! a deterministic seeded 52×7 grid, the site-3 blue heat ladder
//! adapted to oklch, and hover-to-inspect readout. Sample data is
//! generated locally — honestly labeled, not fetched.

use rune::tok;
use rune::{
    canvas, oklch, oklcha, row, spacer, text, AppSpec, Color, Cx, El, PointerEvent, Shape,
    TextStyle, col,
};
use rune_kit::Kit;

pub const WEEKS: usize = 52;
pub const DAYS: usize = 7;

/// Lightness ladder for levels 0..=5 (site-3 heat scale in oklch).
pub const LEVEL_L: [f32; 6] = [0.17, 0.32, 0.44, 0.56, 0.68, 0.80];

pub const DAY_NAMES: [&str; DAYS] = ["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT"];

/// Deterministic pseudo-random grid from a fixed seed (LCG).
/// Weighting favours low levels, like a real contribution year.
pub fn seeded_grid() -> [[u8; DAYS]; WEEKS] {
    let mut state: u32 = 0x9E37_79B9;
    let mut next = move || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 24) as u8
    };
    let mut grid = [[0u8; DAYS]; WEEKS];
    for week in grid.iter_mut() {
        for day in week.iter_mut() {
            let v = next();
            *day = if v < 110 {
                0
            } else if v < 170 {
                1
            } else if v < 205 {
                2
            } else if v < 228 {
                3
            } else if v < 245 {
                4
            } else {
                5
            };
        }
    }
    grid
}

/// Heat color for a clamped level (0..=5).
pub fn level_color(level: u8) -> Color {
    let idx = (level as usize).min(LEVEL_L.len() - 1);
    let chroma = if idx == 0 { 0.02 } else { 0.10 };
    oklch(LEVEL_L[idx], chroma, 250.0)
}

fn hover_color() -> Color {
    oklch(0.92, 0.06, 250.0)
}

/// Map a point in canvas coordinates to `(week, day)`, `None`
/// when outside the grid.
pub fn cell_at(x: f32, y: f32, w: f32, h: f32) -> Option<(usize, usize)> {
    if !x.is_finite() || !y.is_finite() || !w.is_finite() || !h.is_finite() || w <= 0.0 || h <= 0.0 {
        return None;
    }
    if x < 0.0 || y < 0.0 || x >= w || y >= h {
        return None;
    }
    let week = ((x / w) * WEEKS as f32) as usize;
    let day = ((y / h) * DAYS as f32) as usize;
    Some((week.min(WEEKS - 1), day.min(DAYS - 1)))
}

/// Paint the grid as one `Shape` of rects; the hovered cell (if
/// any) is drawn bright so the readout target is visible.
pub fn build_heatmap_shape(
    grid: &[[u8; DAYS]; WEEKS],
    hover: Option<(usize, usize)>,
    w: f32,
    h: f32,
) -> Shape {
    let pitch_x = w / WEEKS as f32;
    let pitch_y = h / DAYS as f32;
    let cell_w = (pitch_x - 2.0).max(1.0);
    let cell_h = (pitch_y - 2.0).max(1.0);
    let mut shape = Shape::new();
    for (week, col) in grid.iter().enumerate() {
        for (day, &level) in col.iter().enumerate() {
            let color = if hover == Some((week, day)) {
                hover_color()
            } else {
                level_color(level)
            };
            shape = shape.rect(
                [
                    week as f32 * pitch_x + 1.0,
                    day as f32 * pitch_y + 1.0,
                    cell_w,
                    cell_h,
                ],
                color,
            );
        }
    }
    shape
}

#[derive(Debug, Clone, Default)]
pub struct HeatmapState {
    pub hover: Option<(usize, usize)>,
}

pub fn heatmap_view(s: &HeatmapState, _cx: &mut Cx<HeatmapState>) -> El {
    let _k = Kit::neutral(true);
    let t = tok::theme(true);
    let grid = seeded_grid();
    let header_style = TextStyle::new(11.0, 700.0).mono();
    let amber = oklch(0.78, 0.14, 75.0);
    let accent = oklch(0.74, 0.14, 245.0);

    let readout = match s.hover {
        Some((week, day)) => (
            format!(
                "INSPECT WEEK {} · {} · LEVEL {}",
                week + 1,
                DAY_NAMES[day],
                grid[week][day]
            ),
            accent,
        ),
        None => ("HOVER A CELL TO INSPECT".to_string(), t.text),
    };

    col()
        .key("nexus-rune-heatmap")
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
                    text("CONTRIBUTION CALENDAR · 52 WEEKS")
                        .font(header_style)
                        .color(t.text),
                )
                .child(spacer())
                .child(
                    text("ILLUSTRATIVE SAMPLE")
                        .font(header_style)
                        .color(amber),
                ),
        )
        .child(
            canvas(build_heatmap_shape(&grid, s.hover, 720.0, 150.0))
                .size(720.0, 150.0)
                .on_pointer_move_local(|st: &mut HeatmapState, e: PointerEvent, _tx| {
                    st.hover = cell_at(e.x, e.y, e.w, e.h);
                }),
        )
        .child(
            text(readout.0)
                .font(TextStyle::new(11.0, 600.0).mono())
                .color(readout.1),
        )
}

pub fn heatmap_spec() -> AppSpec<HeatmapState> {
    AppSpec::new(
        "NEXUS-ZT Rune Heatmap",
        (820.0, 300.0),
        HeatmapState::default,
        heatmap_view,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_is_deterministic_and_bounded() {
        let a = seeded_grid();
        let b = seeded_grid();
        assert_eq!(a, b, "same seed must reproduce the same grid");
        let flat: Vec<u8> = a.iter().flatten().copied().collect();
        assert_eq!(flat.len(), WEEKS * DAYS);
        assert!(flat.iter().all(|&v| v <= 5), "levels must stay within 0..=5");
        assert!(flat.iter().any(|&v| v == 0), "grid needs empty cells");
        assert!(flat.iter().any(|&v| v >= 3), "grid needs hot cells");
    }

    #[test]
    fn level_lightness_is_monotonic() {
        for pair in LEVEL_L.windows(2) {
            assert!(pair[1] > pair[0], "LEVEL_L must increase: {LEVEL_L:?}");
        }
        // Out-of-range levels clamp to the top of the ladder.
        assert_eq!(level_color(9), level_color(5));
    }

    #[test]
    fn cell_at_maps_corners_and_rejects_outside() {
        assert_eq!(cell_at(0.0, 0.0, 720.0, 150.0), Some((0, 0)));
        assert_eq!(cell_at(719.0, 149.0, 720.0, 150.0), Some((51, 6)));
        assert_eq!(cell_at(360.0, 75.0, 720.0, 150.0), Some((26, 3)));
        assert_eq!(cell_at(-1.0, 10.0, 720.0, 150.0), None);
        assert_eq!(cell_at(10.0, -1.0, 720.0, 150.0), None);
        assert_eq!(cell_at(720.0, 10.0, 720.0, 150.0), None);
        assert_eq!(cell_at(10.0, 150.0, 720.0, 150.0), None);
        assert_eq!(cell_at(10.0, 10.0, 0.0, 150.0), None);
    }

    #[test]
    fn heatmap_builds_a11y_tree() {
        use rune::{Env, Runtime};
        let mut rt = Runtime::new(
            HeatmapState::default(),
            heatmap_view,
            (820.0, 300.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.016);
        let tree = rt.accessibility_json().to_string();
        assert!(
            tree.contains("CONTRIBUTION CALENDAR"),
            "missing header in a11y tree: {tree}"
        );
        assert!(
            tree.contains("HOVER A CELL TO INSPECT"),
            "missing empty readout in a11y tree: {tree}"
        );
    }
}
