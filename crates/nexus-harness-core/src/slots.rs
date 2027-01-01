// SPDX-License-Identifier: Apache-2.0
//! Typed slot registry enforcing **declaration = render authorization**.
//!
//! Covers all five composition shapes from `dsh-client-ui-slots`:
//! `Single`, `List`, `Keyed`, `Chain`, and `Hoc`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Composition shape of a declared UI slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SlotKind {
    Single,
    List,
    Keyed,
    Chain,
    Hoc,
}

/// Declaration of one typed slot owned by `owner`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlotSpec {
    pub key: String,
    pub kind: SlotKind,
    pub owner: String,
}

/// One registered occupant inside an authorized slot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlotEntry {
    pub entry_id: String,
    pub priority: i32,
}

/// Fail-closed errors from slot declaration or claiming.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum SlotError {
    #[error("slot already declared: {0}")]
    AlreadyDeclared(String),
    #[error("slot not declared (cannot claim): {0}")]
    UndeclaredSlot(String),
    #[error("single slot {0} already has an occupant")]
    SingleSlotOccupied(String),
}

/// Authorization table mapping declared slots to their ordered occupants.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SlotCore {
    specs: BTreeMap<String, SlotSpec>,
    entries: BTreeMap<String, Vec<SlotEntry>>,
}

impl SlotCore {
    /// Create a registry seeded with the root slot (`root`).
    #[must_use]
    pub fn with_root() -> Self {
        let mut core = Self::default();
        let _ = core.declare(SlotSpec {
            key: "root".into(),
            kind: SlotKind::Single,
            owner: "kernel".into(),
        });
        core
    }

    /// Declare a new slot; rejects duplicate declarations fail-closed.
    pub fn declare(&mut self, spec: SlotSpec) -> Result<(), SlotError> {
        if self.specs.contains_key(&spec.key) {
            return Err(SlotError::AlreadyDeclared(spec.key));
        }
        self.entries.entry(spec.key.clone()).or_default();
        self.specs.insert(spec.key.clone(), spec);
        Ok(())
    }

    /// Claim an already-declared slot; enforces single-occupant rule and priority order.
    pub fn claim(&mut self, slot_key: &str, entry: SlotEntry) -> Result<(), SlotError> {
        let spec = self
            .specs
            .get(slot_key)
            .ok_or_else(|| SlotError::UndeclaredSlot(slot_key.to_owned()))?;
        let list = self.entries.entry(slot_key.to_owned()).or_default();
        if spec.kind == SlotKind::Single && !list.is_empty() {
            return Err(SlotError::SingleSlotOccupied(slot_key.to_owned()));
        }
        list.push(entry);
        list.sort_by_key(|e| (e.priority, e.entry_id.clone()));
        Ok(())
    }

    /// Collapse a declared slot and return all removed entry IDs.
    pub fn collapse(&mut self, slot_key: &str) -> Vec<String> {
        self.specs.remove(slot_key);
        self.entries
            .remove(slot_key)
            .unwrap_or_default()
            .into_iter()
            .map(|e| e.entry_id)
            .collect()
    }

    #[must_use]
    pub fn specs(&self) -> Vec<&SlotSpec> {
        self.specs.values().collect()
    }

    #[must_use]
    pub fn entries_for(&self, slot_key: &str) -> &[SlotEntry] {
        self.entries
            .get(slot_key)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_declaration_authorization_and_single_slot_uniqueness() {
        let mut core = SlotCore::with_root();
        assert!(matches!(
            core.claim(
                "missing",
                SlotEntry {
                    entry_id: "x".into(),
                    priority: 0
                }
            ),
            Err(SlotError::UndeclaredSlot(_))
        ));

        core.claim(
            "root",
            SlotEntry {
                entry_id: "shell".into(),
                priority: 0,
            },
        )
        .unwrap();
        assert!(matches!(
            core.claim(
                "root",
                SlotEntry {
                    entry_id: "other".into(),
                    priority: 1
                }
            ),
            Err(SlotError::SingleSlotOccupied(_))
        ));
    }

    #[test]
    fn list_slot_orders_by_priority_and_collapses() {
        let mut core = SlotCore::with_root();
        core.declare(SlotSpec {
            key: "ops.widgets".into(),
            kind: SlotKind::List,
            owner: "shell".into(),
        })
        .unwrap();
        core.claim(
            "ops.widgets",
            SlotEntry {
                entry_id: "b".into(),
                priority: 20,
            },
        )
        .unwrap();
        core.claim(
            "ops.widgets",
            SlotEntry {
                entry_id: "a".into(),
                priority: 10,
            },
        )
        .unwrap();
        assert_eq!(core.entries_for("ops.widgets")[0].entry_id, "a");
        assert_eq!(core.collapse("ops.widgets").len(), 2);
        assert!(core.entries_for("ops.widgets").is_empty());
    }
}
