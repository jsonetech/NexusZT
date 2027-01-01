// SPDX-License-Identifier: Apache-2.0
//! Clean-room pure-Rust deliverables projection inspired by
//! `deepseek-ai/deepseek-harness` (`packages/deliverables`, MIT).

use serde::{Deserialize, Serialize};

use crate::session::SessionLog;

/// One final file explicitly delivered by the `present` tool.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresentedFile {
    pub path: String,
    pub label: Option<String>,
    pub mime_type: Option<String>,
    pub seq: u64,
}

/// Line-level summary for one workspace file changed during a turn.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileChangeSummary {
    pub path: String,
    pub added: u64,
    pub removed: u64,
}

/// Aggregated deliverables snapshot projected strictly from [`SessionLog`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliverablesSnapshot {
    pub presented_files: Vec<PresentedFile>,
    pub workspace_changes: Vec<FileChangeSummary>,
    pub total_added: u64,
    pub total_removed: u64,
}

/// Projects `presented_file` and `workspace_changes` entries from `log`.
pub fn project_deliverables(log: &SessionLog) -> DeliverablesSnapshot {
    let mut snap = DeliverablesSnapshot::default();
    for ev in log.events() {
        if let Some(pf) = ev.payload.get("presented_file") {
            if let Some(path) = pf.get("path").and_then(|v| v.as_str()) {
                snap.presented_files.push(PresentedFile {
                    path: path.to_owned(),
                    label: pf.get("label").and_then(|v| v.as_str()).map(str::to_owned),
                    mime_type: pf
                        .get("mime_type")
                        .and_then(|v| v.as_str())
                        .map(str::to_owned),
                    seq: ev.seq,
                });
            }
        }
        if let Some(changes) = ev.payload.get("workspace_changes").and_then(|v| v.as_array()) {
            for item in changes {
                let Some(path) = item.get("path").and_then(|v| v.as_str()) else {
                    continue;
                };
                let added = item.get("added").and_then(|v| v.as_u64()).unwrap_or(0);
                let removed = item.get("removed").and_then(|v| v.as_u64()).unwrap_or(0);
                snap.total_added = snap.total_added.saturating_add(added);
                snap.total_removed = snap.total_removed.saturating_add(removed);
                snap.workspace_changes.push(FileChangeSummary {
                    path: path.to_owned(),
                    added,
                    removed,
                });
            }
        }
    }
    snap
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::SessionEventKind;
    use serde_json::json;
    use uuid::Uuid;

    #[test]
    fn project_deliverables_collects_presented_files_and_line_counts() {
        let mut log = SessionLog::new(Uuid::nil());
        log.append(
            0,
            0,
            "d1",
            SessionEventKind::SystemMessage,
            1,
            json!({
                "presented_file": {
                    "path": "report.json",
                    "label": "Audit Report",
                    "mime_type": "application/json"
                }
            }),
        );
        log.append(
            0,
            1,
            "d2",
            SessionEventKind::SystemMessage,
            2,
            json!({
                "workspace_changes": [
                    {"path": "src/lib.rs", "added": 12, "removed": 3},
                    {"path": "src/main.rs", "added": 4, "removed": 1}
                ]
            }),
        );
        let snap = project_deliverables(&log);
        assert_eq!(snap.presented_files.len(), 1);
        assert_eq!(snap.presented_files[0].path, "report.json");
        assert_eq!(snap.workspace_changes.len(), 2);
        assert_eq!(snap.total_added, 16);
        assert_eq!(snap.total_removed, 4);
    }
}
