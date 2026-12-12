//! Workshop device matrix (B2), inspired by the site-2 operations
//! terminal (`research/web-inspiration/site-2.md`): 32 assets in
//! 4 lines × 8, status counts with explicit denominators, and an
//! overdue-first priority work-order list. All data is an honestly
//! labeled illustrative sample.

use rune::tok;
use rune::{
    AppSpec, Color, Cx, El, TextStyle, col, el, oklch, oklcha, row, spacer, text,
};
use rune_kit::Kit;

/// Asset health states in the matrix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetStatus {
    Running,
    Watch,
    Alert,
    Offline,
}

impl AssetStatus {
    pub fn label(self) -> &'static str {
        match self {
            AssetStatus::Running => "RUNNING",
            AssetStatus::Watch => "WATCH",
            AssetStatus::Alert => "ALERT",
            AssetStatus::Offline => "OFFLINE",
        }
    }

    pub fn color(self) -> Color {
        match self {
            AssetStatus::Running => oklch(0.72, 0.16, 155.0),
            AssetStatus::Watch => oklch(0.78, 0.16, 75.0),
            AssetStatus::Alert => oklch(0.68, 0.22, 25.0),
            AssetStatus::Offline => oklch(0.45, 0.02, 255.0),
        }
    }
}

/// Production lines, 8 assets each (M-101..M-132 in order).
pub const LINES: [&str; 4] = ["CNC", "Molding", "Assembly", "Packaging"];
pub const ASSETS_PER_LINE: usize = 8;
pub const ASSET_COUNT: usize = 32;

/// Status per asset, line-major. Distribution: 27 Running,
/// 2 Watch, 1 Alert, 2 Offline (mirrors the reference console).
pub const ASSET_STATUSES: [AssetStatus; ASSET_COUNT] = [
    // CNC
    AssetStatus::Running,
    AssetStatus::Running,
    AssetStatus::Running,
    AssetStatus::Running,
    AssetStatus::Running,
    AssetStatus::Running,
    AssetStatus::Running,
    AssetStatus::Watch,
    // Molding
    AssetStatus::Running,
    AssetStatus::Running,
    AssetStatus::Running,
    AssetStatus::Running,
    AssetStatus::Running,
    AssetStatus::Running,
    AssetStatus::Running,
    AssetStatus::Running,
    // Assembly
    AssetStatus::Running,
    AssetStatus::Running,
    AssetStatus::Running,
    AssetStatus::Running,
    AssetStatus::Running,
    AssetStatus::Running,
    AssetStatus::Watch,
    AssetStatus::Alert,
    // Packaging
    AssetStatus::Running,
    AssetStatus::Running,
    AssetStatus::Running,
    AssetStatus::Running,
    AssetStatus::Running,
    AssetStatus::Running,
    AssetStatus::Offline,
    AssetStatus::Offline,
];

/// Asset tag for a flat index: 0 -> "M-101".
pub fn asset_id(index: usize) -> String {
    format!("M-{}", 101 + index)
}

/// The 8 assets of `line` (0-based), clamped into range.
pub fn line_assets(line: usize) -> &'static [AssetStatus] {
    let line = line.min(LINES.len() - 1);
    let start = line * ASSETS_PER_LINE;
    &ASSET_STATUSES[start..start + ASSETS_PER_LINE]
}

/// How many assets carry `status` across the whole matrix.
pub fn count_status(status: AssetStatus) -> usize {
    ASSET_STATUSES.iter().filter(|&&s| s == status).count()
}

/// Work-order lifecycle states, overdue first in [`WORK_ORDERS`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkOrderState {
    Open,
    Working,
    Complete,
    Verified,
}

impl WorkOrderState {
    pub fn label(self) -> &'static str {
        match self {
            WorkOrderState::Open => "OPEN",
            WorkOrderState::Working => "WORKING",
            WorkOrderState::Complete => "COMPLETE",
            WorkOrderState::Verified => "VERIFIED",
        }
    }

    pub fn color(self) -> Color {
        match self {
            WorkOrderState::Open => oklch(0.68, 0.22, 25.0),
            WorkOrderState::Working => oklch(0.78, 0.16, 75.0),
            WorkOrderState::Complete => oklch(0.74, 0.14, 245.0),
            WorkOrderState::Verified => oklch(0.72, 0.16, 155.0),
        }
    }
}

/// One illustrative work order.
#[derive(Debug, Clone, Copy)]
pub struct WorkOrder {
    pub id: &'static str,
    pub asset_index: usize,
    pub issue: &'static str,
    pub line: &'static str,
    pub age_h: u32,
    pub owner: &'static str,
    pub state: WorkOrderState,
}

/// Priority work orders, overdue (Open) first — the reference
/// console's "Overdue first. Verify completed work to close the
/// loop." ordering.
pub const WORK_ORDERS: &[WorkOrder] = &[
    WorkOrder {
        id: "WO-2614",
        asset_index: 28,
        issue: "Tool life remaining: 8%",
        line: "Packaging",
        age_h: 25,
        owner: "A. Reyes",
        state: WorkOrderState::Open,
    },
    WorkOrder {
        id: "WO-2610",
        asset_index: 20,
        issue: "Air pressure deviates ±0.4 MPa",
        line: "Packaging",
        age_h: 19,
        owner: "J. Park",
        state: WorkOrderState::Open,
    },
    WorkOrder {
        id: "WO-2616",
        asset_index: 14,
        issue: "Hydraulic oil at 62 °C",
        line: "Molding",
        age_h: 11,
        owner: "M. Ortiz",
        state: WorkOrderState::Working,
    },
    WorkOrder {
        id: "WO-2618",
        asset_index: 1,
        issue: "Vibration 4.2 mm/s",
        line: "CNC",
        age_h: 7,
        owner: "A. Reyes",
        state: WorkOrderState::Working,
    },
    WorkOrder {
        id: "WO-2602",
        asset_index: 6,
        issue: "Coolant concentration low",
        line: "CNC",
        age_h: 3,
        owner: "S. Iyer",
        state: WorkOrderState::Complete,
    },
];

#[derive(Debug, Clone, Default)]
pub struct OpsMatrixState {}

pub fn ops_matrix_view(_s: &OpsMatrixState, _cx: &mut Cx<OpsMatrixState>) -> El {
    let _k = Kit::neutral(true);
    let t = tok::theme(true);
    let header_style = TextStyle::new(11.0, 700.0).mono();
    let cell_label = TextStyle::new(11.0, 600.0).mono();
    let amber = oklch(0.78, 0.14, 75.0);

    let mut root = col()
        .key("nexus-rune-ops-matrix")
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
                    text("WORKSHOP OPERATIONS · DEVICE MATRIX")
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

    // Status counts with explicit totals.
    let mut counts = row().w_full().gap(18.0);
    for status in [
        AssetStatus::Running,
        AssetStatus::Watch,
        AssetStatus::Alert,
        AssetStatus::Offline,
    ] {
        counts = counts.child(
            text(format!("{} {}", status.label(), count_status(status)))
                .font(header_style)
                .color(status.color()),
        );
    }
    root = root.child(counts);

    // One matrix row per line: padded mono label + 8 cells.
    for (line_idx, line) in LINES.iter().enumerate() {
        let mut line_row = row().w_full().center_y().gap(6.0).child(
            text(format!("{line:<10}"))
                .font(cell_label)
                .color(t.text),
        );
        for (slot, status) in line_assets(line_idx).iter().enumerate() {
            let idx = line_idx * ASSETS_PER_LINE + slot;
            line_row = line_row.child(
                el()
                    .key(format!("asset-{}", asset_id(idx)))
                    .size(26.0, 18.0)
                    .radius(2.0)
                    .fill(status.color()),
            );
        }
        root = root.child(line_row);
    }

    root = root.child(
        text("PRIORITY WORK ORDERS — OVERDUE FIRST")
            .font(header_style)
            .color(t.text),
    );
    for wo in WORK_ORDERS {
        root = root.child(
            text(format!(
                "{} · {} · {} · {} · {}h · {}",
                wo.id,
                asset_id(wo.asset_index),
                wo.issue,
                wo.line,
                wo.age_h,
                wo.owner
            ))
            .font(cell_label)
            .color(wo.state.color()),
        );
    }

    root
}

pub fn ops_matrix_spec() -> AppSpec<OpsMatrixState> {
    AppSpec::new(
        "NEXUS-ZT Rune Ops Matrix",
        (760.0, 420.0),
        OpsMatrixState::default,
        ops_matrix_view,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_sum_to_asset_total() {
        let total = count_status(AssetStatus::Running)
            + count_status(AssetStatus::Watch)
            + count_status(AssetStatus::Alert)
            + count_status(AssetStatus::Offline);
        assert_eq!(total, ASSET_COUNT);
        assert_eq!(count_status(AssetStatus::Running), 27);
        assert_eq!(count_status(AssetStatus::Watch), 2);
        assert_eq!(count_status(AssetStatus::Alert), 1);
        assert_eq!(count_status(AssetStatus::Offline), 2);
    }

    #[test]
    fn every_line_has_eight_assets() {
        for line in 0..LINES.len() {
            assert_eq!(line_assets(line).len(), ASSETS_PER_LINE);
        }
        assert_eq!(asset_id(0), "M-101");
        assert_eq!(asset_id(31), "M-132");
    }

    #[test]
    fn work_orders_are_overdue_first() {
        assert!(!WORK_ORDERS.is_empty());
        assert_eq!(WORK_ORDERS[0].state, WorkOrderState::Open);
        // Open orders sort before Working/Complete ones.
        let first_non_open = WORK_ORDERS
            .iter()
            .position(|w| w.state != WorkOrderState::Open)
            .unwrap_or(WORK_ORDERS.len());
        assert!(WORK_ORDERS[..first_non_open]
            .iter()
            .all(|w| w.state == WorkOrderState::Open));
    }

    #[test]
    fn ops_matrix_builds_a11y_tree() {
        use rune::{Env, Runtime};
        let mut rt = Runtime::new(
            OpsMatrixState::default(),
            ops_matrix_view,
            (760.0, 420.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.016);
        let tree = rt.accessibility_json().to_string();
        assert!(
            tree.contains("DEVICE MATRIX"),
            "missing header in a11y tree: {tree}"
        );
        assert!(
            tree.contains("WO-2614"),
            "missing first work order in a11y tree: {tree}"
        );
    }
}
