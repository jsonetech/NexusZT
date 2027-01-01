// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/computer-use.md`, MIT).
//!
//! Sole-provider computer-use registry, macOS/Windows system permission types,
//! saved application grants/revocations, and live `CuaSessionAppStatus` timing.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Active window threshold for `CuaSessionAppStatus::Running` (60 seconds).
pub const CUA_ACTIVE_WINDOW_MS: u64 = 60_000;

/// macOS/Windows system privilege requested by the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CuaSystemPermission {
    Accessibility,
    ScreenRecording,
}

/// Status of one live application operated by a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CuaSessionAppStatus {
    Running,
    Done,
    Inactive,
}

/// Errors produced by [`ComputerUseRegistry`].
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ComputerUseError {
    #[error("computer-use provider slot already occupied by '{0}'")]
    SlotOccupied(String),
}

/// Derives `CuaSessionAppStatus` per upstream timing rules.
#[must_use]
pub fn compute_session_app_status(
    has_active_handle: bool,
    session_running: bool,
    last_used_ms: u64,
    now_ms: u64,
) -> CuaSessionAppStatus {
    if !has_active_handle {
        return CuaSessionAppStatus::Inactive;
    }
    if session_running && now_ms.saturating_sub(last_used_ms) <= CUA_ACTIVE_WINDOW_MS {
        CuaSessionAppStatus::Running
    } else {
        CuaSessionAppStatus::Done
    }
}

/// Sole-provider computer-use registry plus saved application grant/denial state.
#[derive(Debug, Default)]
pub struct ComputerUseRegistry {
    provider: Option<String>,
    granted_apps: BTreeSet<String>,
    denied_apps: BTreeSet<String>,
}

impl ComputerUseRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, name: &str) -> Result<(), ComputerUseError> {
        if let Some(existing) = &self.provider {
            return Err(ComputerUseError::SlotOccupied(existing.clone()));
        }
        self.provider = Some(name.trim().to_owned());
        Ok(())
    }

    pub fn grant_app(&mut self, app_id: &str) {
        self.denied_apps.remove(app_id);
        self.granted_apps.insert(app_id.to_owned());
    }

    pub fn deny_app(&mut self, app_id: &str) {
        self.granted_apps.remove(app_id);
        self.denied_apps.insert(app_id.to_owned());
    }

    /// Removes saved always-allow consent so future sessions ask again.
    pub fn revoke(&mut self, app_id: &str) -> bool {
        self.granted_apps.remove(app_id)
    }

    /// Clears saved denial so future selections ask again without granting access.
    pub fn retry_approval(&mut self, app_id: &str) -> bool {
        self.denied_apps.remove(app_id)
    }

    #[must_use]
    pub fn is_granted(&self, app_id: &str) -> bool {
        self.granted_apps.contains(app_id)
    }

    #[must_use]
    pub fn is_denied(&self, app_id: &str) -> bool {
        self.denied_apps.contains(app_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_sole_slot_grants_and_60s_running_status() {
        let mut reg = ComputerUseRegistry::new();
        reg.register("cua-windows").unwrap();
        assert!(reg.register("cua-windows").is_err());

        reg.grant_app("notepad.exe");
        assert!(reg.is_granted("notepad.exe"));
        assert!(reg.revoke("notepad.exe"));
        assert!(!reg.is_granted("notepad.exe"));

        reg.deny_app("cmd.exe");
        assert!(reg.is_denied("cmd.exe"));
        assert!(reg.retry_approval("cmd.exe"));
        assert!(!reg.is_denied("cmd.exe"));
        assert!(!reg.is_granted("cmd.exe"));

        assert_eq!(
            compute_session_app_status(true, true, 1000, 30_000),
            CuaSessionAppStatus::Running
        );
        assert_eq!(
            compute_session_app_status(true, true, 1000, 70_000),
            CuaSessionAppStatus::Done
        );
        assert_eq!(
            compute_session_app_status(false, true, 1000, 1001),
            CuaSessionAppStatus::Inactive
        );
    }
}
