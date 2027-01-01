// SPDX-License-Identifier: Apache-2.0
//! Clean-room pure-Rust namespaced KV domain store inspired by
//! `deepseek-ai/deepseek-harness` (`packages/storage`, MIT).
//!
//! Stores non-session application records across named domains with optimistic
//! revision checks and an emitted change log.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

/// One change emitted when a domain record is written or deleted.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DomainChangeEvent {
    pub seq: u64,
    pub domain: String,
    pub key: String,
    pub revision: u64,
    pub deleted: bool,
}

/// One stored JSON document with its monotonic revision counter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DomainEntry {
    pub domain: String,
    pub key: String,
    pub revision: u64,
    pub value: Value,
}

/// Errors produced by [`DomainKvStore`] mutations.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum StorageError {
    #[error("domain and key must not be empty")]
    EmptyField,
    #[error("revision conflict for {domain}:{key}: expected {expected}, current {current}")]
    RevisionConflict {
        domain: String,
        key: String,
        expected: u64,
        current: u64,
    },
}

/// In-memory change-emitting namespaced KV domain store.
#[derive(Debug, Clone, Default)]
pub struct DomainKvStore {
    entries: BTreeMap<(String, String), DomainEntry>,
    changes: Vec<DomainChangeEvent>,
}

impl DomainKvStore {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Writes `value` under `(domain, key)`. When `expected_revision` is `Some(r)`,
    /// the write succeeds only if the current revision equals `r` (`0` means absent).
    pub fn put(
        &mut self,
        domain: impl Into<String>,
        key: impl Into<String>,
        value: Value,
        expected_revision: Option<u64>,
    ) -> Result<u64, StorageError> {
        let domain = domain.into();
        let key = key.into();
        if domain.trim().is_empty() || key.trim().is_empty() {
            return Err(StorageError::EmptyField);
        }
        let map_key = (domain.clone(), key.clone());
        let current = self.entries.get(&map_key).map_or(0, |e| e.revision);
        if let Some(expected) = expected_revision {
            if expected != current {
                return Err(StorageError::RevisionConflict {
                    domain,
                    key,
                    expected,
                    current,
                });
            }
        }
        let next_rev = current.saturating_add(1);
        self.entries.insert(
            map_key,
            DomainEntry {
                domain: domain.clone(),
                key: key.clone(),
                revision: next_rev,
                value,
            },
        );
        self.emit(domain, key, next_rev, false);
        Ok(next_rev)
    }

    pub fn get(&self, domain: &str, key: &str) -> Option<&DomainEntry> {
        self.entries.get(&(domain.to_owned(), key.to_owned()))
    }

    pub fn delete(&mut self, domain: &str, key: &str) -> bool {
        let map_key = (domain.to_owned(), key.to_owned());
        if let Some(prev) = self.entries.remove(&map_key) {
            self.emit(domain.to_owned(), key.to_owned(), prev.revision, true);
            true
        } else {
            false
        }
    }

    #[must_use]
    pub fn list_domain(&self, domain: &str) -> Vec<&DomainEntry> {
        self.entries
            .values()
            .filter(|e| e.domain == domain)
            .collect()
    }

    #[must_use]
    pub fn changes(&self) -> &[DomainChangeEvent] {
        &self.changes
    }

    fn emit(&mut self, domain: String, key: String, revision: u64, deleted: bool) {
        let seq = (self.changes.len() as u64) + 1;
        self.changes.push(DomainChangeEvent {
            seq,
            domain,
            key,
            revision,
            deleted,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn domain_kv_enforces_optimistic_revisions_and_emits_changes() {
        let mut store = DomainKvStore::new();
        let r1 = store.put("workspace", "main", json!({"name": "Nexus"}), Some(0)).unwrap();
        assert_eq!(r1, 1);
        assert_eq!(
            store.put("workspace", "main", json!({"name": "Race"}), Some(0)),
            Err(StorageError::RevisionConflict {
                domain: "workspace".into(),
                key: "main".into(),
                expected: 0,
                current: 1,
            })
        );
        let r2 = store.put("workspace", "main", json!({"name": "NexusZT"}), Some(1)).unwrap();
        assert_eq!(r2, 2);
        assert!(store.delete("workspace", "main"));
        assert_eq!(store.changes().len(), 3);
        assert!(store.changes()[2].deleted);
    }
}
