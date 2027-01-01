// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/scope.md`, MIT).
//!
//! Scoped registration layers with insertion-ordered `NamedEntries`,
//! identity-keyed `AnonymousEntries`, idempotent undo tokens, and automatic
//! reclamation of empty exact-scope layers.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Opaque identity key for a registration scope (e.g. a live session or agent id).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ScopeKey(pub String);

/// Errors produced by scoped entry tables.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ScopeError {
    #[error("duplicate named entry '{0}' in scope layer")]
    DuplicateEntry(String),
    #[error("entry name must be non-empty")]
    EmptyName,
}

/// Trait implemented by concrete registry layers so empty scoped layers are reclaimed.
pub trait ScopeLayer: Default {
    fn is_empty(&self) -> bool;
}

/// Insertion-ordered named entry table with duplicate rejection and idempotent removal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedEntries<V> {
    order: Vec<String>,
    values: BTreeMap<String, V>,
}

impl<V> Default for NamedEntries<V> {
    fn default() -> Self {
        Self {
            order: Vec::new(),
            values: BTreeMap::new(),
        }
    }
}

impl<V: Clone> NamedEntries<V> {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, name: impl Into<String>, value: V) -> Result<(), ScopeError> {
        let key = name.into();
        if key.trim().is_empty() {
            return Err(ScopeError::EmptyName);
        }
        if self.values.contains_key(&key) {
            return Err(ScopeError::DuplicateEntry(key));
        }
        self.order.push(key.clone());
        self.values.insert(key, value);
        Ok(())
    }

    /// Idempotent exact-entry removal; returns `true` only when the entry existed.
    pub fn remove(&mut self, name: &str) -> bool {
        if self.values.remove(name).is_some() {
            self.order.retain(|k| k != name);
            true
        } else {
            false
        }
    }

    #[must_use]
    pub fn get(&self, name: &str) -> Option<&V> {
        self.values.get(name)
    }

    #[must_use]
    pub fn iter_ordered(&self) -> Vec<(&str, &V)> {
        self.order
            .iter()
            .filter_map(|k| self.values.get(k).map(|v| (k.as_str(), v)))
            .collect()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.values.len()
    }
}

/// Identity-keyed append list where equal values remain distinct entries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnonymousEntries<V> {
    next_id: u64,
    entries: Vec<(u64, V)>,
}

impl<V> Default for AnonymousEntries<V> {
    fn default() -> Self {
        Self {
            next_id: 1,
            entries: Vec::new(),
        }
    }
}

impl<V> AnonymousEntries<V> {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends a value and returns its unique removal token.
    pub fn push(&mut self, value: V) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.entries.push((id, value));
        id
    }

    /// Idempotent exact-entry removal by token.
    pub fn remove(&mut self, id: u64) -> bool {
        let before = self.entries.len();
        self.entries.retain(|(entry_id, _)| *entry_id != id);
        self.entries.len() != before
    }

    #[must_use]
    pub fn values(&self) -> Vec<&V> {
        self.entries.iter().map(|(_, v)| v).collect()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }
}

/// Eager global layer plus lazily created exact-scope layers with automatic reclamation.
#[derive(Debug, Default)]
pub struct ScopedLayers<L: ScopeLayer> {
    global: L,
    scoped: BTreeMap<ScopeKey, L>,
}

impl<L: ScopeLayer> ScopedLayers<L> {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn global(&self) -> &L {
        &self.global
    }

    pub fn global_mut(&mut self) -> &mut L {
        &mut self.global
    }

    /// Reads an exact scope without allocating a layer.
    #[must_use]
    pub fn peek(&self, key: Option<&ScopeKey>) -> Option<&L> {
        key.and_then(|k| self.scoped.get(k))
    }

    /// Returns or lazily creates the mutable layer for `key`.
    pub fn layer_mut(&mut self, key: &ScopeKey) -> &mut L {
        self.scoped.entry(key.clone()).or_default()
    }

    /// Reclaims the exact scope layer if and only if its entire contribution is empty.
    pub fn reclaim_if_empty(&mut self, key: &ScopeKey) -> bool {
        if self.scoped.get(key).is_some_and(ScopeLayer::is_empty) {
            self.scoped.remove(key);
            true
        } else {
            false
        }
    }

    #[must_use]
    pub fn scoped_count(&self) -> usize {
        self.scoped.len()
    }
}

/// Merges insertion-ordered global named entries followed by scoped shadows.
#[must_use]
pub fn merge_named<V: Clone>(
    global: &NamedEntries<V>,
    scoped: Option<&NamedEntries<V>>,
) -> Vec<(String, V)> {
    let mut merged: BTreeMap<String, usize> = BTreeMap::new();
    let mut out: Vec<(String, V)> = Vec::new();
    for (k, v) in global.iter_ordered() {
        merged.insert(k.to_owned(), out.len());
        out.push((k.to_owned(), v.clone()));
    }
    if let Some(overlay) = scoped {
        for (k, v) in overlay.iter_ordered() {
            if let Some(&idx) = merged.get(k) {
                out[idx].1 = v.clone();
            } else {
                merged.insert(k.to_owned(), out.len());
                out.push((k.to_owned(), v.clone()));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct TestLayer {
        named: NamedEntries<String>,
        anon: AnonymousEntries<String>,
    }

    impl ScopeLayer for TestLayer {
        fn is_empty(&self) -> bool {
            self.named.is_empty() && self.anon.is_empty()
        }
    }

    #[test]
    fn scoped_layers_merge_shadows_and_reclaim_when_whole_layer_empty() {
        let mut layers: ScopedLayers<TestLayer> = ScopedLayers::new();
        let sk = ScopeKey("sess-1".into());
        assert!(layers.peek(Some(&sk)).is_none());
        assert_eq!(layers.scoped_count(), 0);

        layers.global_mut().named.insert("a", "global-a".into()).unwrap();
        layers.global_mut().named.insert("b", "global-b".into()).unwrap();

        let scoped = layers.layer_mut(&sk);
        scoped.named.insert("b", "scoped-b".into()).unwrap();
        assert_eq!(
            scoped.named.insert("b", "dup".into()),
            Err(ScopeError::DuplicateEntry("b".into()))
        );
        let tok1 = scoped.anon.push("same".into());
        let tok2 = scoped.anon.push("same".into());
        assert_ne!(tok1, tok2);

        let merged = merge_named(
            &layers.global().named,
            layers.peek(Some(&sk)).map(|l| &l.named),
        );
        assert_eq!(
            merged,
            vec![
                ("a".into(), "global-a".into()),
                ("b".into(), "scoped-b".into()),
            ]
        );

        assert!(layers.layer_mut(&sk).named.remove("b"));
        assert!(!layers.layer_mut(&sk).named.remove("b"));
        assert!(!layers.reclaim_if_empty(&sk));

        assert!(layers.layer_mut(&sk).anon.remove(tok1));
        assert!(!layers.reclaim_if_empty(&sk));
        assert!(layers.layer_mut(&sk).anon.remove(tok2));
        assert!(layers.reclaim_if_empty(&sk));
        assert_eq!(layers.scoped_count(), 0);
    }
}
