// SPDX-License-Identifier: Apache-2.0

//! Clean-room sandbox execution profile validator for NexusZT ARTEX.
//!
//! All sandbox profiles are pure data validated fail-closed before a runtime
//! provider (delegated through `nx-platform`) launches an isolated process.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SandboxError {
    #[error("invalid memory limit: {0}")]
    InvalidMemoryLimit(u64),
    #[error("invalid timeout seconds: {0}")]
    InvalidTimeout(u64),
    #[error("network egress forbidden by profile")]
    NetworkForbidden,
    #[error("read-only rootfs is mandatory")]
    WritableRootfsForbidden,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SandboxProfile {
    pub read_only_rootfs: bool,
    pub allow_network: bool,
    pub memory_limit_bytes: u64,
    pub timeout_secs: u64,
    pub drop_all_capabilities: bool,
}

impl Default for SandboxProfile {
    fn default() -> Self {
        Self {
            read_only_rootfs: true,
            allow_network: false,
            memory_limit_bytes: 512 * 1024 * 1024,
            timeout_secs: 60,
            drop_all_capabilities: true,
        }
    }
}

impl SandboxProfile {
    pub fn validate(&self) -> Result<(), SandboxError> {
        if !self.read_only_rootfs {
            return Err(SandboxError::WritableRootfsForbidden);
        }
        if self.memory_limit_bytes == 0 || self.memory_limit_bytes > 16 * 1024 * 1024 * 1024 {
            return Err(SandboxError::InvalidMemoryLimit(self.memory_limit_bytes));
        }
        if self.timeout_secs == 0 || self.timeout_secs > 3600 {
            return Err(SandboxError::InvalidTimeout(self.timeout_secs));
        }
        Ok(())
    }

    pub fn require_offline(&self) -> Result<(), SandboxError> {
        self.validate()?;
        if self.allow_network {
            return Err(SandboxError::NetworkForbidden);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_sandbox_profile_is_strict_and_valid() {
        let p = SandboxProfile::default();
        assert!(p.require_offline().is_ok());
        assert!(p.drop_all_capabilities);
    }

    #[test]
    fn writable_rootfs_and_network_are_rejected() {
        let writable = SandboxProfile {
            read_only_rootfs: false,
            ..SandboxProfile::default()
        };
        assert_eq!(
            writable.validate(),
            Err(SandboxError::WritableRootfsForbidden)
        );
        let net = SandboxProfile {
            allow_network: true,
            ..SandboxProfile::default()
        };
        assert_eq!(net.require_offline(), Err(SandboxError::NetworkForbidden));
    }
}
