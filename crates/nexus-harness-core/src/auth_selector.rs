// SPDX-License-Identifier: Apache-2.0
//! Clean-room pure-Rust provider credential selector inspired by
//! `deepseek-ai/deepseek-harness` (`packages/account/deepseek-auth`, MIT).
//!
//! Orders registered credential sources (`ApiKey` vs `AccountGrant`) bound to
//! a target deployment without storing or returning raw secrets.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Kind of upstream authentication source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthSourceKind {
    ApiKey,
    AccountGrant,
}

/// Non-secret metadata describing one candidate credential source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthSource {
    pub id: String,
    pub deployment: String,
    pub kind: AuthSourceKind,
    pub priority: u32,
    pub enabled: bool,
    pub credential_handle: String,
}

/// Errors produced by [`AuthSelector::choose`].
#[derive(Debug, Error, PartialEq, Eq)]
pub enum AuthSelectError {
    #[error("no enabled credential source matches deployment '{0}'")]
    NoMatchingSource(String),
}

/// Selects the highest-priority enabled credential source for a deployment.
#[derive(Debug, Clone, Default)]
pub struct AuthSelector {
    sources: Vec<AuthSource>,
}

impl AuthSelector {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, source: AuthSource) {
        if let Some(existing) = self.sources.iter_mut().find(|s| s.id == source.id) {
            *existing = source;
        } else {
            self.sources.push(source);
        }
    }

    /// Selects the highest-priority enabled source for `deployment`
    /// (lower numeric `priority` wins; ties break deterministically by `id`).
    pub fn choose(&self, deployment: &str) -> Result<&AuthSource, AuthSelectError> {
        self.sources
            .iter()
            .filter(|s| s.enabled && s.deployment == deployment)
            .min_by(|a, b| a.priority.cmp(&b.priority).then_with(|| a.id.cmp(&b.id)))
            .ok_or_else(|| AuthSelectError::NoMatchingSource(deployment.to_owned()))
    }

    #[must_use]
    pub fn list(&self) -> &[AuthSource] {
        &self.sources
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auth_selector_picks_highest_priority_enabled_source_for_deployment() {
        let mut sel = AuthSelector::new();
        sel.register(AuthSource {
            id: "grant-1".into(),
            deployment: "nvidia-nim".into(),
            kind: AuthSourceKind::AccountGrant,
            priority: 20,
            enabled: true,
            credential_handle: "acct.nvidia".into(),
        });
        sel.register(AuthSource {
            id: "key-1".into(),
            deployment: "nvidia-nim".into(),
            kind: AuthSourceKind::ApiKey,
            priority: 10,
            enabled: true,
            credential_handle: "env.NVIDIA_API_KEY".into(),
        });
        sel.register(AuthSource {
            id: "key-disabled".into(),
            deployment: "nvidia-nim".into(),
            kind: AuthSourceKind::ApiKey,
            priority: 1,
            enabled: false,
            credential_handle: "env.DISABLED".into(),
        });

        assert_eq!(sel.choose("nvidia-nim").unwrap().id, "key-1");
        assert_eq!(
            sel.choose("other"),
            Err(AuthSelectError::NoMatchingSource("other".into()))
        );
    }
}
