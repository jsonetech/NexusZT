// SPDX-License-Identifier: Apache-2.0
//! Clean-room pure-Rust credential handle registry inspired by
//! `deepseek-ai/deepseek-harness` (`packages/credentials`, MIT).
//!
//! Stores **opaque metadata references and redacted SHA-256 fingerprints only**;
//! plaintext secrets are never kept in logs, projections, or JSON snapshots.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

/// Trust scope limiting where a credential handle may be bound.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CredentialScope {
    Gateway,
    ModelProvider,
    ToolSandbox,
}

/// Non-secret metadata handle referencing an externally stored credential.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialRef {
    pub handle: String,
    pub scope: CredentialScope,
    pub source_env: String,
    pub fingerprint_sha256: String,
    pub rotated_at_ms: u64,
}

/// Errors produced by [`CredentialRegistry`] operations.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum CredentialError {
    #[error("credential handle and source_env must not be empty")]
    EmptyField,
    #[error("credential handle '{0}' not found")]
    NotFound(String),
    #[error("scope mismatch for credential '{handle}'")]
    ScopeMismatch { handle: String },
}

/// Metadata-only credential handle registry with scope enforcement.
#[derive(Debug, Clone, Default)]
pub struct CredentialRegistry {
    refs: BTreeMap<String, CredentialRef>,
}

fn short_fingerprint(value: &str) -> String {
    let digest = Sha256::digest(value.as_bytes());
    let mut out = String::with_capacity(16);
    for b in &digest[..8] {
        let _ = write!(out, "{b:02x}");
    }
    out
}

impl CredentialRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers or rotates a credential handle using only a short SHA-256
    /// fingerprint of `secret_material` (the plaintext is immediately dropped).
    pub fn register_ref(
        &mut self,
        handle: impl Into<String>,
        scope: CredentialScope,
        source_env: impl Into<String>,
        secret_material: &str,
        rotated_at_ms: u64,
    ) -> Result<&CredentialRef, CredentialError> {
        let handle = handle.into();
        let source_env = source_env.into();
        if handle.trim().is_empty() || source_env.trim().is_empty() {
            return Err(CredentialError::EmptyField);
        }
        let rec = CredentialRef {
            handle: handle.clone(),
            scope,
            source_env,
            fingerprint_sha256: short_fingerprint(secret_material),
            rotated_at_ms,
        };
        self.refs.insert(handle.clone(), rec);
        Ok(&self.refs[&handle])
    }

    pub fn require_scope(
        &self,
        handle: &str,
        expected: CredentialScope,
    ) -> Result<&CredentialRef, CredentialError> {
        let rec = self
            .refs
            .get(handle)
            .ok_or_else(|| CredentialError::NotFound(handle.to_owned()))?;
        if rec.scope != expected {
            return Err(CredentialError::ScopeMismatch {
                handle: handle.to_owned(),
            });
        }
        Ok(rec)
    }

    pub fn list(&self) -> Vec<&CredentialRef> {
        self.refs.values().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credential_registry_never_exposes_plaintext_and_enforces_scope() {
        let mut reg = CredentialRegistry::new();
        let secret = "sk-super-secret-value-12345";
        let meta = reg
            .register_ref(
                "nvidia.primary",
                CredentialScope::ModelProvider,
                "NVIDIA_API_KEY",
                secret,
                1000,
            )
            .unwrap();
        let json = serde_json::to_string(meta).unwrap();
        assert!(!json.contains(secret));
        assert_eq!(meta.fingerprint_sha256.len(), 16);
        assert!(reg
            .require_scope("nvidia.primary", CredentialScope::ModelProvider)
            .is_ok());
        assert_eq!(
            reg.require_scope("nvidia.primary", CredentialScope::ToolSandbox),
            Err(CredentialError::ScopeMismatch {
                handle: "nvidia.primary".into()
            })
        );
    }
}
