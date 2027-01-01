// SPDX-License-Identifier: Apache-2.0
//! Pure recursive split-tree docking engine with invertible [`LayoutOp`] and
//! linear [`Sequencer`] undo/redo history (zero DOM dependencies).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PaneId(pub String);
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SplitId(pub String);
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct TabId(pub String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SplitDirection {
    Row,
    Column,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabRecord {
    pub id: TabId,
    pub kind: String,
    pub content_id: String,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaneNode {
    pub id: PaneId,
    pub tabs: Vec<TabRecord>,
    pub active_tab: Option<TabId>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SplitNode {
    pub id: SplitId,
    pub direction: SplitDirection,
    pub first: String,
    pub second: String,
    pub ratio: f64,
}

/// Normalized, serializable docking layout snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DockState {
    pub root_pane: PaneId,
    pub panes: BTreeMap<PaneId, PaneNode>,
    pub splits: BTreeMap<SplitId, SplitNode>,
    pub active_pane: PaneId,
}

impl DockState {
    #[must_use]
    pub fn single_pane(root_id: impl Into<String>) -> Self {
        let root_pane = PaneId(root_id.into());
        let mut panes = BTreeMap::new();
        panes.insert(
            root_pane.clone(),
            PaneNode {
                id: root_pane.clone(),
                tabs: Vec::new(),
                active_tab: None,
            },
        );
        Self {
            active_pane: root_pane.clone(),
            root_pane,
            panes,
            splits: BTreeMap::new(),
        }
    }

    #[must_use]
    pub fn find_content_tab(&self, content_id: &str) -> Option<(PaneId, TabId)> {
        for (pid, pane) in &self.panes {
            if let Some(tab) = pane.tabs.iter().find(|t| t.content_id == content_id) {
                return Some((pid.clone(), tab.id.clone()));
            }
        }
        None
    }
}

/// Invertible layout operation; applying an op returns `(next_state, inverse_ops)`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum LayoutOp {
    InsertTab {
        pane_id: PaneId,
        tab: TabRecord,
        index: usize,
        select: bool,
    },
    RemoveTab {
        pane_id: PaneId,
        tab_id: TabId,
    },
    SelectTab {
        pane_id: PaneId,
        tab_id: TabId,
    },
    FocusPane {
        pane_id: PaneId,
    },
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DockError {
    #[error("unknown pane: {0}")]
    UnknownPane(String),
    #[error("unknown tab: {0}")]
    UnknownTab(String),
    #[error("nothing to undo")]
    NothingToUndo,
    #[error("nothing to redo")]
    NothingToRedo,
}

/// Apply one [`LayoutOp`] purely and return the updated state plus its exact inverse ops.
pub fn apply_op(mut state: DockState, op: &LayoutOp) -> Result<(DockState, Vec<LayoutOp>), DockError> {
    match op {
        LayoutOp::InsertTab {
            pane_id,
            tab,
            index,
            select,
        } => {
            let pane = state
                .panes
                .get_mut(pane_id)
                .ok_or_else(|| DockError::UnknownPane(pane_id.0.clone()))?;
            let prev_active = pane.active_tab.clone();
            let pos = (*index).min(pane.tabs.len());
            pane.tabs.insert(pos, tab.clone());
            let mut inv = vec![LayoutOp::RemoveTab {
                pane_id: pane_id.clone(),
                tab_id: tab.id.clone(),
            }];
            if *select {
                pane.active_tab = Some(tab.id.clone());
                if let Some(prev) = prev_active {
                    inv.push(LayoutOp::SelectTab {
                        pane_id: pane_id.clone(),
                        tab_id: prev,
                    });
                }
            }
            Ok((state, inv))
        }
        LayoutOp::RemoveTab { pane_id, tab_id } => {
            let pane = state
                .panes
                .get_mut(pane_id)
                .ok_or_else(|| DockError::UnknownPane(pane_id.0.clone()))?;
            let pos = pane
                .tabs
                .iter()
                .position(|t| &t.id == tab_id)
                .ok_or_else(|| DockError::UnknownTab(tab_id.0.clone()))?;
            let removed = pane.tabs.remove(pos);
            let was_active = pane.active_tab.as_ref() == Some(tab_id);
            if was_active {
                pane.active_tab = pane.tabs.first().map(|t| t.id.clone());
            }
            let inv = vec![LayoutOp::InsertTab {
                pane_id: pane_id.clone(),
                tab: removed,
                index: pos,
                select: was_active,
            }];
            Ok((state, inv))
        }
        LayoutOp::SelectTab { pane_id, tab_id } => {
            let pane = state
                .panes
                .get_mut(pane_id)
                .ok_or_else(|| DockError::UnknownPane(pane_id.0.clone()))?;
            if !pane.tabs.iter().any(|t| &t.id == tab_id) {
                return Err(DockError::UnknownTab(tab_id.0.clone()));
            }
            let prev = pane.active_tab.replace(tab_id.clone());
            let inv = prev
                .map(|p| LayoutOp::SelectTab {
                    pane_id: pane_id.clone(),
                    tab_id: p,
                })
                .into_iter()
                .collect();
            Ok((state, inv))
        }
        LayoutOp::FocusPane { pane_id } => {
            if !state.panes.contains_key(pane_id) {
                return Err(DockError::UnknownPane(pane_id.0.clone()));
            }
            let prev = std::mem::replace(&mut state.active_pane, pane_id.clone());
            Ok((state, vec![LayoutOp::FocusPane { pane_id: prev }]))
        }
    }
}

/// Deterministically replay a sequence of operations from `initial`.
pub fn replay(initial: DockState, ops: &[LayoutOp]) -> Result<DockState, DockError> {
    let mut cur = initial;
    for op in ops {
        cur = apply_op(cur, op)?.0;
    }
    Ok(cur)
}

/// Plan opening `content_id`: focuses an existing tab if found, else inserts into `active_pane`.
#[must_use]
pub fn plan_open_content(
    state: &DockState,
    tab_id: TabId,
    kind: impl Into<String>,
    content_id: impl Into<String>,
    title: impl Into<String>,
) -> LayoutOp {
    let content_id = content_id.into();
    if let Some((pid, existing)) = state.find_content_tab(&content_id) {
        return LayoutOp::SelectTab {
            pane_id: pid,
            tab_id: existing,
        };
    }
    let idx = state
        .panes
        .get(&state.active_pane)
        .map(|p| p.tabs.len())
        .unwrap_or(0);
    LayoutOp::InsertTab {
        pane_id: state.active_pane.clone(),
        tab: TabRecord {
            id: tab_id,
            kind: kind.into(),
            content_id,
            title: title.into(),
        },
        index: idx,
        select: true,
    }
}

/// Linear undo/redo history controller over [`DockState`].
#[derive(Debug, Clone)]
pub struct Sequencer {
    state: DockState,
    undo_stack: Vec<(Vec<LayoutOp>, Vec<LayoutOp>)>,
    redo_stack: Vec<(Vec<LayoutOp>, Vec<LayoutOp>)>,
}

impl Sequencer {
    #[must_use]
    pub fn new(initial: DockState) -> Self {
        Self {
            state: initial,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    #[must_use]
    pub fn state(&self) -> &DockState {
        &self.state
    }

    #[must_use]
    pub fn undo_depth(&self) -> usize {
        self.undo_stack.len()
    }

    #[must_use]
    pub fn redo_depth(&self) -> usize {
        self.redo_stack.len()
    }

    pub fn commit(&mut self, op: LayoutOp) -> Result<&DockState, DockError> {
        let (next, inv) = apply_op(self.state.clone(), &op)?;
        self.state = next;
        self.undo_stack.push((vec![op], inv));
        self.redo_stack.clear();
        Ok(&self.state)
    }

    pub fn undo(&mut self) -> Result<&DockState, DockError> {
        let (fwd, inv) = self.undo_stack.pop().ok_or(DockError::NothingToUndo)?;
        self.state = replay(self.state.clone(), &inv)?;
        self.redo_stack.push((fwd, inv));
        Ok(&self.state)
    }

    pub fn redo(&mut self) -> Result<&DockState, DockError> {
        let (fwd, inv) = self.redo_stack.pop().ok_or(DockError::NothingToRedo)?;
        self.state = replay(self.state.clone(), &fwd)?;
        self.undo_stack.push((fwd, inv));
        Ok(&self.state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dock_sequencer_round_trips_undo_redo_and_reuses_tabs() {
        let initial = DockState::single_pane("main");
        let mut seq = Sequencer::new(initial);

        let open_chat = plan_open_content(&seq.state().clone(), TabId("t1".into()), "widget", "agent.chat", "Agent Chat");
        seq.commit(open_chat).unwrap();
        assert_eq!(seq.state().panes[&PaneId("main".into())].tabs.len(), 1);

        // Re-opening same content_id reuses existing tab instead of duplicating.
        let reopen = plan_open_content(&seq.state().clone(), TabId("t2".into()), "widget", "agent.chat", "Agent Chat");
        assert!(matches!(reopen, LayoutOp::SelectTab { .. }));

        seq.undo().unwrap();
        assert!(seq.state().panes[&PaneId("main".into())].tabs.is_empty());
        assert_eq!(seq.redo_depth(), 1);

        seq.redo().unwrap();
        assert_eq!(seq.state().panes[&PaneId("main".into())].tabs.len(), 1);
    }
}
