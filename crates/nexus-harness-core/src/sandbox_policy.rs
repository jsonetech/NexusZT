// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`packages/sandbox/sandbox`, MIT).
//!
//! Pure file-effect policy and structured stderr classifier; OS confinement
//! backends stay in `nx-platform` / `nexus-artex-sandbox`.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// File-effect confinement mode for subprocesses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SandboxMode {
    ReadOnly,
    WorkspaceWrite,
    DangerFullAccess,
}

/// Reported completeness of host sandbox enforcement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SandboxEnforcement {
    Full,
    Partial,
}

/// Complete resolved file-effect policy for one capability invocation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SandboxExecutionPolicy {
    pub mode: SandboxMode,
    pub workspace_root: String,
    #[serde(default)]
    pub additional_writable_roots: Vec<String>,
    #[serde(default)]
    pub session_id: Option<Uuid>,
}

impl SandboxExecutionPolicy {
    /// Only `ReadOnly` and `WorkspaceWrite` enter sandbox confinement;
    /// `DangerFullAccess` explicitly bypasses confinement.
    #[must_use]
    pub fn is_confined(&self) -> bool {
        !matches!(self.mode, SandboxMode::DangerFullAccess)
    }

    /// Returns writable roots effective under the current mode.
    #[must_use]
    pub fn effective_writable_roots(&self) -> Vec<&str> {
        if self.mode != SandboxMode::WorkspaceWrite {
            return Vec::new();
        }
        let mut out = vec![self.workspace_root.as_str()];
        for extra in &self.additional_writable_roots {
            out.push(extra.as_str());
        }
        out
    }
}

/// Structured evidence identifying a sandbox runner failing before executing
/// the wrapped command (exit code alone never proves runner failure).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunnerFailureRule {
    #[serde(default)]
    pub allowed_exit_codes: Option<Vec<i32>>,
    pub fatal_signatures: Vec<String>,
    #[serde(default)]
    pub informational_lines: Vec<String>,
}

/// Orthogonal classification of a confined subprocess outcome.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SandboxOutcomeClass {
    Succeeded,
    RunnerFailure { matched_line: String },
    SandboxDenied { matched_signature: String },
    CommandFailed { exit_code: i32 },
}

/// Classifies stderr strictly following the documented rule order:
/// 1. `exit_code == 0` -> [`SandboxOutcomeClass::Succeeded`].
/// 2. Check `runner_failure_rules` first (removing `informational_lines` by
///    case-insensitive exact full-line match, gating on `allowed_exit_codes`).
/// 3. Only if no runner failure matches, check backend-specific `denial_signatures`.
/// 4. Otherwise [`SandboxOutcomeClass::CommandFailed`].
#[must_use]
pub fn classify_sandbox_stderr(
    exit_code: i32,
    stderr: &str,
    runner_failure_rules: &[RunnerFailureRule],
    denial_signatures: &[String],
) -> SandboxOutcomeClass {
    if exit_code == 0 {
        return SandboxOutcomeClass::Succeeded;
    }

    let lines: Vec<&str> = stderr.lines().collect();
    for rule in runner_failure_rules {
        if let Some(ref allowed) = rule.allowed_exit_codes {
            if !allowed.contains(&exit_code) {
                continue;
            }
        }
        let filtered = lines.iter().copied().filter(|line| {
            let trimmed = line.trim();
            !rule
                .informational_lines
                .iter()
                .any(|info| trimmed.eq_ignore_ascii_case(info.trim()))
        });
        for line in filtered {
            let lower = line.to_lowercase();
            if rule
                .fatal_signatures
                .iter()
                .any(|sig| !sig.is_empty() && lower.contains(&sig.to_lowercase()))
            {
                return SandboxOutcomeClass::RunnerFailure {
                    matched_line: line.to_owned(),
                };
            }
        }
    }

    let stderr_lower = stderr.to_lowercase();
    for sig in denial_signatures {
        if !sig.is_empty() && stderr_lower.contains(&sig.to_lowercase()) {
            return SandboxOutcomeClass::SandboxDenied {
                matched_signature: sig.clone(),
            };
        }
    }

    SandboxOutcomeClass::CommandFailed { exit_code }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sandbox_classifies_runner_failure_before_denial_and_ignores_info_lines() {
        let rules = vec![RunnerFailureRule {
            allowed_exit_codes: Some(vec![1]),
            fatal_signatures: vec!["bwrap:".into()],
            informational_lines: vec!["bwrap: harmless notice".into()],
        }];
        let denials = vec!["read-only file system".into()];

        // Informational line excluded -> falls through to denial match.
        let denied = classify_sandbox_stderr(
            1,
            "bwrap: harmless notice\nopen failed: Read-only file system\n",
            &rules,
            &denials,
        );
        assert_eq!(
            denied,
            SandboxOutcomeClass::SandboxDenied {
                matched_signature: "read-only file system".into()
            }
        );

        // Fatal runner diagnostic beats denial signature.
        let runner = classify_sandbox_stderr(
            1,
            "bwrap: setting up uid map failed\nread-only file system\n",
            &rules,
            &denials,
        );
        assert_eq!(
            runner,
            SandboxOutcomeClass::RunnerFailure {
                matched_line: "bwrap: setting up uid map failed".into()
            }
        );

        // ReadOnly grants no writable roots; WorkspaceWrite includes extras.
        let ro = SandboxExecutionPolicy {
            mode: SandboxMode::ReadOnly,
            workspace_root: "/ws".into(),
            additional_writable_roots: vec!["/extra".into()],
            session_id: None,
        };
        assert!(ro.is_confined());
        assert!(ro.effective_writable_roots().is_empty());

        let ww = SandboxExecutionPolicy {
            mode: SandboxMode::WorkspaceWrite,
            workspace_root: "/ws".into(),
            additional_writable_roots: vec!["/extra".into()],
            session_id: None,
        };
        assert_eq!(ww.effective_writable_roots(), vec!["/ws", "/extra"]);
    }
}
