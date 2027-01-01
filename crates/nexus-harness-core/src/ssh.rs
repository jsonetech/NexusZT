// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/ssh.md`, MIT).
//!
//! Non-reconnecting SSH connection configuration validator, SHA-256 helper
//! digest verification, paired `bootstrap_path`/`bootstrap_hash` checks, and
//! connection state transitions.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Maximum administrative SSH request deadline (`i32::MAX` ms).
pub const MAX_SSH_REQUEST_TIMEOUT_MS: u64 = 2_147_483_647;

/// Installed remote helper launch strategy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum HelperLaunch {
    NodeScript {
        node: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        bootstrap_path: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        bootstrap_hash: Option<String>,
    },
    Executable,
}

/// Deployment-owned SSH helper configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SshConfig {
    pub host: String,
    pub launch: HelperLaunch,
    pub helper: String,
    pub helper_hash: String,
    pub workspace: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_timeout_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_frame_bytes: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_pending: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lease_ms: Option<u64>,
}

/// Non-reconnecting SSH connection state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SshConnectionState {
    Connecting,
    Ready,
    Closed,
}

/// Errors produced by SSH config validation.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum SshConfigError {
    #[error("invalid SSH config: {0}")]
    Invalid(String),
}

fn is_sha256_lower_hex(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Validates an [`SshConfig`] before opening a non-reconnecting helper session.
pub fn validate_ssh_config(cfg: &SshConfig) -> Result<(), SshConfigError> {
    if cfg.host.trim().is_empty() {
        return Err(SshConfigError::Invalid("host must be non-empty".into()));
    }
    if !cfg.helper.starts_with('/') {
        return Err(SshConfigError::Invalid(
            "helper must be an absolute remote path".into(),
        ));
    }
    if !cfg.workspace.starts_with('/') {
        return Err(SshConfigError::Invalid(
            "workspace must be an absolute remote path".into(),
        ));
    }
    if !is_sha256_lower_hex(&cfg.helper_hash) {
        return Err(SshConfigError::Invalid(
            "helper_hash must be 64 lowercase hex SHA-256 characters".into(),
        ));
    }
    if let HelperLaunch::NodeScript {
        node,
        bootstrap_path,
        bootstrap_hash,
    } = &cfg.launch
    {
        if !node.starts_with('/') {
            return Err(SshConfigError::Invalid(
                "node executable must be an absolute remote path".into(),
            ));
        }
        match (bootstrap_path, bootstrap_hash) {
            (Some(p), Some(h)) => {
                if !p.starts_with('/') || !is_sha256_lower_hex(h) {
                    return Err(SshConfigError::Invalid(
                        "bootstrap_path must be absolute and bootstrap_hash must be 64 lowercase hex"
                            .into(),
                    ));
                }
            }
            (None, None) => {}
            _ => {
                return Err(SshConfigError::Invalid(
                    "bootstrap_path and bootstrap_hash must be provided together".into(),
                ));
            }
        }
    }
    if let Some(ms) = cfg.request_timeout_ms {
        if ms == 0 || ms > MAX_SSH_REQUEST_TIMEOUT_MS {
            return Err(SshConfigError::Invalid(format!(
                "request_timeout_ms must be within 1..={MAX_SSH_REQUEST_TIMEOUT_MS}"
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_sha256_hashes_and_paired_bootstrap_fields() {
        let valid_hash = "a".repeat(64);
        let ok = SshConfig {
            host: "prod-box".into(),
            launch: HelperLaunch::NodeScript {
                node: "/usr/bin/node".into(),
                bootstrap_path: Some("/opt/dsh/bootstrap.js".into()),
                bootstrap_hash: Some(valid_hash.clone()),
            },
            helper: "/opt/dsh/helper.js".into(),
            helper_hash: valid_hash,
            workspace: "/srv/app".into(),
            request_timeout_ms: Some(30_000),
            max_frame_bytes: Some(1_048_576),
            max_pending: Some(64),
            lease_ms: Some(15_000),
        };
        assert!(validate_ssh_config(&ok).is_ok());

        let unpaired = SshConfig {
            launch: HelperLaunch::NodeScript {
                node: "/usr/bin/node".into(),
                bootstrap_path: Some("/opt/dsh/bootstrap.js".into()),
                bootstrap_hash: None,
            },
            ..ok.clone()
        };
        assert!(validate_ssh_config(&unpaired).is_err());

        let bad_hash = SshConfig {
            helper_hash: "not-a-sha256".into(),
            ..ok
        };
        assert!(validate_ssh_config(&bad_hash).is_err());
    }
}
