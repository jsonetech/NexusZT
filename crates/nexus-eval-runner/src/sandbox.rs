// SPDX-License-Identifier: Apache-2.0
//! Hardened Docker sandbox command construction (`WP4.1` & `WP4.2`).
//!
//! Mandatory isolation flags (from roadmap WP4.1):
//! `--network none --read-only --tmpfs /tmp --cap-drop ALL
//! --security-opt no-new-privileges --pids-limit 256 --memory 2g --cpus 2
//! --user 65534:65534`.

use std::path::{Path, PathBuf};
use std::process::Command;

use nexus_eval_core::digest::validate_task_path;

use crate::RunnerError;

/// Resource and security limits for a sandboxed container.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SandboxConfig {
    /// Pinned image reference (prefer `@sha256:...`).
    pub image: String,
    /// Host workspace directory mounted into `/workspace`.
    pub workdir: PathBuf,
    /// Maximum PIDs inside the container (default: `256`).
    pub pids_limit: u32,
    /// Memory limit flag value (default: `"2g"`).
    pub memory: String,
    /// CPU limit flag value (default: `"2"`).
    pub cpus: String,
    /// Unprivileged UID:GID (default: `"65534:65534"`).
    pub user: String,
    /// Hard wall-clock timeout enforced by the host.
    pub timeout_ms: u64,
}

impl SandboxConfig {
    /// Construct a hardened config with roadmap defaults.
    #[must_use]
    pub fn hardened(image: impl Into<String>, workdir: impl Into<PathBuf>) -> Self {
        Self {
            image: image.into(),
            workdir: workdir.into(),
            pids_limit: 256,
            memory: "2g".to_string(),
            cpus: "2".to_string(),
            user: "65534:65534".to_string(),
            timeout_ms: 120_000,
        }
    }

    /// Build the exact `docker run` argument list for an isolated execution.
    ///
    /// Never passes expected verification values into the container (`WP4.2`).
    pub fn build_docker_args(&self, command: &[String]) -> Result<Vec<String>, RunnerError> {
        if self.image.trim().is_empty() {
            return Err(RunnerError::InvalidConfig(
                "sandbox image must not be empty".to_string(),
            ));
        }
        if command.is_empty() {
            return Err(RunnerError::InvalidConfig(
                "sandbox command must not be empty".to_string(),
            ));
        }
        let mount = format!("{}:/workspace:rw", self.workdir.display());
        let mut args = vec![
            "run".to_string(),
            "--rm".to_string(),
            "--network".to_string(),
            "none".to_string(),
            "--read-only".to_string(),
            "--tmpfs".to_string(),
            "/tmp".to_string(),
            "--cap-drop".to_string(),
            "ALL".to_string(),
            "--security-opt".to_string(),
            "no-new-privileges".to_string(),
            "--pids-limit".to_string(),
            self.pids_limit.to_string(),
            "--memory".to_string(),
            self.memory.clone(),
            "--cpus".to_string(),
            self.cpus.clone(),
            "--user".to_string(),
            self.user.clone(),
            "-v".to_string(),
            mount,
            "-w".to_string(),
            "/workspace".to_string(),
            self.image.clone(),
        ];
        args.extend(command.iter().cloned());
        Ok(args)
    }
}

/// Fail-closed check verifying that `docker` is installed and callable.
///
/// There is intentionally no unsandboxed fallback (`WP4.1`).
pub fn ensure_docker_available() -> Result<(), RunnerError> {
    let output = Command::new("docker")
        .arg("--version")
        .output()
        .map_err(|e| RunnerError::DockerUnavailable(e.to_string()))?;
    if !output.status.success() {
        return Err(RunnerError::DockerUnavailable(format!(
            "docker --version exited with {}",
            output.status
        )));
    }
    Ok(())
}

/// Validate a relative path permitted to be copied from a solver workspace into
/// a fresh verification container (`WP4.2`), rejecting symlinks and traversal.
pub fn validate_verifier_copy_path(rel_path: &str, is_symlink: bool) -> Result<(), RunnerError> {
    validate_task_path(rel_path)?;
    if is_symlink {
        return Err(RunnerError::Sandbox(format!(
            "refusing to copy symlink into verifier container: {rel_path}"
        )));
    }
    Ok(())
}

/// Verify a list of candidate files inside `workspace` without following symlinks.
pub fn check_copy_list(workspace: &Path, rel_paths: &[String]) -> Result<(), RunnerError> {
    for rel in rel_paths {
        validate_task_path(rel)?;
        let full = workspace.join(rel);
        let meta = std::fs::symlink_metadata(&full)
            .map_err(|e| RunnerError::Sandbox(format!("cannot stat `{}`: {e}", full.display())))?;
        if meta.file_type().is_symlink() {
            return Err(RunnerError::Sandbox(format!(
                "refusing to copy symlink into verifier container: {rel}"
            )));
        }
    }
    Ok(())
}
