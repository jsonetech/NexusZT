//! Bottleneck verdict line (B4), implementing the site-1
//! queueing-simulation logic (`research/web-inspiration/site-1.md`)
//! as a pure function plus a small panel: warmup guard, sustained
//! utilization bottleneck, queue-variability, or no clear gap.

use rune::tok;
use rune::{
    AppSpec, Color, Cx, El, TextStyle, col, el, oklch, oklcha, row, spacer, text,
};
use rune_kit::Kit;

/// Utilization above which a stage is a sustained bottleneck.
pub const BOTTLENECK_UTIL: f32 = 0.86;
/// Minimum warmup minutes before the verdict is meaningful.
pub const WARMUP_MIN_MINS: f32 = 15.0;
/// Queue length that signals variability-driven build-up.
pub const QUEUE_VARIABILITY_MIN: usize = 3;

/// Sample pipeline from the reference simulation: Review saturates.
pub const SAMPLE_STAGES: &[(&str, f32)] = &[
    ("Planning", 0.58),
    ("Research", 0.57),
    ("Coding", 0.69),
    ("Review", 0.98),
    ("Delivery", 0.58),
];
pub const SAMPLE_QUEUE_LEN: usize = 1;
pub const SAMPLE_WARMUP_MINS: f32 = 42.0;

/// The stage with the highest utilization, if any.
pub fn busiest_stage<'a>(stages: &'a [(&'a str, f32)]) -> Option<(&'a str, f32)> {
    stages
        .iter()
        .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|&(name, util)| (name, util))
}

/// One-line bottleneck verdict. Branch order matters: warmup
/// first (numbers not yet reliable), then sustained saturation,
/// then queue-driven variability, then the all-clear.
pub fn verdict_line(stages: &[(&str, f32)], queue_len: usize, warmup_mins: f32) -> String {
    if warmup_mins < WARMUP_MIN_MINS {
        return "Warming up: bottleneck verdict needs at least 15 min of completions."
            .to_string();
    }
    match busiest_stage(stages) {
        Some((name, util)) if util > BOTTLENECK_UTIL => {
            format!(
                "Bottleneck: {name} at {:.0}% utilization. Add capacity here first.",
                util * 100.0
            )
        }
        _ if queue_len >= QUEUE_VARIABILITY_MIN => {
            "Queues are building from arrival variability, not yet a sustained capacity gap."
                .to_string()
        }
        _ => "No clear bottleneck. Raise arrival rate to stress the system.".to_string(),
    }
}

/// Bar color by utilization pressure.
pub fn util_color(util: f32) -> Color {
    if util > BOTTLENECK_UTIL {
        oklch(0.68, 0.22, 25.0)
    } else if util > 0.75 {
        oklch(0.78, 0.15, 75.0)
    } else {
        oklch(0.72, 0.16, 155.0)
    }
}

#[derive(Debug, Clone, Default)]
pub struct VerdictState {}

pub fn verdict_view(_s: &VerdictState, _cx: &mut Cx<VerdictState>) -> El {
    let _k = Kit::neutral(true);
    let t = tok::theme(true);
    let header_style = TextStyle::new(11.0, 700.0).mono();
    let amber = oklch(0.78, 0.14, 75.0);

    let mut root = col()
        .key("nexus-rune-verdict")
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
                    text("PIPELINE BOTTLENECK VERDICT")
                        .font(header_style)
                        .color(t.text),
                )
                .child(spacer())
                .child(
                    text("ILLUSTRATIVE SAMPLE")
                        .font(header_style)
                        .color(amber),
                ),
        );

    for &(name, util) in SAMPLE_STAGES {
        let color = util_color(util);
        root = root.child(
            row()
                .w_full()
                .center_y()
                .gap(10.0)
                .child(
                    text(format!("{name:<10}"))
                        .font(TextStyle::new(11.0, 600.0).mono())
                        .color(t.text),
                )
                .child(
                    row()
                        .size(240.0, 8.0)
                        .radius(4.0)
                        .fill(oklch(0.16, 0.015, 255.0))
                        .child(el().size(util.clamp(0.0, 1.0) * 240.0, 8.0).radius(4.0).fill(color))
                        .child(spacer()),
                )
                .child(
                    text(format!("{:.0}%", util * 100.0))
                        .font(TextStyle::new(11.0, 700.0).mono())
                        .color(color),
                )
                .child(spacer()),
        );
    }

    let verdict = verdict_line(SAMPLE_STAGES, SAMPLE_QUEUE_LEN, SAMPLE_WARMUP_MINS);
    let verdict_color = match busiest_stage(SAMPLE_STAGES) {
        Some((_, util)) if util > BOTTLENECK_UTIL => oklch(0.68, 0.22, 25.0),
        _ => t.text,
    };
    root = root.child(
        text(verdict)
            .font(TextStyle::new(12.0, 600.0).mono())
            .color(verdict_color),
    );

    root
}

pub fn verdict_spec() -> AppSpec<VerdictState> {
    AppSpec::new(
        "NEXUS-ZT Rune Verdict",
        (760.0, 320.0),
        VerdictState::default,
        verdict_view,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warmup_branch_guards_early_verdicts() {
        let line = verdict_line(SAMPLE_STAGES, 0, 10.0);
        assert!(line.starts_with("Warming up"), "got: {line}");
        // Exactly at the guard the verdict becomes meaningful.
        let line = verdict_line(SAMPLE_STAGES, SAMPLE_QUEUE_LEN, WARMUP_MIN_MINS);
        assert!(line.starts_with("Bottleneck"), "got: {line}");
    }

    #[test]
    fn bottleneck_branch_names_the_stage_and_load() {
        let line = verdict_line(SAMPLE_STAGES, SAMPLE_QUEUE_LEN, SAMPLE_WARMUP_MINS);
        assert!(line.contains("Review"), "got: {line}");
        assert!(line.contains("98%"), "got: {line}");
        assert!(line.contains("Add capacity here first"), "got: {line}");
    }

    #[test]
    fn queue_branch_reports_variability() {
        let calm = [("A", 0.5), ("B", 0.6)];
        let line = verdict_line(&calm, QUEUE_VARIABILITY_MIN, 60.0);
        assert!(line.contains("variability"), "got: {line}");
    }

    #[test]
    fn clear_branch_when_nothing_is_wrong() {
        let calm = [("A", 0.5), ("B", 0.6)];
        let line = verdict_line(&calm, 0, 60.0);
        assert!(line.starts_with("No clear bottleneck"), "got: {line}");
        // Empty pipeline with queues still reports variability.
        let line = verdict_line(&[], 5, 60.0);
        assert!(line.contains("variability"), "got: {line}");
    }

    #[test]
    fn verdict_builds_a11y_tree() {
        use rune::{Env, Runtime};
        let mut rt = Runtime::new(
            VerdictState::default(),
            verdict_view,
            (760.0, 320.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.016);
        let tree = rt.accessibility_json().to_string();
        assert!(
            tree.contains("BOTTLENECK VERDICT"),
            "missing header in a11y tree: {tree}"
        );
        assert!(
            tree.contains("Bottleneck: Review"),
            "missing verdict line in a11y tree: {tree}"
        );
    }
}
