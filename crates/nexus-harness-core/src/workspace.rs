// SPDX-License-Identifier: Apache-2.0
//! Clean-room pure-Rust workspace root & safe relative-path resolver inspired
//! by `deepseek-ai/deepseek-harness` (`packages/workspace`, MIT).

use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Validated workspace root descriptor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceRoot {
    pub id: String,
    pub root: PathBuf,
    pub read_only: bool,
}

/// Errors produced when resolving a path against a [`WorkspaceRoot`].
#[derive(Debug, Error, PartialEq, Eq)]
pub enum WorkspaceError {
    #[error("path contains a null byte")]
    NullByte,
    #[error("path must be relative to workspace root")]
    AbsolutePath,
    #[error("path escapes workspace root via parent traversal")]
    TraversalEscape,
    #[error("empty path is not allowed")]
    EmptyPath,
    #[error("workspace '{0}' is read-only")]
    ReadOnly(String),
}

impl WorkspaceRoot {
    pub fn new(id: impl Into<String>, root: PathBuf, read_only: bool) -> Self {
        Self {
            id: id.into(),
            root,
            read_only,
        }
    }

    /// Resolves `rel` strictly inside `self.root`, rejecting null bytes,
    /// absolute paths, drive prefixes, and `..` traversal escapes.
    pub fn resolve_rel(&self, rel: &str) -> Result<PathBuf, WorkspaceError> {
        if rel.contains('\0') {
            return Err(WorkspaceError::NullByte);
        }
        let trimmed = rel.trim();
        if trimmed.is_empty() {
            return Err(WorkspaceError::EmptyPath);
        }
        let p = Path::new(trimmed);
        if p.is_absolute() {
            return Err(WorkspaceError::AbsolutePath);
        }
        let mut depth: usize = 0;
        let mut out = self.root.clone();
        for comp in p.components() {
            match comp {
                Component::Prefix(_) | Component::RootDir => {
                    return Err(WorkspaceError::AbsolutePath);
                }
                Component::CurDir => {}
                Component::ParentDir => {
                    if depth == 0 {
                        return Err(WorkspaceError::TraversalEscape);
                    }
                    depth -= 1;
                    out.pop();
                }
                Component::Normal(seg) => {
                    depth += 1;
                    out.push(seg);
                }
            }
        }
        Ok(out)
    }

    /// Same as [`Self::resolve_rel`], also failing closed when `self.read_only`.
    pub fn resolve_write(&self, rel: &str) -> Result<PathBuf, WorkspaceError> {
        if self.read_only {
            return Err(WorkspaceError::ReadOnly(self.id.clone()));
        }
        self.resolve_rel(rel)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workspace_blocks_traversal_absolute_and_readonly_writes() {
        let ws = WorkspaceRoot::new("main", PathBuf::from("ws"), true);
        assert!(ws.resolve_rel("src/lib.rs").is_ok());
        assert_eq!(ws.resolve_rel("../etc/passwd"), Err(WorkspaceError::TraversalEscape));
        assert_eq!(ws.resolve_rel("/etc/passwd"), Err(WorkspaceError::AbsolutePath));
        assert_eq!(ws.resolve_rel("a\0b"), Err(WorkspaceError::NullByte));
        assert_eq!(
            ws.resolve_write("src/lib.rs"),
            Err(WorkspaceError::ReadOnly("main".into()))
        );
    }
}
