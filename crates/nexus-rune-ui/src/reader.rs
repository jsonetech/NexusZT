//! Reader + stage panel (B6), inspired by the site-6 interactive
//! paper reader (`research/web-inspiration/site-6.md`): text on
//! the left, a stage indicator on the right, keyboard stepping
//! via `on_step`, progress bar, current step highlighted. The
//! copy is a short illustrative spec summary, not source text.

use rune::tok;
use rune::{
    AppSpec, Cx, El, TextStyle, col, el, oklch, oklcha, row, spacer, text,
};
use rune_kit::Kit;

/// Reader stages `(title, one-line body)`.
pub const STEPS: &[(&str, &str)] = &[
    ("1 · PROBLEM", "Operators need one honest glance at system health."),
    ("2 · PIPELINE", "Requests flow through five capacity-limited stages."),
    ("3 · PROJECTION", "Land dots are sampled, never fabricated polygons."),
    ("4 · INTERACTION", "Drag rotates, scroll and pinch zoom the disc."),
    ("5 · VERIFICATION", "Pure helpers are unit-tested; panels smoke-tested."),
];

/// Advance `step` by `delta`, clamped to the stage range.
pub fn advance(step: usize, delta: i32) -> usize {
    let last = STEPS.len().saturating_sub(1) as i32;
    (step as i32 + delta).clamp(0, last) as usize
}

#[derive(Debug, Clone, Default)]
pub struct ReaderState {
    pub step: usize,
}

pub fn reader_view(s: &ReaderState, _cx: &mut Cx<ReaderState>) -> El {
    let k = Kit::neutral(true);
    let t = tok::theme(true);
    let header_style = TextStyle::new(11.0, 700.0).mono();
    let amber = oklch(0.78, 0.14, 75.0);
    let (title, body) = STEPS[s.step.min(STEPS.len() - 1)];

    // Stage boxes: current step filled amber, the rest dark.
    let mut boxes = row().gap(6.0);
    for i in 0..STEPS.len() {
        let fill = if i == s.step {
            amber
        } else {
            oklch(0.18, 0.015, 255.0)
        };
        boxes = boxes.child(
            el()
                .key(format!("reader-stage-{i}"))
                .size(28.0, 28.0)
                .radius(4.0)
                .fill(fill)
                .border(1.0, oklcha(0.72, 0.15, 245.0, 0.35)),
        );
    }

    // Progress fill over a fixed track.
    let track_w = 180.0;
    let filled_w = track_w * (s.step + 1) as f32 / STEPS.len() as f32;

    col()
        .key("nexus-rune-reader")
        .w_full()
        .padding(14.0)
        .gap(12.0)
        .radius(14.0)
        .fill(oklch(0.11, 0.012, 255.0))
        .border(1.0, oklcha(0.72, 0.15, 245.0, 0.35))
        .on_step(|st: &mut ReaderState, d: i32, _tx| {
            st.step = advance(st.step, d);
        })
        .child(
            row()
                .w_full()
                .center_y()
                .child(
                    text("READER · STAGE")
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
            row()
                .w_full()
                .gap(16.0)
                .child(
                    col()
                        .grow(1.0)
                        .gap(8.0)
                        .child(
                            text(title.to_string())
                                .font(TextStyle::new(13.0, 700.0).mono())
                                .color(t.text),
                        )
                        .child(
                            text(body.to_string())
                                .font(TextStyle::new(11.0, 400.0).mono())
                                .color(k.c.text_weak),
                        ),
                )
                .child(
                    col()
                        .gap(10.0)
                        .child(boxes)
                        .child(
                            row()
                                .size(track_w, 6.0)
                                .radius(3.0)
                                .fill(oklch(0.16, 0.015, 255.0))
                                .child(
                                    el()
                                        .size(filled_w, 6.0)
                                        .radius(3.0)
                                        .fill(amber),
                                )
                                .child(spacer()),
                        )
                        .child(
                            text("STEP WITH ARROW KEYS")
                                .font(TextStyle::new(10.0, 600.0).mono())
                                .color(k.c.text_weak),
                        ),
                ),
        )
}

pub fn reader_spec() -> AppSpec<ReaderState> {
    AppSpec::new(
        "NEXUS-ZT Rune Reader",
        (920.0, 300.0),
        ReaderState::default,
        reader_view,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advance_clamps_both_ends() {
        assert_eq!(advance(0, -1), 0);
        assert_eq!(advance(0, -99), 0);
        assert_eq!(advance(STEPS.len() - 1, 1), STEPS.len() - 1);
        assert_eq!(advance(STEPS.len() - 1, 99), STEPS.len() - 1);
        assert_eq!(advance(2, 1), 3);
        assert_eq!(advance(2, -1), 1);
        assert_eq!(advance(2, 0), 2);
    }

    #[test]
    fn reader_builds_a11y_tree() {
        use rune::{Env, Runtime};
        let mut rt = Runtime::new(
            ReaderState::default(),
            reader_view,
            (920.0, 300.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.016);
        let tree = rt.accessibility_json().to_string();
        assert!(
            tree.contains(STEPS[0].0),
            "missing first step title in a11y tree: {tree}"
        );
        assert!(
            tree.contains("STEP WITH ARROW KEYS"),
            "missing hint in a11y tree: {tree}"
        );
    }
}
