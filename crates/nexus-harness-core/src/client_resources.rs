// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/client-resources.md`, MIT).
//!
//! `dsh-resource://<protocol>/...` parser, unique-provider registry,
//! holder-ref-counted stream lifecycle, and stale-preserving `failed` state.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

/// Prefix of every client resource address.
pub const RESOURCE_URL_PREFIX: &str = "dsh-resource://";

/// Lifecycle status of a resource address snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ResourceStatus {
    None,
    Loading,
    Live,
    Failed,
}

/// Snapshot returned by a resource read; keeps last `value` beside `failure`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResourceSnapshot {
    pub status: ResourceStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failure: Option<String>,
}

impl Default for ResourceSnapshot {
    fn default() -> Self {
        Self {
            status: ResourceStatus::None,
            value: None,
            failure: None,
        }
    }
}

/// Errors returned by [`ClientResourceRegistry`].
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ResourceError {
    #[error("resource protocol '{0}' already has a registered provider")]
    DuplicateProtocol(String),
    #[error("resource protocol must be non-empty")]
    EmptyProtocol,
}

/// Extracts the lower-cased protocol key from a `dsh-resource://<protocol>/...` URL.
#[must_use]
pub fn protocol_of(address: &str) -> Option<String> {
    if address.len() < RESOURCE_URL_PREFIX.len() {
        return None;
    }
    let (scheme, rest) = address.split_at(RESOURCE_URL_PREFIX.len());
    if !scheme.eq_ignore_ascii_case(RESOURCE_URL_PREFIX) {
        return None;
    }
    let host = rest.split(['/', '?', '#']).next().unwrap_or("").trim();
    if host.is_empty() {
        return None;
    }
    Some(host.to_ascii_lowercase())
}

struct ResourceRecord {
    holders: usize,
    snapshot: ResourceSnapshot,
}

/// Provider-neutral client resource registry enforcing one provider per protocol.
#[derive(Default)]
pub struct ClientResourceRegistry {
    providers: BTreeSet<String>,
    records: BTreeMap<String, ResourceRecord>,
}

impl ClientResourceRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_provider(&mut self, protocol: &str) -> Result<(), ResourceError> {
        let key = protocol.trim().to_ascii_lowercase();
        if key.is_empty() {
            return Err(ResourceError::EmptyProtocol);
        }
        if !self.providers.insert(key.clone()) {
            return Err(ResourceError::DuplicateProtocol(key));
        }
        for (addr, rec) in &mut self.records {
            if protocol_of(addr).as_deref() == Some(key.as_str()) && rec.holders > 0 {
                rec.snapshot = ResourceSnapshot {
                    status: ResourceStatus::Loading,
                    value: None,
                    failure: None,
                };
            }
        }
        Ok(())
    }

    pub fn unregister_provider(&mut self, protocol: &str) -> bool {
        let key = protocol.trim().to_ascii_lowercase();
        if !self.providers.remove(&key) {
            return false;
        }
        for (addr, rec) in &mut self.records {
            if protocol_of(addr).as_deref() == Some(key.as_str()) {
                rec.snapshot = ResourceSnapshot::default();
            }
        }
        true
    }

    /// Acquires a holder reference for `address`.
    pub fn acquire(&mut self, address: &str) -> ResourceSnapshot {
        let has_provider = protocol_of(address).is_some_and(|p| self.providers.contains(&p));
        let rec = self
            .records
            .entry(address.to_owned())
            .or_insert_with(|| ResourceRecord {
                holders: 0,
                snapshot: ResourceSnapshot::default(),
            });
        rec.holders += 1;
        if rec.holders == 1 && has_provider {
            rec.snapshot = ResourceSnapshot {
                status: ResourceStatus::Loading,
                value: None,
                failure: None,
            };
        }
        rec.snapshot.clone()
    }

    /// Releases a holder reference; discards value when last holder leaves.
    pub fn release(&mut self, address: &str) {
        let has_provider = protocol_of(address).is_some_and(|p| self.providers.contains(&p));
        let Some(rec) = self.records.get_mut(address) else {
            return;
        };
        rec.holders = rec.holders.saturating_sub(1);
        if rec.holders == 0 {
            rec.snapshot = ResourceSnapshot {
                status: if has_provider {
                    ResourceStatus::Loading
                } else {
                    ResourceStatus::None
                },
                value: None,
                failure: None,
            };
        }
    }

    /// Delivers an `ok` frame; ignored when there are no active holders.
    pub fn push_ok(&mut self, address: &str, value: Value) -> bool {
        let Some(rec) = self.records.get_mut(address) else {
            return false;
        };
        if rec.holders == 0 {
            return false;
        }
        rec.snapshot = ResourceSnapshot {
            status: ResourceStatus::Live,
            value: Some(value),
            failure: None,
        };
        true
    }

    /// Delivers a failure frame while preserving the last `ok` value.
    pub fn push_failure(&mut self, address: &str, failure: impl Into<String>) -> bool {
        let Some(rec) = self.records.get_mut(address) else {
            return false;
        };
        if rec.holders == 0 {
            return false;
        }
        rec.snapshot.status = ResourceStatus::Failed;
        rec.snapshot.failure = Some(failure.into());
        true
    }

    #[must_use]
    pub fn snapshot(&self, address: &str) -> ResourceSnapshot {
        self.records
            .get(address)
            .map(|r| r.snapshot.clone())
            .unwrap_or_default()
    }

    #[must_use]
    pub fn providers(&self) -> Vec<String> {
        self.providers.iter().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn protocol_of_handles_valid_and_non_resource_addresses() {
        assert_eq!(protocol_of("dsh-resource://file/session/s1/a.md").as_deref(), Some("file"));
        assert_eq!(protocol_of("DSH-RESOURCE://File/session/s1/a").as_deref(), Some("file"));
        assert_eq!(protocol_of("sidebar://guide"), None);
        assert_eq!(protocol_of("/home/me/notes.md"), None);
    }

    #[test]
    fn keeps_last_value_on_failure_and_discards_when_last_holder_leaves() {
        let mut reg = ClientResourceRegistry::new();
        reg.register_provider("file").unwrap();
        assert_eq!(
            reg.register_provider("file"),
            Err(ResourceError::DuplicateProtocol("file".into()))
        );
        let addr = "dsh-resource://file/session/s1/a.md";
        assert_eq!(reg.acquire(addr).status, ResourceStatus::Loading);
        assert!(reg.push_ok(addr, json!({"version": "v1"})));
        assert!(reg.push_failure(addr, "offline"));
        let failed = reg.snapshot(addr);
        assert_eq!(failed.status, ResourceStatus::Failed);
        assert_eq!(failed.value, Some(json!({"version": "v1"})));
        assert_eq!(failed.failure.as_deref(), Some("offline"));

        reg.release(addr);
        assert!(!reg.push_ok(addr, json!({"version": "v2"})));
        assert_eq!(reg.snapshot(addr).status, ResourceStatus::Loading);
        assert_eq!(reg.snapshot(addr).value, None);
    }
}
