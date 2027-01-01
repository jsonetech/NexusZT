// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/extensions.md`, MIT).
//!
//! Session-owned dynamic plugin definitions with immutable versioned packages,
//! run-id fencing against stale reports/invocations, and plugin-wide approval
//! propagation for future package versions.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// Lifecycle state of one dynamic plugin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DynamicPluginState {
    Defined,
    Running,
    Stopped,
}

/// One immutable package version attached to a dynamic plugin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DynamicPackage {
    pub package_id: String,
    pub label: String,
    pub has_host_half: bool,
    pub has_client_half: bool,
}

/// Source-free summary of one dynamic plugin owned by a session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DynamicPluginRecord {
    pub plugin_id: String,
    pub owner_session_id: Uuid,
    pub state: DynamicPluginState,
    pub approved_future_versions: bool,
    pub active_package_id: Option<String>,
    pub active_run_id: Option<String>,
    pub packages: Vec<DynamicPackage>,
    pub last_failure: Option<String>,
}

/// Errors returned by [`DynamicPluginRegistry`].
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ExtensionError {
    #[error("plugin '{0}' not found")]
    PluginNotFound(String),
    #[error("package '{0}' not found")]
    PackageNotFound(String),
    #[error("session {0} does not own plugin '{1}'")]
    OwnershipDenied(Uuid, String),
    #[error("stale plugin run id '{0}'")]
    StaleRun(String),
}

/// Session-owned registry of versioned dynamic plugins and run-fenced lifecycle.
#[derive(Debug, Default)]
pub struct DynamicPluginRegistry {
    plugins: BTreeMap<String, DynamicPluginRecord>,
    seq: u64,
}

impl DynamicPluginRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn next_id(&mut self, prefix: &str) -> String {
        self.seq += 1;
        format!("{prefix}-{}", self.seq)
    }

    /// Defines a new plugin or appends an immutable package to an existing session-owned plugin.
    pub fn define(
        &mut self,
        owner_session_id: Uuid,
        plugin_id: Option<String>,
        label: impl Into<String>,
        has_host_half: bool,
        has_client_half: bool,
    ) -> Result<(String, String), ExtensionError> {
        let pkg_id = self.next_id("pkg");
        let pkg = DynamicPackage {
            package_id: pkg_id.clone(),
            label: label.into(),
            has_host_half,
            has_client_half,
        };
        if let Some(pid) = plugin_id {
            let rec = self
                .plugins
                .get_mut(&pid)
                .ok_or_else(|| ExtensionError::PluginNotFound(pid.clone()))?;
            if rec.owner_session_id != owner_session_id {
                return Err(ExtensionError::OwnershipDenied(owner_session_id, pid));
            }
            rec.packages.push(pkg);
            return Ok((pid, pkg_id));
        }
        let pid = self.next_id("dyn");
        self.plugins.insert(
            pid.clone(),
            DynamicPluginRecord {
                plugin_id: pid.clone(),
                owner_session_id,
                state: DynamicPluginState::Defined,
                approved_future_versions: false,
                active_package_id: None,
                active_run_id: None,
                packages: vec![pkg],
                last_failure: None,
            },
        );
        Ok((pid, pkg_id))
    }

    /// Activates an immutable package version and mints a fresh `plugin_run_id`.
    pub fn start(
        &mut self,
        owner_session_id: Uuid,
        plugin_id: &str,
        package_id: &str,
        approve_future_versions: bool,
    ) -> Result<String, ExtensionError> {
        let run_id = self.next_id("run");
        let rec = self
            .plugins
            .get_mut(plugin_id)
            .ok_or_else(|| ExtensionError::PluginNotFound(plugin_id.to_owned()))?;
        if rec.owner_session_id != owner_session_id {
            return Err(ExtensionError::OwnershipDenied(
                owner_session_id,
                plugin_id.to_owned(),
            ));
        }
        if !rec.packages.iter().any(|p| p.package_id == package_id) {
            return Err(ExtensionError::PackageNotFound(package_id.to_owned()));
        }
        if approve_future_versions {
            rec.approved_future_versions = true;
        }
        rec.state = DynamicPluginState::Running;
        rec.active_package_id = Some(package_id.to_owned());
        rec.active_run_id = Some(run_id.clone());
        rec.last_failure = None;
        Ok(run_id)
    }

    /// Stops the active run while retaining all immutable packages.
    pub fn stop(&mut self, owner_session_id: Uuid, plugin_id: &str) -> Result<bool, ExtensionError> {
        let rec = self
            .plugins
            .get_mut(plugin_id)
            .ok_or_else(|| ExtensionError::PluginNotFound(plugin_id.to_owned()))?;
        if rec.owner_session_id != owner_session_id {
            return Err(ExtensionError::OwnershipDenied(
                owner_session_id,
                plugin_id.to_owned(),
            ));
        }
        let was_running = rec.state == DynamicPluginState::Running;
        rec.state = DynamicPluginState::Stopped;
        rec.active_run_id = None;
        Ok(was_running)
    }

    /// Records a render/guard failure only if `plugin_run_id` matches the active run.
    pub fn report_failure(
        &mut self,
        owner_session_id: Uuid,
        plugin_id: &str,
        plugin_run_id: &str,
        message: impl Into<String>,
    ) -> Result<(), ExtensionError> {
        let rec = self
            .plugins
            .get_mut(plugin_id)
            .ok_or_else(|| ExtensionError::PluginNotFound(plugin_id.to_owned()))?;
        if rec.owner_session_id != owner_session_id {
            return Err(ExtensionError::OwnershipDenied(
                owner_session_id,
                plugin_id.to_owned(),
            ));
        }
        if rec.active_run_id.as_deref() != Some(plugin_run_id) {
            return Err(ExtensionError::StaleRun(plugin_run_id.to_owned()));
        }
        rec.last_failure = Some(message.into());
        Ok(())
    }

    /// Lists source-free plugin summaries across all sessions.
    #[must_use]
    pub fn inventory(&self) -> Vec<DynamicPluginRecord> {
        self.plugins.values().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fences_ownership_and_rejects_stale_run_reports() {
        let owner = Uuid::from_u128(1);
        let intruder = Uuid::from_u128(2);
        let mut reg = DynamicPluginRegistry::new();
        let (pid, pkg1) = reg.define(owner, None, "v1", true, true).unwrap();
        let run1 = reg.start(owner, &pid, &pkg1, true).unwrap();

        assert!(matches!(
            reg.stop(intruder, &pid),
            Err(ExtensionError::OwnershipDenied(_, _))
        ));
        let (_, pkg2) = reg.define(owner, Some(pid.clone()), "v2", true, false).unwrap();
        let run2 = reg.start(owner, &pid, &pkg2, false).unwrap();
        assert_eq!(
            reg.report_failure(owner, &pid, &run1, "old crash"),
            Err(ExtensionError::StaleRun(run1))
        );
        assert!(reg.report_failure(owner, &pid, &run2, "live crash").is_ok());
        assert!(reg.inventory()[0].approved_future_versions);
        assert!(reg.stop(owner, &pid).unwrap());
    }
}
