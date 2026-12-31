// SPDX-License-Identifier: Apache-2.0
//! Canonical task, suite, and results digests built directly on `nexus-acp`.

use nexus_acp::merkle::{leaf_hash_bytes, merkle_root};
use nexus_acp::receipt::{canonical_strict, sha256_hex};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::payloads::ItemResult;
use crate::EvalCoreError;

/// One file entry inside a task bundle used to compute `taskDigest`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TaskFileEntry {
    /// Relative POSIX path with `/` separators (no leading `/`, no `..`, no symlink).
    pub path: String,
    /// Executable bit.
    pub executable: bool,
    /// Lowercase 64-char hex SHA-256 of the file bytes.
    pub sha256: String,
}

/// One task entry used to compute `suiteRoot`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SuiteTaskEntry {
    /// Stable task identifier (e.g. `python-logsig`).
    pub task_id: String,
    /// Lowercase 64-char hex `taskDigest`.
    pub task_digest: String,
}

/// Validate that `hex` is exactly 64 lowercase ASCII hex characters.
#[must_use]
pub fn is_hex64(hex: &str) -> bool {
    hex.len() == 64
        && hex
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Validate a task-relative POSIX path.
///
/// Rejects empty paths, leading `/` or `\`, drive prefixes (`C:`), backslashes,
/// NUL bytes, and `.` / `..` segments.
pub fn validate_task_path(path: &str) -> Result<(), EvalCoreError> {
    if path.is_empty() {
        return Err(EvalCoreError::InvalidPath {
            path: path.to_string(),
            reason: "empty path".to_string(),
        });
    }
    if path.contains('\0') {
        return Err(EvalCoreError::InvalidPath {
            path: path.to_string(),
            reason: "contains NUL byte".to_string(),
        });
    }
    if path.contains('\\') {
        return Err(EvalCoreError::InvalidPath {
            path: path.to_string(),
            reason: "must use '/' separator".to_string(),
        });
    }
    if path.starts_with('/') {
        return Err(EvalCoreError::InvalidPath {
            path: path.to_string(),
            reason: "absolute path rejected".to_string(),
        });
    }
    let bytes = path.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return Err(EvalCoreError::InvalidPath {
            path: path.to_string(),
            reason: "Windows drive prefix rejected".to_string(),
        });
    }
    for seg in path.split('/') {
        if seg.is_empty() || seg == "." || seg == ".." {
            return Err(EvalCoreError::InvalidPath {
                path: path.to_string(),
                reason: "invalid path segment".to_string(),
            });
        }
    }
    Ok(())
}

/// Reject symlink metadata before hashing a task file entry.
pub fn reject_symlink(path: &str, is_symlink: bool) -> Result<(), EvalCoreError> {
    if is_symlink {
        return Err(EvalCoreError::InvalidPath {
            path: path.to_string(),
            reason: "symlinks are rejected".to_string(),
        });
    }
    Ok(())
}

/// Compute `taskDigest`: SHA-256 hex of `canonical_strict` over entries sorted
/// by raw UTF-8 bytes of `path`.
pub fn task_digest(entries: &[TaskFileEntry]) -> Result<String, EvalCoreError> {
    let mut sorted = entries.to_vec();
    for entry in &sorted {
        validate_task_path(&entry.path)?;
        if !is_hex64(&entry.sha256) {
            return Err(EvalCoreError::InvalidDigest(entry.sha256.clone()));
        }
    }
    sorted.sort_by(|a, b| a.path.as_bytes().cmp(b.path.as_bytes()));
    let value = serde_json::to_value(&sorted)?;
    let canon = canonical_strict(&value).map_err(|e| EvalCoreError::Canonical(e.to_string()))?;
    Ok(sha256_hex(&canon))
}

/// Compute `suiteRoot`: `merkle_root` over `leaf_hash_bytes(canonical({taskId, taskDigest}))`
/// sorted by `taskId` bytes.
pub fn suite_root(tasks: &[SuiteTaskEntry]) -> Result<String, EvalCoreError> {
    let mut sorted = tasks.to_vec();
    for t in &sorted {
        if t.task_id.is_empty() {
            return Err(EvalCoreError::InvalidInput(
                "task_id must not be empty".to_string(),
            ));
        }
        if !is_hex64(&t.task_digest) {
            return Err(EvalCoreError::InvalidDigest(t.task_digest.clone()));
        }
    }
    sorted.sort_by(|a, b| a.task_id.as_bytes().cmp(b.task_id.as_bytes()));
    let mut leaves = Vec::with_capacity(sorted.len());
    for t in &sorted {
        let v: Value = json!({
            "taskId": t.task_id,
            "taskDigest": t.task_digest,
        });
        let canon = canonical_strict(&v).map_err(|e| EvalCoreError::Canonical(e.to_string()))?;
        leaves.push(leaf_hash_bytes(&canon));
    }
    Ok(hex_lower(&merkle_root(&leaves)))
}

/// Compute `resultsRoot`: `merkle_root` over `leaf_hash_bytes(canonical(ItemResult))`
/// sorted by `(taskId, attempt)`.
pub fn results_root(items: &[ItemResult]) -> Result<String, EvalCoreError> {
    let mut sorted = items.to_vec();
    sorted.sort_by(|a, b| {
        a.task_id
            .as_bytes()
            .cmp(b.task_id.as_bytes())
            .then_with(|| a.attempt.cmp(&b.attempt))
    });
    let mut leaves = Vec::with_capacity(sorted.len());
    for item in &sorted {
        if !is_hex64(&item.transcript_sha256) {
            return Err(EvalCoreError::InvalidDigest(item.transcript_sha256.clone()));
        }
        if !is_hex64(&item.solution_sha256) {
            return Err(EvalCoreError::InvalidDigest(item.solution_sha256.clone()));
        }
        let v = serde_json::to_value(item)?;
        let canon = canonical_strict(&v).map_err(|e| EvalCoreError::Canonical(e.to_string()))?;
        leaves.push(leaf_hash_bytes(&canon));
    }
    Ok(hex_lower(&merkle_root(&leaves)))
}

fn hex_lower(bytes: &[u8]) -> String {
    nexus_acp::encode_hex(bytes)
}
