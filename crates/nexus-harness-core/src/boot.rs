// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/boot.md`, MIT).
//!
//! Profile plugin/bundle management records, exact version-exemption keys,
//! market query validation (`limit <= 100`), and profile reconciliation types.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Maximum entries allowed per plugin-market query page.
pub const MAX_MARKET_QUERY_LIMIT: usize = 100;

/// Application status of a persisted profile change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ChangeApplication {
    Applied,
    RestartRequired,
    Overridden,
    Failed,
}

/// Availability of a bundle package on disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BundleAvailability {
    Installation,
    Profile,
    Missing,
}

/// Update method supported by a bundle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BundleUpdateMethod {
    Registry,
    Git,
}

/// Result of a profile mutation; `changed` is independent of `application`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeResult {
    pub changed: bool,
    pub application: ChangeApplication,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default)]
    pub timed_out: bool,
}

/// Validated plugin-market query parameters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarketQuery {
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub labels: Vec<String>,
    #[serde(default)]
    pub offset: usize,
    pub limit: usize,
    #[serde(default)]
    pub refresh: bool,
}

/// Reason a changed module waits for process restart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PendingModuleReason {
    HostModule,
    UnmanagedPlugin,
    ModuleComparison,
}

/// One changed module whose previous code keeps running until restart.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingModule {
    pub url: String,
    pub reason: PendingModuleReason,
}

/// Profile-wide restart reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProfileRestartReason {
    ModuleComparison,
    PackageMoved,
}

/// Outcome of reconciling profile patches into a running loader tree.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileReconciliation {
    #[serde(default)]
    pub warnings: Vec<String>,
    #[serde(default)]
    pub pending: Vec<PendingModule>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restart_reason: Option<ProfileRestartReason>,
}

/// Errors produced by profile-management validation.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum BootError {
    #[error("plugin-market/invalid-query: limit must be within 1..={MAX_MARKET_QUERY_LIMIT}")]
    InvalidMarketLimit,
    #[error("invalid version exemption key '{0}': expected exact <name>@<version>")]
    InvalidExemptionKey(String),
    #[error("granting a version exemption requires accept_risk=true")]
    RiskAcceptanceRequired,
}

/// Validates a plugin-market query page size.
pub fn validate_market_query(query: &MarketQuery) -> Result<(), BootError> {
    if query.limit == 0 || query.limit > MAX_MARKET_QUERY_LIMIT {
        return Err(BootError::InvalidMarketLimit);
    }
    Ok(())
}

/// Validates exact `<package>@<version>` format (supporting scoped `@scope/name@version`).
pub fn validate_exemption_key(key: &str) -> Result<(), BootError> {
    let trimmed = key.trim();
    let Some(at_pos) = trimmed.rfind('@') else {
        return Err(BootError::InvalidExemptionKey(key.to_owned()));
    };
    let pkg = &trimmed[..at_pos];
    let ver = &trimmed[at_pos + 1..];
    if pkg.is_empty() || ver.is_empty() || ver.contains('/') || ver.contains(' ') {
        return Err(BootError::InvalidExemptionKey(key.to_owned()));
    }
    Ok(())
}

/// Profile-scoped version exemption store.
#[derive(Debug, Default)]
pub struct VersionExemptionStore {
    exemptions: BTreeMap<String, Vec<String>>,
}

impl VersionExemptionStore {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Grants or revokes one exact `(package@version, runtime_version)` exemption.
    pub fn set(
        &mut self,
        package_version: &str,
        runtime_version: &str,
        enabled: bool,
        accept_risk: bool,
    ) -> Result<ChangeResult, BootError> {
        validate_exemption_key(package_version)?;
        let rt = runtime_version.trim();
        if rt.is_empty() {
            return Err(BootError::InvalidExemptionKey(runtime_version.to_owned()));
        }
        if enabled && !accept_risk {
            return Err(BootError::RiskAcceptanceRequired);
        }
        let changed = if enabled {
            let list = self
                .exemptions
                .entry(package_version.trim().to_owned())
                .or_default();
            if list.iter().any(|v| v == rt) {
                false
            } else {
                list.push(rt.to_owned());
                true
            }
        } else if let Some(list) = self.exemptions.get_mut(package_version.trim()) {
            let before = list.len();
            list.retain(|v| v != rt);
            let removed = list.len() != before;
            if list.is_empty() {
                self.exemptions.remove(package_version.trim());
            }
            removed
        } else {
            false
        };
        Ok(ChangeResult {
            changed,
            application: ChangeApplication::Applied,
            error: None,
            timed_out: false,
        })
    }

    #[must_use]
    pub fn list(&self) -> &BTreeMap<String, Vec<String>> {
        &self.exemptions
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_market_query_and_scoped_version_exemptions() {
        let bad = MarketQuery {
            text: None,
            category: None,
            labels: vec![],
            offset: 0,
            limit: 101,
            refresh: false,
        };
        assert_eq!(validate_market_query(&bad), Err(BootError::InvalidMarketLimit));

        let mut store = VersionExemptionStore::new();
        assert_eq!(
            store.set("@scope/pkg@1.2.3", "0.9.0", true, false),
            Err(BootError::RiskAcceptanceRequired)
        );
        assert!(store.set("pkg-no-ver", "0.9.0", true, true).is_err());

        let r1 = store.set("@scope/pkg@1.2.3", "0.9.0", true, true).unwrap();
        assert!(r1.changed);
        let r2 = store.set("@scope/pkg@1.2.3", "0.9.0", true, true).unwrap();
        assert!(!r2.changed);
        let r3 = store.set("@scope/pkg@1.2.3", "0.9.0", false, false).unwrap();
        assert!(r3.changed);
        assert!(store.list().is_empty());
    }
}
