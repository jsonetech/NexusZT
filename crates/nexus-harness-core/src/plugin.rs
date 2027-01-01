// SPDX-License-Identifier: Apache-2.0
//! Cordis-style effect-scoped plugin registry.
//!
//! Every plugin contribution attaches to an [`EffectScope`] and returns a
//! disposer; unloading a plugin unwinds its registered effects in strict LIFO
//! order so there is no privileged core to patch and no leaked registration.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Branded identifier for a registered plugin.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PluginId(pub String);

impl PluginId {
    /// Construct a validated plugin identifier (non-empty).
    pub fn new(id: impl Into<String>) -> Result<Self, PluginError> {
        let s = id.into().trim().to_owned();
        if s.is_empty() {
            return Err(PluginError::InvalidId(s));
        }
        Ok(Self(s))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Declarative metadata for one plugin layer in an ordered composition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginManifest {
    pub id: PluginId,
    pub layer: u32,
    pub capabilities: Vec<String>,
    pub slots_declared: Vec<String>,
    pub slots_claimed: Vec<String>,
}

/// Errors produced when loading or unloading plugins.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum PluginError {
    #[error("invalid plugin id: {0:?}")]
    InvalidId(String),
    #[error("plugin already registered: {0}")]
    Duplicate(String),
    #[error("plugin not found: {0}")]
    NotFound(String),
}

type Disposer = Box<dyn FnOnce() + Send>;

/// Owns reversible registration effects for a single plugin.
#[derive(Default)]
pub struct EffectScope {
    disposers: Vec<Disposer>,
}

impl EffectScope {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a cleanup effect that runs when this scope is disposed (LIFO).
    pub fn on_dispose(&mut self, f: impl FnOnce() + Send + 'static) {
        self.disposers.push(Box::new(f));
    }

    /// Number of active effects tracked in this scope.
    #[must_use]
    pub fn effect_count(&self) -> usize {
        self.disposers.len()
    }

    /// Run all disposers in strict LIFO order.
    pub fn dispose(mut self) {
        while let Some(d) = self.disposers.pop() {
            d();
        }
    }
}

struct RegisteredPlugin {
    manifest: PluginManifest,
    scope: EffectScope,
}

/// Ordered, conflict-checked plugin registry mirroring Cordis lifecycle semantics.
#[derive(Default)]
pub struct PluginRegistry {
    plugins: BTreeMap<PluginId, RegisteredPlugin>,
}

impl PluginRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a plugin manifest and attach its reversible [`EffectScope`].
    pub fn register(
        &mut self,
        manifest: PluginManifest,
        scope: EffectScope,
    ) -> Result<(), PluginError> {
        if self.plugins.contains_key(&manifest.id) {
            return Err(PluginError::Duplicate(manifest.id.0.clone()));
        }
        self.plugins.insert(
            manifest.id.clone(),
            RegisteredPlugin { manifest, scope },
        );
        Ok(())
    }

    /// Unload a plugin and unwind its effects in LIFO order.
    pub fn unload(&mut self, id: &PluginId) -> Result<(), PluginError> {
        let entry = self
            .plugins
            .remove(id)
            .ok_or_else(|| PluginError::NotFound(id.0.clone()))?;
        entry.scope.dispose();
        Ok(())
    }

    /// Return manifests ordered by `(layer, id)` for deterministic composition.
    #[must_use]
    pub fn ordered_manifests(&self) -> Vec<&PluginManifest> {
        let mut out: Vec<&PluginManifest> = self.plugins.values().map(|p| &p.manifest).collect();
        out.sort_by_key(|m| (m.layer, m.id.as_str()));
        out
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.plugins.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.plugins.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[test]
    fn effects_unwind_in_lifo_order_on_unload() {
        let log = Arc::new(Mutex::new(Vec::<u8>::new()));
        let mut scope = EffectScope::new();
        for i in [1u8, 2, 3] {
            let log_c = Arc::clone(&log);
            scope.on_dispose(move || log_c.lock().unwrap().push(i));
        }

        let mut reg = PluginRegistry::new();
        let id = PluginId::new("core.chat").unwrap();
        reg.register(
            PluginManifest {
                id: id.clone(),
                layer: 10,
                capabilities: vec!["chat".into()],
                slots_declared: vec!["chat.body".into()],
                slots_claimed: vec!["root".into()],
            },
            scope,
        )
        .unwrap();

        reg.unload(&id).unwrap();
        assert_eq!(*log.lock().unwrap(), vec![3, 2, 1]);
        assert!(reg.is_empty());
    }

    #[test]
    fn duplicate_plugin_and_empty_id_fail_closed() {
        assert!(PluginId::new("   ").is_err());
        let mut reg = PluginRegistry::new();
        let m = PluginManifest {
            id: PluginId::new("p1").unwrap(),
            layer: 0,
            capabilities: vec![],
            slots_declared: vec![],
            slots_claimed: vec![],
        };
        reg.register(m.clone(), EffectScope::new()).unwrap();
        assert!(matches!(
            reg.register(m, EffectScope::new()),
            Err(PluginError::Duplicate(_))
        ));
    }
}
