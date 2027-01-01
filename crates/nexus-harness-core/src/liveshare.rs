// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/liveshare.md`, MIT).
//!
//! `ViewerSessionMode` (`view` | `write`, rejecting withdrawn `fork-readonly`),
//! fork tool ceilings, idempotent fork-operation ledger, and Relay HTTP status
//! authority classification.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Tools permitted inside a `view`-tier share or read-only fork ceiling.
pub const READ_ONLY_FORK_CEILING: &[&str] = &[
    "read",
    "read_image",
    "glob",
    "grep",
    "present",
    "todo_write",
    "skill",
    "web_search",
    "web_fetch",
    "run_code",
];

/// Extra bounded mutation tools added by `write`-tier shares.
pub const WRITE_EXTRA_TOOLS: &[&str] = &["edit", "write"];

/// Share viewer access tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ViewerSessionMode {
    View,
    Write,
}

/// Authority action derived from a Relay HTTP status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RelayAuthorityAction {
    Accept,
    WithdrawShare,
    PauseAdmission,
    HoldAndRefuseIngress,
}

/// Errors returned by LiveShare validation and fork reservation.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum LiveshareError {
    #[error("rejected withdrawn or unknown share mode '{0}'")]
    InvalidMode(String),
    #[error("FORK_CONFLICT: operation '{0}' already bound to a different boundary")]
    ForkBoundaryConflict(String),
}

/// Parses a persisted share mode, strictly rejecting withdrawn `fork-readonly`.
pub fn parse_viewer_mode(raw: &str) -> Result<ViewerSessionMode, LiveshareError> {
    match raw.trim() {
        "view" => Ok(ViewerSessionMode::View),
        "write" => Ok(ViewerSessionMode::Write),
        other => Err(LiveshareError::InvalidMode(other.to_owned())),
    }
}

/// Returns whether `tool_name` is admitted under `mode`.
#[must_use]
pub fn is_tool_allowed_for_viewer(mode: ViewerSessionMode, tool_name: &str) -> bool {
    if READ_ONLY_FORK_CEILING.contains(&tool_name) {
        return true;
    }
    mode == ViewerSessionMode::Write && WRITE_EXTRA_TOOLS.contains(&tool_name)
}

/// Classifies a Relay authority HTTP status per upstream rules:
/// - `200..=299` -> accept
/// - `404` / `410` -> withdraw share
/// - `401` / `403` -> pause admission without withdrawing
/// - anything else -> keep held statement and refuse ingress until recovery
#[must_use]
pub fn classify_relay_status(status: u16) -> RelayAuthorityAction {
    match status {
        200..=299 => RelayAuthorityAction::Accept,
        404 | 410 => RelayAuthorityAction::WithdrawShare,
        401 | 403 => RelayAuthorityAction::PauseAdmission,
        _ => RelayAuthorityAction::HoldAndRefuseIngress,
    }
}

/// Idempotent fork-operation ledger binding `(viewer, share, source, op_id)` to `(boundary, child_id)`.
#[derive(Debug, Default)]
pub struct ForkOperationLedger {
    ops: BTreeMap<String, (String, String)>,
}

impl ForkOperationLedger {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reserve_or_replay(
        &mut self,
        identity_key: &str,
        boundary: &str,
        child_session_id: &str,
    ) -> Result<String, LiveshareError> {
        if let Some((saved_boundary, saved_child)) = self.ops.get(identity_key) {
            if saved_boundary != boundary {
                return Err(LiveshareError::ForkBoundaryConflict(identity_key.to_owned()));
            }
            return Ok(saved_child.clone());
        }
        self.ops.insert(
            identity_key.to_owned(),
            (boundary.to_owned(), child_session_id.to_owned()),
        );
        Ok(child_session_id.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_mode_ceilings_relay_statuses_and_fork_idempotency() {
        assert!(parse_viewer_mode("fork-readonly").is_err());
        assert!(is_tool_allowed_for_viewer(ViewerSessionMode::View, "read"));
        assert!(!is_tool_allowed_for_viewer(ViewerSessionMode::View, "edit"));
        assert!(!is_tool_allowed_for_viewer(ViewerSessionMode::Write, "bash"));
        assert!(is_tool_allowed_for_viewer(ViewerSessionMode::Write, "edit"));

        assert_eq!(classify_relay_status(404), RelayAuthorityAction::WithdrawShare);
        assert_eq!(classify_relay_status(410), RelayAuthorityAction::WithdrawShare);
        assert_eq!(classify_relay_status(401), RelayAuthorityAction::PauseAdmission);
        assert_eq!(classify_relay_status(503), RelayAuthorityAction::HoldAndRefuseIngress);

        let mut ledger = ForkOperationLedger::new();
        assert_eq!(ledger.reserve_or_replay("k1", "turn:1", "c-1").unwrap(), "c-1");
        assert_eq!(ledger.reserve_or_replay("k1", "turn:1", "c-2").unwrap(), "c-1");
        assert!(matches!(
            ledger.reserve_or_replay("k1", "turn:2", "c-3"),
            Err(LiveshareError::ForkBoundaryConflict(_))
        ));
    }
}
