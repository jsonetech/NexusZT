// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/session-projection.md`, MIT).
//!
//! Synchronous session projection registry with ref-counted same-version
//! sharing, stopped-unit prefix isolation, `summaryKeys()` filtering, and
//! single-cut `asOfSeq` snapshots.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

use crate::session::{SessionEvent, SessionLog};

/// Position and status metadata for one key inside a [`ProjectionSnapshot`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectionStateMeta {
    /// Seq of the last event folded into the served state (`-1` for empty log).
    pub seq: i64,
    pub state_version: u32,
    pub registered: bool,
    pub error: bool,
}

/// One consistent synchronous read cut over a session's registered projections.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectionSnapshot {
    pub as_of_seq: i64,
    pub values: BTreeMap<String, Value>,
    pub meta: BTreeMap<String, ProjectionStateMeta>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Options controlling persisted-cache format version admission.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CachedSnapshotOptions {
    pub accept_lower_format_version: bool,
}

/// Pure fold closure: `(previous_state, event) -> Result<next_state, error_message>`.
pub type ProjectionApplyFn = Arc<dyn Fn(&Value, &SessionEvent) -> Result<Value, String> + Send + Sync>;
/// Optional client-view projection closure: `state -> wire_value`.
pub type ProjectionViewFn = Arc<dyn Fn(&Value) -> Value + Send + Sync>;
/// Initial-state factory: `() -> initial_state`.
pub type ProjectionInitFn = Arc<dyn Fn() -> Value + Send + Sync>;

/// Registration definition for one projection unit.
pub struct ProjectionUnit {
    pub key: String,
    pub state_version: u32,
    /// `true` for client-visible units; `false` for host-only units.
    pub client_visible: bool,
    /// `true` when included in `summary_keys()` (only meaningful for client-visible units).
    pub summary: bool,
    pub init: ProjectionInitFn,
    pub apply: ProjectionApplyFn,
    pub view: Option<ProjectionViewFn>,
}

/// Errors returned by [`SessionProjectionRegistry`].
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ProjectionError {
    #[error("projection key must be non-empty")]
    EmptyKey,
    #[error("projection '{key}' version mismatch: registered v{existing}, requested v{requested}")]
    VersionMismatch {
        key: String,
        existing: u32,
        requested: u32,
    },
    #[error("client-visible projection '{0}' requires a view function")]
    MissingView(String),
}

struct RegisteredUnit {
    unit: ProjectionUnit,
    refs: usize,
}

/// Registry of synchronous session projection units.
#[derive(Default)]
pub struct SessionProjectionRegistry {
    units: BTreeMap<String, RegisteredUnit>,
}

impl SessionProjectionRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a unit; same-key + same-version callers share one ref-counted unit.
    pub fn register(&mut self, unit: ProjectionUnit) -> Result<usize, ProjectionError> {
        if unit.key.trim().is_empty() {
            return Err(ProjectionError::EmptyKey);
        }
        if unit.client_visible && unit.view.is_none() {
            return Err(ProjectionError::MissingView(unit.key));
        }
        if let Some(entry) = self.units.get_mut(&unit.key) {
            if entry.unit.state_version != unit.state_version {
                return Err(ProjectionError::VersionMismatch {
                    key: unit.key,
                    existing: entry.unit.state_version,
                    requested: unit.state_version,
                });
            }
            entry.refs += 1;
            return Ok(entry.refs);
        }
        let key = unit.key.clone();
        self.units.insert(key, RegisteredUnit { unit, refs: 1 });
        Ok(1)
    }

    /// Releases one reference; removes the unit when its ref count reaches zero.
    pub fn unregister(&mut self, key: &str) -> bool {
        let Some(entry) = self.units.get_mut(key) else {
            return false;
        };
        entry.refs = entry.refs.saturating_sub(1);
        if entry.refs == 0 {
            self.units.remove(key);
        }
        true
    }

    /// Returns the client-visible keys whose `summary` flag is `true`.
    #[must_use]
    pub fn summary_keys(&self) -> BTreeSet<String> {
        self.units
            .iter()
            .filter(|(_, e)| e.unit.client_visible && e.unit.summary)
            .map(|(k, _)| k.clone())
            .collect()
    }

    /// Checks whether a cached record written under `cached_version` may serve `header_version`.
    #[must_use]
    pub fn cache_version_allowed(
        cached_version: u32,
        header_version: u32,
        opts: CachedSnapshotOptions,
    ) -> bool {
        if cached_version > header_version {
            return false;
        }
        if cached_version < header_version {
            return opts.accept_lower_format_version;
        }
        true
    }

    /// Computes a consistent synchronous snapshot over `keys` (or all registered units if `None`).
    #[must_use]
    pub fn get_projections(
        &self,
        log: &SessionLog,
        keys: Option<&BTreeSet<String>>,
    ) -> ProjectionSnapshot {
        let events = log.events();
        let as_of_seq = events.last().map(|e| e.seq as i64).unwrap_or(-1);
        let mut values = BTreeMap::new();
        let mut meta = BTreeMap::new();
        let mut first_client_error: Option<String> = None;

        for (key, entry) in &self.units {
            if let Some(sel) = keys {
                if !sel.contains(key) {
                    continue;
                }
            }
            let unit = &entry.unit;
            let mut state = (unit.init)();
            let mut accepted_seq: i64 = -1;
            let mut unit_err: Option<String> = None;

            for ev in events {
                match (unit.apply)(&state, ev) {
                    Ok(next) => {
                        state = next;
                        accepted_seq = ev.seq as i64;
                    }
                    Err(err) => {
                        unit_err = Some(err);
                        break;
                    }
                }
            }

            let failed = unit_err.is_some();
            if unit.client_visible {
                if let Some(view_fn) = &unit.view {
                    values.insert(key.clone(), view_fn(&state));
                }
                if first_client_error.is_none() {
                    first_client_error = unit_err;
                }
            }

            meta.insert(
                key.clone(),
                ProjectionStateMeta {
                    seq: accepted_seq,
                    state_version: unit.state_version,
                    registered: true,
                    error: failed,
                },
            );
        }

        ProjectionSnapshot {
            as_of_seq,
            values,
            meta,
            error: first_client_error,
        }
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.units.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.units.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::SessionEventKind;
    use serde_json::json;
    use uuid::Uuid;

    #[test]
    fn registry_shares_same_version_rejects_mismatch_and_filters_summary_keys() {
        let mut reg = SessionProjectionRegistry::new();
        let make = |key: &str, ver: u32, client: bool, summary: bool| ProjectionUnit {
            key: key.into(),
            state_version: ver,
            client_visible: client,
            summary,
            init: Arc::new(|| json!(0)),
            apply: Arc::new(|s, _| Ok(json!(s.as_u64().unwrap_or(0) + 1))),
            view: if client {
                Some(Arc::new(|s| s.clone()))
            } else {
                None
            },
        };

        assert_eq!(reg.register(make("count", 1, true, true)).unwrap(), 1);
        assert_eq!(reg.register(make("count", 1, true, true)).unwrap(), 2);
        assert!(matches!(
            reg.register(make("count", 2, true, true)),
            Err(ProjectionError::VersionMismatch { .. })
        ));
        reg.register(make("detail", 1, true, false)).unwrap();
        reg.register(make("host_only", 1, false, false)).unwrap();

        let sum = reg.summary_keys();
        assert!(sum.contains("count"));
        assert!(!sum.contains("detail"));
        assert!(!sum.contains("host_only"));

        assert!(reg.unregister("count"));
        assert_eq!(reg.len(), 3);
        assert!(reg.unregister("count"));
        assert_eq!(reg.len(), 2);
    }

    #[test]
    fn stopped_unit_keeps_accepted_prefix_without_stopping_other_units() {
        let mut reg = SessionProjectionRegistry::new();
        reg.register(ProjectionUnit {
            key: "flaky".into(),
            state_version: 1,
            client_visible: true,
            summary: true,
            init: Arc::new(|| json!(0)),
            apply: Arc::new(|s, ev| {
                if ev.seq == 1 {
                    Err("bad event".into())
                } else {
                    Ok(json!(s.as_u64().unwrap_or(0) + 1))
                }
            }),
            view: Some(Arc::new(|s| s.clone())),
        })
        .unwrap();
        reg.register(ProjectionUnit {
            key: "healthy".into(),
            state_version: 1,
            client_visible: true,
            summary: true,
            init: Arc::new(|| json!(0)),
            apply: Arc::new(|s, _| Ok(json!(s.as_u64().unwrap_or(0) + 1))),
            view: Some(Arc::new(|s| s.clone())),
        })
        .unwrap();

        let mut log = SessionLog::new(Uuid::nil());
        log.append(0, 0, "e0", SessionEventKind::TurnStart, 1, json!({}));
        log.append(0, 1, "e1", SessionEventKind::UserMessage, 2, json!({}));
        log.append(0, 2, "e2", SessionEventKind::TurnEnd, 3, json!({}));

        let snap = reg.get_projections(&log, None);
        assert_eq!(snap.as_of_seq, 2);
        assert_eq!(snap.values["flaky"], json!(1));
        assert_eq!(snap.values["healthy"], json!(3));
        assert!(snap.meta["flaky"].error);
        assert_eq!(snap.meta["flaky"].seq, 0);
        assert!(!snap.meta["healthy"].error);
        assert_eq!(snap.error.as_deref(), Some("bad event"));
        assert!(SessionProjectionRegistry::cache_version_allowed(
            1,
            2,
            CachedSnapshotOptions {
                accept_lower_format_version: true
            }
        ));
        assert!(!SessionProjectionRegistry::cache_version_allowed(
            3,
            2,
            CachedSnapshotOptions {
                accept_lower_format_version: true
            }
        ));
    }
}
