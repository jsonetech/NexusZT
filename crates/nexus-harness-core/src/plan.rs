// SPDX-License-Identifier: Apache-2.0
//! Clean-room pure-Rust plan/todo ledger projection inspired by
//! `deepseek-ai/deepseek-harness` (`plan` / `todo`, MIT).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::session::SessionLog;

/// Lifecycle state of one projected plan step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanItemStatus {
    Pending,
    InProgress,
    Done,
    Blocked,
}

/// One projected plan/todo step derived strictly from [`SessionLog`] events.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanItem {
    pub id: String,
    pub title: String,
    pub status: PlanItemStatus,
    pub owner: Option<String>,
    pub updated_seq: u64,
}

/// Deterministic summary snapshot of the current plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanSnapshot {
    pub items: Vec<PlanItem>,
    pub done_count: usize,
    pub total_count: usize,
    pub progress_pct: u8,
}

fn parse_status(raw: &str) -> PlanItemStatus {
    match raw {
        "in_progress" => PlanItemStatus::InProgress,
        "done" => PlanItemStatus::Done,
        "blocked" => PlanItemStatus::Blocked,
        _ => PlanItemStatus::Pending,
    }
}

/// Folds `plan_item` payloads from `log` into a deterministic [`PlanSnapshot`].
pub fn project_plan(log: &SessionLog) -> PlanSnapshot {
    let mut map: BTreeMap<String, PlanItem> = BTreeMap::new();
    for ev in log.events() {
        let Some(item) = ev.payload.get("plan_item") else {
            continue;
        };
        let Some(id) = item.get("id").and_then(|v| v.as_str()) else {
            continue;
        };
        let title = item
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or(id)
            .to_owned();
        let status = item
            .get("status")
            .and_then(|v| v.as_str())
            .map(parse_status)
            .unwrap_or(PlanItemStatus::Pending);
        let owner = item.get("owner").and_then(|v| v.as_str()).map(str::to_owned);
        map.insert(
            id.to_owned(),
            PlanItem {
                id: id.to_owned(),
                title,
                status,
                owner,
                updated_seq: ev.seq,
            },
        );
    }
    let items: Vec<PlanItem> = map.into_values().collect();
    let total_count = items.len();
    let done_count = items
        .iter()
        .filter(|i| i.status == PlanItemStatus::Done)
        .count();
    let progress_pct = (done_count * 100)
        .checked_div(total_count)
        .unwrap_or(0) as u8;
    PlanSnapshot {
        items,
        done_count,
        total_count,
        progress_pct,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::SessionEventKind;
    use serde_json::json;
    use uuid::Uuid;

    #[test]
    fn project_plan_tracks_progress_deterministically() {
        let mut log = SessionLog::new(Uuid::nil());
        log.append(
            0,
            0,
            "t1",
            SessionEventKind::SystemMessage,
            1,
            json!({"plan_item": {"id": "a", "title": "Init", "status": "done"}}),
        );
        log.append(
            0,
            0,
            "t1",
            SessionEventKind::SystemMessage,
            2,
            json!({"plan_item": {"id": "b", "title": "Verify", "status": "in_progress"}}),
        );
        let snap = project_plan(&log);
        assert_eq!(snap.total_count, 2);
        assert_eq!(snap.done_count, 1);
        assert_eq!(snap.progress_pct, 50);
    }
}
