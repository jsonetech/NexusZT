//! The Complete Agent Architecture — additive adaptation of site-6
//! (Paper Studio) Figure 1 ("encoder ×6 on the left, decoder ×6 on the
//! right; the cross-stack arrow carries K and V; a packet follows the
//! real path and reports its shape at every stop").
//!
//! Mapping: encoder stack → agent stack (operations per agent),
//! decoder stack → decision stack (decision recorded per agent), the
//! K,V cross arrow → per-stage handoff carrying PLAN / CONTEXT /
//! PATCH / VERDICT / PR, and the packet → one task (#4471) reporting
//! its state at each of 10 stops (ARRIVE + DECIDE per stage), with the
//! same right-rail "packet at this stage" card + counter as the site.
//! Sample data is illustrative, not live telemetry. Stepping is
//! keyboard-driven (`on_step`); auto-play ("Run flow") is documented
//! backlog — no verified frame hook exists on `AppSpec`.
//
//! Note: `rune::Shape` has no text API, so blocks are real `El` text
//! elements and canvas draws only arrows + the packet dot. The
//! figure's offset-rect ×N stack effect is likewise canvas-only;
//! blocks highlight the current stop with an accent border instead.

use rune::tok;
use rune::{
    AppSpec, Color, Cx, El, LineCap, Shape, TextStyle, canvas, col, el, oklch, oklcha, row, spacer,
    text,
};
use rune_kit::Kit;
use serde::{Deserialize, Serialize};

/// Total packet stops: ARRIVE + DECIDE for each of the 5 stages.
pub const STOPS: usize = 10;

#[derive(Clone, Serialize, Deserialize)]
pub struct AgentArchState {
    /// Current packet stop, 0..STOPS.
    pub step: usize,
}

impl Default for AgentArchState {
    fn default() -> Self {
        Self { step: 0 }
    }
}

/// One pipeline stage = one "layer" of the stack diagram.
pub struct Stage {
    pub agent: &'static str,
    /// Operations this agent performs (shown inside the agent block).
    pub ops: [&'static str; 2],
    /// Decision this agent records for the packet (decision block).
    pub decision: &'static str,
    /// What the packet carries out of this stage (cross-arrow label).
    pub carried: &'static str,
    /// Packet "shape" reported at this stop (mirrors the site's `m × 512`).
    pub shape: &'static str,
    /// What the agent actually does — shown at the DECIDE stop.
    pub desc: &'static str,
}

/// Bottom-up flow order (packet travels Planning → Delivery), like the
/// figure's bottom-up encoder/decoder stacks.
pub const STAGES: [Stage; 5] = [
    Stage {
        agent: "Planning",
        ops: ["Decompose request", "Estimate scope"],
        decision: "PLAN OK · 3 subtasks",
        carried: "PLAN",
        shape: "task #4471 · 3 subtasks",
        desc: "Planner splits the request into subtasks and assigns an owner to each.",
    },
    Stage {
        agent: "Research",
        ops: ["Retrieve context", "Rank sources"],
        decision: "2 sources ranked",
        carried: "CONTEXT",
        shape: "+12 chunks · top-2 kept",
        desc: "Researcher gathers evidence before anyone edits a file.",
    },
    Stage {
        agent: "Coding",
        ops: ["Edit files", "Run tests"],
        decision: "Patch applied · tests pass",
        carried: "PATCH",
        shape: "diff 4 files · +212/-38",
        desc: "Coder implements the plan; the test run gates the handoff.",
    },
    Stage {
        agent: "Review",
        ops: ["Diff review", "Risk check"],
        decision: "APPROVE",
        carried: "VERDICT",
        shape: "0 blockers · 1 nit",
        desc: "Reviewer checks the diff against the plan and flags risk.",
    },
    Stage {
        agent: "Delivery",
        ops: ["Commit", "Open PR"],
        decision: "PR #48 opened",
        carried: "PR",
        shape: "branch feat/x · CI green",
        desc: "Delivery commits the work unit and opens the pull request.",
    },
];

pub fn advance(step: usize, delta: i32) -> usize {
    let next = step as i64 + i64::from(delta);
    next.clamp(0, (STOPS - 1) as i64) as usize
}

/// (stage index, is DECIDE phase) for a stop number, clamped.
pub fn stop_stage_phase(step: usize) -> (usize, bool) {
    let s = step.min(STOPS - 1);
    (s / 2, s % 2 == 1)
}

pub fn packet_counter(step: usize) -> String {
    format!("{}/{}", step.min(STOPS - 1) + 1, STOPS)
}

fn amber() -> Color {
    oklch(0.78, 0.14, 75.0)
}

fn emerald() -> Color {
    oklch(0.78, 0.16, 155.0)
}

fn cobalt() -> Color {
    oklch(0.74, 0.14, 245.0)
}

fn alert() -> Color {
    oklch(0.68, 0.22, 25.0)
}

fn faint() -> Color {
    oklch(0.48, 0.02, 255.0)
}

fn secondary() -> Color {
    oklch(0.62, 0.02, 255.0)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RowState {
    Todo,
    Current,
    Done,
}

fn row_state(stage_idx: usize, current: usize) -> RowState {
    if stage_idx == current {
        RowState::Current
    } else if stage_idx < current {
        RowState::Done
    } else {
        RowState::Todo
    }
}

/// Handoff arrow + packet dot for one row (the figure's K,V cross arrow).
fn handoff_shape(state: RowState, w: f32, h: f32) -> Shape {
    let y = h / 2.0;
    let c = match state {
        RowState::Current => amber(),
        RowState::Done => emerald(),
        RowState::Todo => faint(),
    };
    let mut s = Shape::new().line([4.0, y], [w - 13.0, y], 2.0, LineCap::Round, c);
    s = s.triangles(
        vec![[w - 15.0, y - 5.0], [w - 15.0, y + 5.0], [w - 4.0, y]],
        vec![c, c, c],
    );
    if state != RowState::Todo {
        let (cx, r) = (w * 0.36, 4.0);
        s = s.triangles(
            vec![
                [cx - r, y - r],
                [cx + r, y - r],
                [cx + r, y + r],
                [cx - r, y - r],
                [cx + r, y + r],
                [cx - r, y + r],
            ],
            vec![c, c],
        );
    }
    s
}

fn agent_block(stage: &Stage, state: RowState, text_main: Color) -> El {
    let (fill, border, name_c) = match state {
        RowState::Current => (oklch(0.20, 0.03, 245.0), amber(), amber()),
        RowState::Done => (
            oklch(0.16, 0.015, 255.0),
            oklcha(0.78, 0.16, 155.0, 0.45),
            emerald(),
        ),
        RowState::Todo => (
            oklch(0.14, 0.012, 255.0),
            oklcha(0.72, 0.15, 245.0, 0.18),
            text_main,
        ),
    };
    col()
        .size(250.0, 58.0)
        .padding(9.0)
        .gap(4.0)
        .radius(6.0)
        .fill(fill)
        .border(1.0, border)
        .child(
            text(stage.agent)
                .font(TextStyle::new(12.0, 700.0).mono())
                .color(name_c),
        )
        .child(
            text(format!("{} · {}", stage.ops[0], stage.ops[1]))
                .font(TextStyle::new(11.0, 400.0).mono())
                .color(secondary()),
        )
}

fn decision_block(stage: &Stage, state: RowState) -> El {
    let (fill, border, dec_c, sub): (Color, Color, Color, &'static str) = match state {
        RowState::Current => (oklch(0.20, 0.03, 245.0), amber(), amber(), "recording…"),
        RowState::Done => (
            oklch(0.16, 0.015, 255.0),
            oklcha(0.78, 0.16, 155.0, 0.45),
            emerald(),
            "recorded",
        ),
        RowState::Todo => (
            oklch(0.14, 0.012, 255.0),
            oklcha(0.72, 0.15, 245.0, 0.18),
            secondary(),
            "awaiting packet",
        ),
    };
    col()
        .size(250.0, 58.0)
        .padding(9.0)
        .gap(4.0)
        .radius(6.0)
        .fill(fill)
        .border(1.0, border)
        .child(
            text(stage.decision)
                .font(TextStyle::new(12.0, 700.0).mono())
                .color(dec_c),
        )
        .child(
            text(sub)
                .font(TextStyle::new(10.0, 400.0).mono())
                .color(faint()),
        )
}

fn stage_row(idx: usize, cur: usize, text_main: Color) -> El {
    let st = &STAGES[idx];
    let state = row_state(idx, cur);
    row()
        .child(agent_block(st, state, text_main))
        .child(
            col().size(64.0, 58.0).child(
                canvas(handoff_shape(state, 64.0, 40.0)).size(64.0, 40.0),
            ).child(
                row()
                    .w_full()
                    .child(spacer())
                    .child(
                        text(st.carried)
                            .font(TextStyle::new(10.0, 600.0).mono())
                            .color(faint()),
                    )
                    .child(spacer()),
            ),
        )
        .child(decision_block(st, state))
}

/// Up arrow between stage rows (packet flow is bottom-up, like Figure 1).
fn gap_row() -> El {
    row()
        .size(564.0, 16.0)
        .child(el().size(120.0, 16.0))
        .child(
            text("↑")
                .font(TextStyle::new(12.0, 400.0).mono())
                .color(faint()),
        )
        .child(spacer())
}

fn kv(label: &'static str, value: &str, vc: Color) -> El {
    row()
        .w_full()
        .child(
            text(label)
                .font(TextStyle::new(11.0, 600.0).mono())
                .color(secondary()),
        )
        .child(spacer())
        .child(
            text(value)
                .font(TextStyle::new(11.0, 700.0).mono())
                .color(vc),
        )
}

pub fn agentarch_view(s: &AgentArchState, _cx: &mut Cx<AgentArchState>) -> El {
    let k = Kit::neutral(true);
    let t = tok::theme(true);
    let text_main = t.text;
    let (cur, decide) = stop_stage_phase(s.step);
    let stage = &STAGES[cur];

    let arrive_desc = if cur == 0 {
        format!("{} receives the fresh task packet (#4471).", stage.agent)
    } else {
        format!(
            "{} receives the packet carrying {}.",
            stage.agent,
            STAGES[cur - 1].carried
        )
    };
    let phase_line = if decide {
        "DECIDE · decision recorded"
    } else {
        "ARRIVE · packet received"
    };
    let desc = if decide {
        stage.desc.to_string()
    } else {
        arrive_desc
    };

    // Two stacks, rendered Delivery (top) → Planning (bottom) so the
    // packet flows bottom-up exactly like the figure.
    let mut stacks = col().size(564.0, 354.0);
    for i in (0..STAGES.len()).rev() {
        stacks = stacks.child(stage_row(i, cur, text_main));
        if i > 0 {
            stacks = stacks.child(gap_row());
        }
    }

    let packet_card = col()
        .w_full()
        .padding(12.0)
        .gap(6.0)
        .radius(10.0)
        .fill(oklch(0.16, 0.015, 255.0))
        .border(1.0, oklcha(0.72, 0.15, 245.0, 0.35))
        .child(
            row()
                .w_full()
                .center_y()
                .child(
                    text("PACKET AT THIS STOP")
                        .font(TextStyle::new(11.0, 700.0).mono())
                        .color(text_main),
                )
                .child(spacer())
                .child(
                    text(packet_counter(s.step))
                        .font(TextStyle::new(12.0, 700.0).mono())
                        .color(amber()),
                ),
        )
        .child(
            text(stage.agent)
                .font(TextStyle::new(15.0, 700.0))
                .color(text_main),
        )
        .child(
            text(phase_line)
                .font(TextStyle::new(10.0, 600.0).mono())
                .color(amber()),
        )
        .child(
            text(format!("shape · {}", stage.shape))
                .font(TextStyle::new(12.0, 400.0).mono())
                .color(cobalt()),
        )
        .child(
            text(desc)
                .font(TextStyle::new(12.0, 400.0))
                .color(k.c.text_weak),
        );

    let summary_card = col()
        .w_full()
        .padding(12.0)
        .gap(8.0)
        .radius(10.0)
        .fill(oklch(0.16, 0.015, 255.0))
        .border(1.0, oklcha(0.72, 0.15, 245.0, 0.35))
        .child(
            text("PIPELINE SUMMARY")
                .font(TextStyle::new(11.0, 700.0).mono())
                .color(text_main),
        )
        .child(kv("AGENTS", "5", cobalt()))
        .child(kv("STOPS", "10", cobalt()))
        .child(kv("BOTTLENECK", "Review · 98%", alert()))
        .child(
            text("illustrative sample · bottleneck per verdict panel")
                .font(TextStyle::new(10.0, 400.0))
                .color(faint()),
        );

    let rail = col()
        .size(240.0, 354.0)
        .gap(12.0)
        .child(packet_card)
        .child(summary_card)
        .child(
            text("STEP WITH ARROW KEYS")
                .font(TextStyle::new(10.0, 600.0).mono())
                .color(faint()),
        );

    col()
        .key("nexus-rune-agent-architecture")
        .w_full()
        .padding(14.0)
        .gap(12.0)
        .radius(14.0)
        .fill(oklch(0.11, 0.012, 255.0))
        .border(1.0, oklcha(0.72, 0.15, 245.0, 0.35))
        .on_step(|st: &mut AgentArchState, d: i32, _tx| {
            st.step = advance(st.step, d);
        })
        .child(
            row()
                .w_full()
                .center_y()
                .child(
                    text("THE COMPLETE AGENT ARCHITECTURE")
                        .font(TextStyle::new(11.0, 700.0).mono())
                        .color(text_main),
                )
                .child(spacer())
                .child(
                    text("ILLUSTRATIVE SAMPLE")
                        .font(TextStyle::new(10.0, 700.0).mono())
                        .color(amber()),
                )
                .child(
                    text(" · FIG. 1")
                        .font(TextStyle::new(10.0, 700.0).mono())
                        .color(faint()),
                ),
        )
        .child(
            text("Figure 1: agents ×5 on the left, decisions ×5 on the right. The cross arrow carries the packet — follow it as it reports its state at every stop.")
                .font(TextStyle::new(12.0, 400.0))
                .color(k.c.text_weak),
        )
        .child(row().w_full().gap(12.0).child(stacks).child(rail))
}

pub fn agentarch_spec() -> AppSpec<AgentArchState> {
    AppSpec::new(
        "NEXUS-ZT Agent Architecture",
        (980.0, 600.0),
        AgentArchState::default,
        agentarch_view,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advance_clamps_both_ends() {
        assert_eq!(advance(0, -1), 0);
        assert_eq!(advance(0, -99), 0);
        assert_eq!(advance(STOPS - 1, 1), STOPS - 1);
        assert_eq!(advance(STOPS - 1, 99), STOPS - 1);
        assert_eq!(advance(2, 1), 3);
        assert_eq!(advance(2, -1), 1);
        assert_eq!(advance(2, 0), 2);
    }

    #[test]
    fn stop_mapping_covers_all_stages() {
        assert_eq!(stop_stage_phase(0), (0, false));
        assert_eq!(stop_stage_phase(1), (0, true));
        assert_eq!(stop_stage_phase(8), (4, false));
        assert_eq!(stop_stage_phase(9), (4, true));
        assert_eq!(stop_stage_phase(99), (4, true));
        assert_eq!(packet_counter(0), "1/10");
        assert_eq!(packet_counter(9), "10/10");
    }

    #[test]
    fn stages_are_complete() {
        assert_eq!(STAGES.len(), 5);
        for s in &STAGES {
            assert!(!s.agent.is_empty());
            assert!(!s.decision.is_empty());
            assert!(!s.carried.is_empty());
            assert!(!s.shape.is_empty());
            assert!(!s.desc.is_empty());
            assert!(s.ops.iter().all(|o| !o.is_empty()));
        }
    }

    #[test]
    fn agentarch_builds_a11y_tree() {
        use rune::{Env, Runtime};
        let mut rt = Runtime::new(
            AgentArchState::default(),
            agentarch_view,
            (980.0, 600.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.016);
        let tree = rt.accessibility_json().to_string();
        assert!(
            tree.contains("THE COMPLETE AGENT ARCHITECTURE"),
            "missing title in a11y tree: {tree}"
        );
        assert!(
            tree.contains("PACKET AT THIS STOP"),
            "missing packet card in a11y tree: {tree}"
        );
        assert!(
            tree.contains("Planning"),
            "missing first agent in a11y tree: {tree}"
        );
        assert!(
            tree.contains("1/10"),
            "missing packet counter in a11y tree: {tree}"
        );
        assert!(
            tree.contains("STEP WITH ARROW KEYS"),
            "missing hint in a11y tree: {tree}"
        );
    }
}
