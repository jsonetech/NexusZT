// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/shell.md`, MIT).
//!
//! Request-vs-spec resolution, `DSH_*` managed-environment isolation,
//! orthogonal outcome reporting (`timedOut` / `aborted` / `exitCode` /
//! `signal`), and `parse_exit_status`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Calling-contract dialect an executor honors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ShellDialect {
    Bash,
    Pwsh,
}

/// Identity of the executable a shell executor spawns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellProgram {
    pub dialect: ShellDialect,
    pub executable: String,
}

/// Deadline policy at `timeout_ms` expiry.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ShellExpiryPolicy {
    #[default]
    Kill,
    None,
}

/// Caller-facing execution request (optional fields resolved by [`resolve_shell_spec`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellExecRequest {
    pub command: String,
    #[serde(default)]
    pub workdir: Option<String>,
    #[serde(default)]
    pub timeout_ms: Option<u64>,
    #[serde(default)]
    pub on_expiry: Option<ShellExpiryPolicy>,
    #[serde(default)]
    pub stdout_max_bytes: Option<usize>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    #[serde(default)]
    pub dsh_env: BTreeMap<String, String>,
}

/// Fully resolved execution spec consumed by a shell executor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellExecSpec {
    pub command: String,
    pub workdir: String,
    pub timeout_ms: u64,
    pub on_expiry: ShellExpiryPolicy,
    pub stdout_max_bytes: usize,
    pub env: BTreeMap<String, String>,
}

/// Defaults and caps owned by an executor implementation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellResolverConfig {
    pub default_workdir: String,
    pub default_timeout_ms: u64,
    pub max_timeout_ms: u64,
    pub default_stdout_max_bytes: usize,
    pub max_stdout_max_bytes: usize,
}

/// Sandbox facts reported independently of exit status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellSandboxInfo {
    pub mode: String,
    pub denied: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enforcement: Option<String>,
    #[serde(default)]
    pub runner_failed: bool,
}

/// Outcome of a foreground shell run with mutually exclusive `timed_out` and `aborted`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellRunResult {
    pub exit_code: Option<i32>,
    pub signal: Option<String>,
    pub timed_out: bool,
    pub aborted: bool,
    pub timeout_ms: u64,
    pub stdout: String,
    pub stderr: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sandbox: Option<ShellSandboxInfo>,
}

/// Separated terminal card body and parsed exit status trailer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParsedExitStatus {
    pub body: String,
    pub exit_code: Option<i32>,
    pub signal: Option<String>,
}

/// Errors produced during shell request resolution.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ShellSpecError {
    #[error("shell command must be non-empty")]
    EmptyCommand,
    #[error("timeout_ms must be positive")]
    InvalidTimeout,
}

/// Resolves a [`ShellExecRequest`] into a [`ShellExecSpec`], stripping inherited
/// `DSH_*` entries from ordinary `env` before merging trusted `dsh_env` last.
pub fn resolve_shell_spec(
    req: &ShellExecRequest,
    cfg: &ShellResolverConfig,
) -> Result<ShellExecSpec, ShellSpecError> {
    if req.command.trim().is_empty() {
        return Err(ShellSpecError::EmptyCommand);
    }
    let raw_timeout = req.timeout_ms.unwrap_or(cfg.default_timeout_ms);
    if raw_timeout == 0 {
        return Err(ShellSpecError::InvalidTimeout);
    }
    let timeout_ms = raw_timeout.min(cfg.max_timeout_ms.max(1));
    let stdout_max_bytes = req
        .stdout_max_bytes
        .unwrap_or(cfg.default_stdout_max_bytes)
        .min(cfg.max_stdout_max_bytes.max(1));
    let workdir = req
        .workdir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&cfg.default_workdir)
        .to_owned();

    // Discard any ambient or caller-supplied `DSH_*` before merging trusted `dsh_env`.
    let mut env: BTreeMap<String, String> = req
        .env
        .iter()
        .filter(|(k, _)| !k.starts_with("DSH_"))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    for (k, v) in &req.dsh_env {
        if k.starts_with("DSH_") {
            env.insert(k.clone(), v.clone());
        }
    }

    Ok(ShellExecSpec {
        command: req.command.clone(),
        workdir,
        timeout_ms,
        on_expiry: req.on_expiry.unwrap_or_default(),
        stdout_max_bytes,
        env,
    })
}

/// Separates a rendered terminal output body from a trailing `[exit code: N]`
/// or `[killed by signal: X]` marker.
#[must_use]
pub fn parse_exit_status(rendered: &str) -> ParsedExitStatus {
    let trimmed = rendered.trim_end();
    if let Some((head, last_line)) = trimmed.rsplit_once('\n') {
        if let Some(rest) = last_line
            .strip_prefix("[exit code: ")
            .and_then(|s| s.strip_suffix(']'))
        {
            if let Ok(code) = rest.trim().parse::<i32>() {
                return ParsedExitStatus {
                    body: head.to_owned(),
                    exit_code: Some(code),
                    signal: None,
                };
            }
        }
        if let Some(sig) = last_line
            .strip_prefix("[killed by signal: ")
            .and_then(|s| s.strip_suffix(']'))
        {
            return ParsedExitStatus {
                body: head.to_owned(),
                exit_code: None,
                signal: Some(sig.trim().to_owned()),
            };
        }
    }
    ParsedExitStatus {
        body: rendered.to_owned(),
        exit_code: None,
        signal: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_caps_budget_and_isolates_dsh_env_namespace() {
        let cfg = ShellResolverConfig {
            default_workdir: "/workspace".into(),
            default_timeout_ms: 30_000,
            max_timeout_ms: 60_000,
            default_stdout_max_bytes: 32_768,
            max_stdout_max_bytes: 65_536,
        };
        let mut env = BTreeMap::new();
        env.insert("DSH_SESSION_ID".into(), "spoofed".into());
        env.insert("CUSTOM".into(), "ok".into());
        let mut dsh_env = BTreeMap::new();
        dsh_env.insert("DSH_SESSION_ID".into(), "real-123".into());
        dsh_env.insert("IGNORED_NON_DSH".into(), "nope".into());

        let spec = resolve_shell_spec(
            &ShellExecRequest {
                command: "echo hi".into(),
                workdir: None,
                timeout_ms: Some(999_999),
                on_expiry: None,
                stdout_max_bytes: Some(1_000_000),
                env,
                dsh_env,
            },
            &cfg,
        )
        .unwrap();

        assert_eq!(spec.workdir, "/workspace");
        assert_eq!(spec.timeout_ms, 60_000);
        assert_eq!(spec.stdout_max_bytes, 65_536);
        assert_eq!(spec.on_expiry, ShellExpiryPolicy::Kill);
        assert_eq!(spec.env.get("DSH_SESSION_ID").map(String::as_str), Some("real-123"));
        assert_eq!(spec.env.get("CUSTOM").map(String::as_str), Some("ok"));
        assert!(!spec.env.contains_key("IGNORED_NON_DSH"));
    }

    #[test]
    fn parse_exit_status_extracts_code_and_signal_markers() {
        let code = parse_exit_status("line 1\nline 2\n[exit code: 2]");
        assert_eq!(code.body, "line 1\nline 2");
        assert_eq!(code.exit_code, Some(2));
        assert_eq!(code.signal, None);

        let sig = parse_exit_status("running\n[killed by signal: SIGTERM]");
        assert_eq!(sig.body, "running");
        assert_eq!(sig.exit_code, None);
        assert_eq!(sig.signal.as_deref(), Some("SIGTERM"));
    }
}
