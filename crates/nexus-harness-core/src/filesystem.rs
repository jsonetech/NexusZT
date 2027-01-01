// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/filesystem.md`, MIT).
//!
//! Filesystem freshness/observation policy (`unseen` / `absent` / `present`),
//! POSIX creation-mode validation (`0o000..=0o777`), exact `FsErrorCode`
//! taxonomy, and literal-edit application with LF normalization.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Exact upstream machine-routable filesystem failure codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FsErrorCode {
    #[serde(rename = "FS_NOT_FOUND")]
    NotFound,
    #[serde(rename = "FS_NOT_OBSERVED")]
    NotObserved,
    #[serde(rename = "FS_STALE_VERSION")]
    StaleVersion,
    #[serde(rename = "FS_ALREADY_EXISTS")]
    AlreadyExists,
    #[serde(rename = "FS_SAME_TARGET")]
    SameTarget,
    #[serde(rename = "FS_INVALID_ARGUMENT")]
    InvalidArgument,
    #[serde(rename = "FS_NOT_DIRECTORY")]
    NotDirectory,
    #[serde(rename = "FS_NOT_REGULAR_FILE")]
    NotRegularFile,
    #[serde(rename = "FS_PERMISSION_DENIED")]
    PermissionDenied,
    #[serde(rename = "FS_SANDBOX_DENIED")]
    SandboxDenied,
    #[serde(rename = "FS_PATCH_MISMATCH")]
    PatchMismatch,
    #[serde(rename = "FS_TOO_LARGE")]
    TooLarge,
    #[serde(rename = "FS_IO_ERROR")]
    IoError,
}

/// Structured filesystem error carrying an exact [`FsErrorCode`].
#[derive(Debug, Error, PartialEq, Eq)]
#[error("{code:?}: {message}")]
pub struct FsError {
    pub code: FsErrorCode,
    pub message: String,
}

impl FsError {
    fn new(code: FsErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

/// Resolved opaque target identity + human-facing display path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FsTarget {
    pub target_key: String,
    pub display_path: String,
}

/// Path entry type returned by `stat` / `lstat`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FsEntryType {
    File,
    Directory,
    Symlink,
    Other,
}

/// Guarded write intent produced by the observation policy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum FsWriteIntent {
    CreateIfAbsent,
    ReplaceIfVersion { version: String },
}

/// Authoritative observation recorded for a target under one owner.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum FsObservation {
    Present { version: String },
    Absent,
}

/// Literal search/replace edit request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FsEditRequest {
    pub old_string: String,
    pub new_string: String,
    #[serde(default)]
    pub replace_all: bool,
}

/// Validates a POSIX file creation mode (`0o000..=0o777`).
pub fn validate_create_mode(mode: u32) -> Result<u32, FsError> {
    if mode <= 0o777 {
        Ok(mode)
    } else {
        Err(FsError::new(
            FsErrorCode::InvalidArgument,
            format!("createMode 0o{mode:o} must be within 0o000..=0o777"),
        ))
    }
}

/// Per-owner observed-file freshness policy (`dsh-fs-observation-policy` semantics).
#[derive(Debug, Default)]
pub struct ObservationPolicy {
    owners: BTreeMap<String, BTreeMap<String, FsObservation>>,
}

impl ObservationPolicy {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Records an authoritative `present` or `absent` observation for `(owner, target_key)`.
    pub fn record(&mut self, owner: &str, target_key: &str, observation: FsObservation) {
        self.owners
            .entry(owner.to_owned())
            .or_default()
            .insert(target_key.to_owned(), observation);
    }

    #[must_use]
    pub fn get(&self, owner: &str, target_key: &str) -> Option<&FsObservation> {
        self.owners.get(owner).and_then(|m| m.get(target_key))
    }

    /// Decides the write guard: unseen/absent -> `createIfAbsent`, present -> `replaceIfVersion`.
    #[must_use]
    pub fn decide_write(&self, owner: &str, target_key: &str) -> FsWriteIntent {
        match self.get(owner, target_key) {
            Some(FsObservation::Present { version }) => FsWriteIntent::ReplaceIfVersion {
                version: version.clone(),
            },
            Some(FsObservation::Absent) | None => FsWriteIntent::CreateIfAbsent,
        }
    }

    /// Decides the edit/delete version guard:
    /// - unseen -> `FS_NOT_OBSERVED`
    /// - absent -> `FS_NOT_FOUND`
    /// - present -> expected version string
    pub fn decide_edit(&self, owner: &str, target_key: &str) -> Result<String, FsError> {
        match self.get(owner, target_key) {
            None => Err(FsError::new(
                FsErrorCode::NotObserved,
                format!("target '{target_key}' has not been observed"),
            )),
            Some(FsObservation::Absent) => Err(FsError::new(
                FsErrorCode::NotFound,
                format!("target '{target_key}' was confirmed absent"),
            )),
            Some(FsObservation::Present { version }) => Ok(version.clone()),
        }
    }

    /// Delete intent follows the exact same rules as edit intent.
    pub fn decide_delete(&self, owner: &str, target_key: &str) -> Result<String, FsError> {
        self.decide_edit(owner, target_key)
    }

    /// Drops all observations for one owner (e.g. session disposal).
    pub fn drop_owner(&mut self, owner: &str) {
        self.owners.remove(owner);
    }
}

/// Applies a literal replacement on LF-normalized text.
pub fn apply_literal_edit(current: &str, req: &FsEditRequest) -> Result<String, FsError> {
    if req.old_string.is_empty() {
        return Err(FsError::new(
            FsErrorCode::InvalidArgument,
            "old_string must be non-empty",
        ));
    }
    let norm_cur = current.replace("\r\n", "\n");
    let norm_old = req.old_string.replace("\r\n", "\n");
    let norm_new = req.new_string.replace("\r\n", "\n");
    let count = norm_cur.matches(&norm_old).count();
    if count == 0 {
        return Err(FsError::new(
            FsErrorCode::PatchMismatch,
            "old_string not found in file",
        ));
    }
    if !req.replace_all && count > 1 {
        return Err(FsError::new(
            FsErrorCode::PatchMismatch,
            format!("old_string matched {count} times; set replace_all or provide more context"),
        ));
    }
    if req.replace_all {
        Ok(norm_cur.replace(&norm_old, &norm_new))
    } else {
        Ok(norm_cur.replacen(&norm_old, &norm_new, 1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn observation_policy_maps_unseen_absent_and_present_per_spec() {
        let mut pol = ObservationPolicy::new();
        assert_eq!(
            pol.decide_write("s1", "k1"),
            FsWriteIntent::CreateIfAbsent
        );
        assert_eq!(
            pol.decide_edit("s1", "k1").unwrap_err().code,
            FsErrorCode::NotObserved
        );

        pol.record("s1", "k1", FsObservation::Absent);
        assert_eq!(
            pol.decide_write("s1", "k1"),
            FsWriteIntent::CreateIfAbsent
        );
        assert_eq!(
            pol.decide_delete("s1", "k1").unwrap_err().code,
            FsErrorCode::NotFound
        );

        pol.record(
            "s1",
            "k1",
            FsObservation::Present {
                version: "v42".into(),
            },
        );
        assert_eq!(
            pol.decide_write("s1", "k1"),
            FsWriteIntent::ReplaceIfVersion {
                version: "v42".into()
            }
        );
        assert_eq!(pol.decide_edit("s1", "k1").unwrap(), "v42");
        assert!(validate_create_mode(0o644).is_ok());
        assert_eq!(
            validate_create_mode(0o1000).unwrap_err().code,
            FsErrorCode::InvalidArgument
        );
    }

    #[test]
    fn literal_edit_enforces_uniqueness_and_normalizes_crlf() {
        let req = FsEditRequest {
            old_string: "foo".into(),
            new_string: "bar".into(),
            replace_all: false,
        };
        assert_eq!(
            apply_literal_edit("foo\r\nbaz\r\n", &req).unwrap(),
            "bar\nbaz\n"
        );
        assert_eq!(
            apply_literal_edit("foo foo", &req).unwrap_err().code,
            FsErrorCode::PatchMismatch
        );
        let all = FsEditRequest {
            replace_all: true,
            ..req
        };
        assert_eq!(apply_literal_edit("foo foo", &all).unwrap(), "bar bar");
    }
}
