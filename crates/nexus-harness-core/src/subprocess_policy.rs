// SPDX-License-Identifier: Apache-2.0
//! Clean-room pure-Rust subprocess execution policy inspired by
//! `deepseek-ai/deepseek-harness` (`packages/subprocess`, MIT).
//!
//! Pure policy/contract only: OS process/PTY execution lives exclusively in
//! `nx-platform` (enforced by `xtask arch`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Policy governing scrubbed environments, allowed executables, and caps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubprocessPolicy {
    pub allowed_env_keys: Vec<String>,
    pub max_output_bytes: usize,
    pub default_timeout_ms: u64,
    pub max_timeout_ms: u64,
}

impl Default for SubprocessPolicy {
    fn default() -> Self {
        Self {
            allowed_env_keys: vec![
                "PATH".into(),
                "HOME".into(),
                "USER".into(),
                "LANG".into(),
                "LC_ALL".into(),
                "TEMP".into(),
                "TMP".into(),
            ],
            max_output_bytes: 64 * 1024,
            default_timeout_ms: 30_000,
            max_timeout_ms: 120_000,
        }
    }
}

/// Validated spawn specification produced by [`SubprocessPolicy::validate`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScrubbedSpawnSpec {
    pub program: String,
    pub args: Vec<String>,
    pub env: BTreeMap<String, String>,
    pub timeout_ms: u64,
    pub max_output_bytes: usize,
}

/// Errors produced when a spawn request fails policy validation.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum SubprocessPolicyError {
    #[error("program name must not be empty")]
    EmptyProgram,
    #[error("program or argument contains a null byte")]
    NullByte,
    #[error("program '{0}' is not allowlisted")]
    ProgramNotAllowed(String),
}

impl SubprocessPolicy {
    /// Scrubs `raw_env` down to `allowed_env_keys` and validates `program`/`args`.
    pub fn validate(
        &self,
        program: &str,
        args: &[String],
        raw_env: &BTreeMap<String, String>,
        requested_timeout_ms: Option<u64>,
        allowlist: Option<&[&str]>,
    ) -> Result<ScrubbedSpawnSpec, SubprocessPolicyError> {
        let prog = program.trim();
        if prog.is_empty() {
            return Err(SubprocessPolicyError::EmptyProgram);
        }
        if prog.contains('\0') || args.iter().any(|a| a.contains('\0')) {
            return Err(SubprocessPolicyError::NullByte);
        }
        if let Some(allowed) = allowlist {
            if !allowed.contains(&prog) {
                return Err(SubprocessPolicyError::ProgramNotAllowed(prog.to_owned()));
            }
        }
        let mut env = BTreeMap::new();
        for key in &self.allowed_env_keys {
            if let Some(val) = raw_env.get(key) {
                env.insert(key.clone(), val.clone());
            }
        }
        let raw_timeout = requested_timeout_ms.unwrap_or(self.default_timeout_ms);
        let timeout_ms = if raw_timeout == 0 {
            self.default_timeout_ms.min(self.max_timeout_ms)
        } else {
            raw_timeout.min(self.max_timeout_ms)
        };
        Ok(ScrubbedSpawnSpec {
            program: prog.to_owned(),
            args: args.to_vec(),
            env,
            timeout_ms,
            max_output_bytes: self.max_output_bytes,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subprocess_policy_scrubs_secrets_and_enforces_allowlist() {
        let policy = SubprocessPolicy::default();
        let mut raw_env = BTreeMap::new();
        raw_env.insert("PATH".into(), "/usr/bin".into());
        raw_env.insert("NVIDIA_API_KEY".into(), "secret".into());

        let spec = policy
            .validate(
                "nuclei",
                &["-version".into()],
                &raw_env,
                Some(999_999),
                Some(&["nuclei", "httpx"]),
            )
            .unwrap();
        assert!(spec.env.contains_key("PATH"));
        assert!(!spec.env.contains_key("NVIDIA_API_KEY"));
        assert_eq!(spec.timeout_ms, policy.max_timeout_ms);

        assert_eq!(
            policy.validate("sh", &[], &raw_env, None, Some(&["nuclei"])),
            Err(SubprocessPolicyError::ProgramNotAllowed("sh".into()))
        );
    }
}
