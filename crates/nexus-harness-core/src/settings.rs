// SPDX-License-Identifier: Apache-2.0
//! Clean-room pure-Rust revisioned plugin settings store inspired by
//! `deepseek-ai/deepseek-harness` (`packages/settings`, MIT).
//!
//! Supports schema-derived field descriptors, optimistic concurrency via
//! `expected_revision`, and redacted projections for secret fields.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

/// Declared value type for one configurable setting field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SettingFieldType {
    String,
    Boolean,
    Integer { min: Option<i64>, max: Option<i64> },
    Enum { options: Vec<String> },
}

/// Schema descriptor for one live plugin configuration field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SettingDescriptor {
    pub key: String,
    pub label: String,
    pub field_type: SettingFieldType,
    pub default_value: Value,
    pub secret: bool,
}

/// Revisioned configuration record for a single plugin namespace.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SettingsProjection {
    pub plugin_id: String,
    pub revision: u64,
    pub descriptors: Vec<SettingDescriptor>,
    pub values: BTreeMap<String, Value>,
}

/// Errors produced by [`SettingsRegistry`] operations.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum SettingsError {
    #[error("plugin '{0}' is not registered")]
    UnknownPlugin(String),
    #[error("setting key '{key}' is not declared for plugin '{plugin_id}'")]
    UnknownKey { plugin_id: String, key: String },
    #[error("revision conflict for plugin '{plugin_id}': expected {expected}, current {current}")]
    RevisionConflict {
        plugin_id: String,
        expected: u64,
        current: u64,
    },
    #[error("invalid value for setting '{key}': {reason}")]
    InvalidValue { key: String, reason: String },
}

struct PluginSettings {
    revision: u64,
    descriptors: BTreeMap<String, SettingDescriptor>,
    overrides: BTreeMap<String, Value>,
}

/// In-memory revisioned settings registry with schema validation and secret redaction.
#[derive(Default)]
pub struct SettingsRegistry {
    plugins: BTreeMap<String, PluginSettings>,
}

fn validate_value(desc: &SettingDescriptor, val: &Value) -> Result<(), SettingsError> {
    let invalid = |reason: &str| SettingsError::InvalidValue {
        key: desc.key.clone(),
        reason: reason.to_owned(),
    };
    match &desc.field_type {
        SettingFieldType::String => {
            if !val.is_string() {
                return Err(invalid("expected string"));
            }
        }
        SettingFieldType::Boolean => {
            if !val.is_boolean() {
                return Err(invalid("expected boolean"));
            }
        }
        SettingFieldType::Integer { min, max } => {
            let n = val.as_i64().ok_or_else(|| invalid("expected integer"))?;
            if let Some(lo) = min {
                if n < *lo {
                    return Err(invalid("value below minimum"));
                }
            }
            if let Some(hi) = max {
                if n > *hi {
                    return Err(invalid("value above maximum"));
                }
            }
        }
        SettingFieldType::Enum { options } => {
            let s = val.as_str().ok_or_else(|| invalid("expected enum string"))?;
            if !options.iter().any(|o| o == s) {
                return Err(invalid("value not in allowed options"));
            }
        }
    }
    Ok(())
}

impl SettingsRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_plugin(&mut self, plugin_id: impl Into<String>, descriptors: Vec<SettingDescriptor>) {
        let mut map = BTreeMap::new();
        for d in descriptors {
            map.insert(d.key.clone(), d);
        }
        self.plugins.insert(
            plugin_id.into(),
            PluginSettings {
                revision: 1,
                descriptors: map,
                overrides: BTreeMap::new(),
            },
        );
    }

    /// Applies a validated patch using optimistic concurrency (`expected_revision`).
    pub fn apply_patch(
        &mut self,
        plugin_id: &str,
        expected_revision: u64,
        patch: BTreeMap<String, Value>,
    ) -> Result<u64, SettingsError> {
        let entry = self
            .plugins
            .get_mut(plugin_id)
            .ok_or_else(|| SettingsError::UnknownPlugin(plugin_id.to_owned()))?;
        if entry.revision != expected_revision {
            return Err(SettingsError::RevisionConflict {
                plugin_id: plugin_id.to_owned(),
                expected: expected_revision,
                current: entry.revision,
            });
        }
        for (k, v) in &patch {
            let desc = entry.descriptors.get(k).ok_or_else(|| SettingsError::UnknownKey {
                plugin_id: plugin_id.to_owned(),
                key: k.clone(),
            })?;
            validate_value(desc, v)?;
        }
        for (k, v) in patch {
            entry.overrides.insert(k, v);
        }
        entry.revision = entry.revision.saturating_add(1);
        Ok(entry.revision)
    }

    /// Projects one plugin's effective configuration with secret fields masked.
    pub fn project(&self, plugin_id: &str) -> Result<SettingsProjection, SettingsError> {
        let entry = self
            .plugins
            .get(plugin_id)
            .ok_or_else(|| SettingsError::UnknownPlugin(plugin_id.to_owned()))?;
        let mut values = BTreeMap::new();
        for (k, d) in &entry.descriptors {
            let effective = entry.overrides.get(k).unwrap_or(&d.default_value);
            if d.secret {
                values.insert(k.clone(), Value::String("[redacted]".to_owned()));
            } else {
                values.insert(k.clone(), effective.clone());
            }
        }
        Ok(SettingsProjection {
            plugin_id: plugin_id.to_owned(),
            revision: entry.revision,
            descriptors: entry.descriptors.values().cloned().collect(),
            values,
        })
    }

    #[must_use]
    pub fn list_projections(&self) -> Vec<SettingsProjection> {
        self.plugins
            .keys()
            .filter_map(|id| self.project(id).ok())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn settings_enforces_schema_optimistic_revision_and_redacts_secrets() {
        let mut reg = SettingsRegistry::new();
        reg.register_plugin(
            "core.llm",
            vec![
                SettingDescriptor {
                    key: "timeout_ms".into(),
                    label: "Timeout (ms)".into(),
                    field_type: SettingFieldType::Integer {
                        min: Some(1000),
                        max: Some(300_000),
                    },
                    default_value: json!(30_000),
                    secret: false,
                },
                SettingDescriptor {
                    key: "api_key".into(),
                    label: "API Key".into(),
                    field_type: SettingFieldType::String,
                    default_value: json!(""),
                    secret: true,
                },
            ],
        );

        let mut bad = BTreeMap::new();
        bad.insert("timeout_ms".into(), json!(10));
        assert!(matches!(
            reg.apply_patch("core.llm", 1, bad),
            Err(SettingsError::InvalidValue { .. })
        ));

        let mut good = BTreeMap::new();
        good.insert("timeout_ms".into(), json!(60_000));
        good.insert("api_key".into(), json!("secret-token"));
        let rev = reg.apply_patch("core.llm", 1, good).unwrap();
        assert_eq!(rev, 2);

        let proj = reg.project("core.llm").unwrap();
        assert_eq!(proj.values.get("timeout_ms"), Some(&json!(60_000)));
        assert_eq!(proj.values.get("api_key"), Some(&json!("[redacted]")));

        assert_eq!(
            reg.apply_patch("core.llm", 1, BTreeMap::new()),
            Err(SettingsError::RevisionConflict {
                plugin_id: "core.llm".into(),
                expected: 1,
                current: 2,
            })
        );
    }
}
