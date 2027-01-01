// SPDX-License-Identifier: Apache-2.0
//! Opt-in, Owner-only, bounded, audited local terminal endpoint.
//!
//! Security posture (fail-closed):
//! - Disabled by default: returns `403 terminal_disabled` unless
//!   `NEXUS_ZT_TERMINAL_ENABLED=1` is explicitly set in the gateway environment.
//! - Role-gated: `POST /api/terminal/exec` is restricted to `OWNER_ONLY` in
//!   `policy.rs` (never `Operator`, `Verifier`, or `Auditor`).
//! - Bounded: hard timeout (default `30s`, max `120s`) and output cap
//!   (`64 KiB` stdout + `64 KiB` stderr, setting `truncated: true`).
//! - Audited: emits a structured `tracing::info!` audit event with operator,
//!   cwd, exit code, elapsed ms, and SHA-256 digests of stdout/stderr.

use std::path::PathBuf;
use std::process::Stdio;
use std::time::{Duration, Instant};

use axum::extract::Extension;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use tokio::process::Command;

use crate::authn::context::AuthContext;

/// Default execution timeout in seconds.
pub const DEFAULT_TIMEOUT_SECS: u64 = 30;
/// Maximum allowed execution timeout in seconds.
pub const MAX_TIMEOUT_SECS: u64 = 120;
/// Maximum bytes returned per stream (`stdout` / `stderr`).
pub const MAX_OUTPUT_BYTES: usize = 64 * 1024;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExecRequest {
    pub command: String,
    #[serde(default)]
    pub cwd: Option<String>,
    #[serde(default)]
    pub timeout_secs: Option<u64>,
}

fn is_terminal_enabled() -> bool {
    std::env::var("NEXUS_ZT_TERMINAL_ENABLED")
        .ok()
        .is_some_and(|v| v.trim() == "1" || v.trim().eq_ignore_ascii_case("true"))
}

fn default_shell() -> (&'static str, &'static str) {
    if cfg!(target_os = "windows") {
        ("pwsh", "-NoProfile -Command")
    } else {
        ("sh", "-c")
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(out, "{b:02x}");
    }
    out
}

fn truncate_utf8(bytes: &[u8], max_bytes: usize) -> (String, bool) {
    if bytes.len() <= max_bytes {
        return (String::from_utf8_lossy(bytes).into_owned(), false);
    }
    (
        String::from_utf8_lossy(&bytes[..max_bytes]).into_owned(),
        true,
    )
}

/// `GET /api/terminal/status`: report whether host terminal execution is enabled.
pub async fn status(Extension(_ctx): Extension<AuthContext>) -> Response {
    let (shell, _) = default_shell();
    Json(json!({
        "enabled": is_terminal_enabled(),
        "platform": std::env::consts::OS,
        "defaultShell": shell,
        "maxTimeoutSecs": MAX_TIMEOUT_SECS,
        "maxOutputBytes": MAX_OUTPUT_BYTES,
    }))
    .into_response()
}

/// `POST /api/terminal/exec`: execute one bounded, audited command (`Owner` only).
pub async fn exec_command(
    Extension(ctx): Extension<AuthContext>,
    Json(req): Json<ExecRequest>,
) -> Response {
    if !is_terminal_enabled() {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({
                "error": "terminal_disabled",
                "detail": "Set NEXUS_ZT_TERMINAL_ENABLED=1 on the gateway host to enable local terminal execution."
            })),
        )
            .into_response();
    }
    let command_text = req.command.trim();
    if command_text.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "empty_command", "detail": "command must be non-empty" })),
        )
            .into_response();
    }

    let timeout_secs = req
        .timeout_secs
        .unwrap_or(DEFAULT_TIMEOUT_SECS)
        .clamp(1, MAX_TIMEOUT_SECS);
    let cwd = match req.cwd.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(raw) => {
            let p = PathBuf::from(raw);
            if !p.is_dir() {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(json!({ "error": "invalid_cwd", "detail": "cwd does not exist or is not a directory" })),
                )
                    .into_response();
            }
            p
        }
        None => std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
    };

    let started = Instant::now();
    let mut cmd = if cfg!(target_os = "windows") {
        let mut c = Command::new("pwsh");
        c.arg("-NoProfile").arg("-Command").arg(command_text);
        c
    } else {
        let mut c = Command::new("sh");
        c.arg("-c").arg(command_text);
        c
    };
    cmd.current_dir(&cwd)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);

    let output = match tokio::time::timeout(Duration::from_secs(timeout_secs), cmd.output()).await {
        Ok(Ok(out)) => out,
        Ok(Err(err)) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": "spawn_failed", "detail": err.to_string() })),
            )
                .into_response();
        }
        Err(_) => {
            return (
                StatusCode::GATEWAY_TIMEOUT,
                Json(json!({ "error": "timeout", "detail": format!("command exceeded {timeout_secs}s") })),
            )
                .into_response();
        }
    };

    let elapsed_ms = started.elapsed().as_millis().min(u128::from(u64::MAX)) as u64;
    let stdout_sha256 = sha256_hex(&output.stdout);
    let stderr_sha256 = sha256_hex(&output.stderr);
    let (stdout, out_trunc) = truncate_utf8(&output.stdout, MAX_OUTPUT_BYTES);
    let (stderr, err_trunc) = truncate_utf8(&output.stderr, MAX_OUTPUT_BYTES);
    let truncated = out_trunc || err_trunc;
    let exit_code = output.status.code().unwrap_or(-1);

    tracing::info!(
        operator = %ctx.user_id,
        cwd = %cwd.display(),
        exit_code,
        elapsed_ms,
        truncated,
        stdout_sha256 = %stdout_sha256,
        stderr_sha256 = %stderr_sha256,
        "terminal.exec completed"
    );

    Json(json!({
        "exitCode": exit_code,
        "stdout": stdout,
        "stderr": stderr,
        "truncated": truncated,
        "elapsedMs": elapsed_ms,
        "stdoutSha256": stdout_sha256,
        "stderrSha256": stderr_sha256,
        "cwd": cwd.display().to_string(),
    }))
    .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncate_utf8_caps_and_flags_overflow() {
        let data = vec![b'a'; 128];
        let (ok, trunc_ok) = truncate_utf8(&data, 128);
        assert_eq!(ok.len(), 128);
        assert!(!trunc_ok);

        let (cut, trunc_cut) = truncate_utf8(&data, 64);
        assert_eq!(cut.len(), 64);
        assert!(trunc_cut);
    }

    #[test]
    fn sha256_hex_matches_empty_digest() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }
}
