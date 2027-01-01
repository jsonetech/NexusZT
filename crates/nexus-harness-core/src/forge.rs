// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/forge.md`, MIT).
//!
//! Forge repository/change-request identity, case-insensitive canonical keys,
//! exclusive host reservation across registered forge families, and readiness.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// What a forge family calls a change request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ChangeRequestNoun {
    PullRequest,
    MergeRequest,
}

/// Lifecycle state of a change request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChangeRequestState {
    Open,
    Closed,
    Merged,
}

/// Requested state transition on a change request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChangeRequestStateChange {
    Ready,
    Draft,
    Close,
    Reopen,
}

/// One repository on a code host.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ForgeRepository {
    pub forge: String,
    pub host: String,
    pub owner: String,
    pub name: String,
}

/// One change request reference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeRequestRef {
    pub repository: ForgeRepository,
    pub number: u64,
}

/// Provider readiness state for one host.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ForgeReadinessState {
    Ready,
    Unauthenticated,
    ToolMissing,
    Unavailable,
}

/// Registration metadata describing one forge provider family and its exclusive hosts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ForgeProviderDesc {
    pub forge: String,
    pub label: String,
    pub change_request_noun: ChangeRequestNoun,
    pub hosts: Vec<String>,
}

/// Errors carrying the upstream `FORGE_*` codes.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ForgeError {
    #[error("FORGE_INVALID_ARGUMENT: {0}")]
    InvalidArgument(String),
    #[error("FORGE_PROVIDER_UNAVAILABLE: no provider for forge '{0}'")]
    ProviderUnavailable(String),
    #[error("host '{host}' is already claimed by forge '{owner}'")]
    HostConflict { host: String, owner: String },
}

/// Builds the canonical case-insensitive key for a [`ChangeRequestRef`].
#[must_use]
pub fn change_request_key(cr: &ChangeRequestRef) -> String {
    format!(
        "{}:{}/{}/{}#{}",
        cr.repository.forge.to_lowercase(),
        cr.repository.host.to_lowercase(),
        cr.repository.owner.to_lowercase(),
        cr.repository.name.to_lowercase(),
        cr.number
    )
}

/// Registry enforcing exclusive lowercase host ownership per forge family.
#[derive(Debug, Default)]
pub struct ForgeRegistry {
    providers: BTreeMap<String, ForgeProviderDesc>,
    host_owner: BTreeMap<String, String>,
}

impl ForgeRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, mut desc: ForgeProviderDesc) -> Result<(), ForgeError> {
        let forge = desc.forge.trim().to_lowercase();
        if forge.is_empty() || desc.hosts.is_empty() {
            return Err(ForgeError::InvalidArgument(
                "forge name and hosts must be non-empty".into(),
            ));
        }
        let norm_hosts: Vec<String> = desc
            .hosts
            .iter()
            .map(|h| h.trim().to_lowercase())
            .filter(|h| !h.is_empty())
            .collect();
        for host in &norm_hosts {
            if let Some(existing) = self.host_owner.get(host) {
                if existing != &forge {
                    return Err(ForgeError::HostConflict {
                        host: host.clone(),
                        owner: existing.clone(),
                    });
                }
            }
        }
        if let Some(prev) = self.providers.remove(&forge) {
            for h in prev.hosts {
                self.host_owner.remove(&h);
            }
        }
        for host in &norm_hosts {
            self.host_owner.insert(host.clone(), forge.clone());
        }
        desc.forge = forge.clone();
        desc.hosts = norm_hosts;
        self.providers.insert(forge, desc);
        Ok(())
    }

    pub fn describe(&self, forge: &str) -> Result<&ForgeProviderDesc, ForgeError> {
        let key = forge.trim().to_lowercase();
        self.providers
            .get(&key)
            .ok_or(ForgeError::ProviderUnavailable(key))
    }

    #[must_use]
    pub fn provider_for_host(&self, host: &str) -> Option<&ForgeProviderDesc> {
        let key = host.trim().to_lowercase();
        self.host_owner
            .get(&key)
            .and_then(|f| self.providers.get(f))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn change_request_key_is_case_insensitive_and_hosts_are_exclusive() {
        let a = ChangeRequestRef {
            repository: ForgeRepository {
                forge: "GitHub".into(),
                host: "GitHub.COM".into(),
                owner: "Acme".into(),
                name: "Repo".into(),
            },
            number: 42,
        };
        let b = ChangeRequestRef {
            repository: ForgeRepository {
                forge: "github".into(),
                host: "github.com".into(),
                owner: "acme".into(),
                name: "repo".into(),
            },
            number: 42,
        };
        assert_eq!(change_request_key(&a), change_request_key(&b));

        let mut reg = ForgeRegistry::new();
        reg.register(ForgeProviderDesc {
            forge: "github".into(),
            label: "GitHub".into(),
            change_request_noun: ChangeRequestNoun::PullRequest,
            hosts: vec!["github.com".into()],
        })
        .unwrap();
        assert!(matches!(
            reg.register(ForgeProviderDesc {
                forge: "gitlab".into(),
                label: "GitLab".into(),
                change_request_noun: ChangeRequestNoun::MergeRequest,
                hosts: vec!["GITHUB.COM".into()],
            }),
            Err(ForgeError::HostConflict { .. })
        ));
        assert_eq!(
            reg.provider_for_host("github.com").unwrap().forge,
            "github"
        );
    }
}
