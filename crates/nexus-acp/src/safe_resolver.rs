//! Safe, fail-closed filesystem resolver for the ACP Hub / anchor boundary.
//!
//! `SafeFileResolver` resolves caller-supplied paths against a canonical root
//! and rejects every class of path-based attack before any filesystem access:
//! absolute paths, symlinks (including dangling and cyclic), hidden files
//! (names beginning with `.`), and escapes outside the canonical root. Every
//! method is `#[must_use]`-friendly and returns a [`SafeFileError`] rather than
//! panicking, so callers cannot accidentally open a hostile path.
//!
//! # Security contract
//!
//! - The root passed to [`SafeFileResolver::new`] is canonicalized once with
//!   [`std::fs::canonicalize`] and treated as the trust anchor.
//! - Every resolved path is canonicalized and checked to be a descendant of the
//!   root (inclusive). If any component is a symlink, resolution fails: we
//!   never trust symlink targets, even if they point inside the root.
//! - Paths whose final component is hidden (begins with `.`) are rejected.
//! - Relative paths with `..` that would escape the root are rejected before
//!   canonicalization, so `..` can never be used to reach a sibling tree.
//!
//! # Example
//!
//! ```rust,no_run
//! use std::path::Path;
//! use nexus_acp::safe_resolver::SafeFileResolver;
//! let resolver = SafeFileResolver::new(Path::new("/var/lib/nexus-acp/hub")).unwrap();
//! let safe = resolver.resolve(Path::new("agents/foo.json")).unwrap();
//! assert!(resolver.resolve(Path::new("/etc/passwd")).is_err());
//! assert!(resolver.resolve(Path::new("../secret.json")).is_err());
//! ```

use std::path::{Component, Path, PathBuf};

/// Whether `name` matches a Windows reserved DOS device name (case-insensitive),
/// including forms with an extension such as `CON.txt` or `nul.json`.
fn is_windows_reserved_name(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name).trim_end();
    let upper = stem.to_ascii_uppercase();
    matches!(
        upper.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

/// Errors produced by [`SafeFileResolver`]. Every variant is a
/// fail-closed rejection: no variant ever silently permits a hostile path.
#[derive(Debug, thiserror::Error)]
pub enum SafeFileError {
    /// The path is absolute; only relative paths within the root are accepted.
    #[error("absolute path rejected: {0}")]
    AbsolutePath(PathBuf),
    /// A path component is a symlink; symlinks are never followed.
    #[error("symlink rejected at {0}")]
    SymlinkRejected(PathBuf),
    /// The final path component is hidden (begins with `.`).
    #[error("hidden file rejected: {0}")]
    HiddenFile(PathBuf),
    /// The resolved path is not a descendant of the resolver root.
    #[error("path escapes root: {0}")]
    PathEscapesRoot(PathBuf),
    /// The root could not be canonicalized (does not exist or is not readable).
    #[error("invalid root {0}: {1}")]
    InvalidRoot(PathBuf, String),
    /// A component could not be read or is of an unsupported type.
    #[error("cannot resolve component {0}: {1}")]
    ComponentError(PathBuf, String),
}

impl From<std::io::Error> for SafeFileError {
    fn from(e: std::io::Error) -> Self {
        SafeFileError::ComponentError(PathBuf::new(), e.to_string())
    }
}

/// A root-anchored, fail-closed file resolver.
///
/// All resolution is relative to `root`, which is canonicalized at
/// construction time. Use [`SafeFileResolver::resolve`] to turn a caller
/// path into a trusted absolute path that is guaranteed to live inside the
/// root and to contain no symlinks or hidden components.
#[derive(Debug, Clone)]
pub struct SafeFileResolver {
    root: PathBuf,
}

impl SafeFileResolver {
    /// Creates a resolver anchored at `root`. `root` is canonicalized with
    /// [`std::fs::canonicalize`]; the canonical form is the trust anchor for
    /// all subsequent [`resolve`](Self::resolve) calls.
    ///
    /// # Errors
    ///
    /// Returns [`SafeFileError::InvalidRoot`] if `root` does not exist, is not
    /// readable, or cannot be canonicalized.
    pub fn new(root: &Path) -> Result<Self, SafeFileError> {
        let canonical = fs_canonicalize(root)
            .map_err(|e| SafeFileError::InvalidRoot(root.to_path_buf(), e.to_string()))?;
        if !canonical.is_dir() {
            return Err(SafeFileError::InvalidRoot(
                root.to_path_buf(),
                "root is not a directory".to_string(),
            ));
        }
        Ok(SafeFileResolver { root: canonical })
    }

    /// Resolves `path` against the resolver root, returning a canonical path
    /// that is guaranteed to be a descendant of the root (inclusive) and to
    /// contain no symlinks or hidden components.
    ///
    /// `path` must be relative and must not escape the root. Every component
    /// is checked for being a symlink; if any component is a symlink, the
    /// whole resolution fails.
    ///
    /// # Errors
    ///
    /// Returns a [`SafeFileError`] variant describing the first rejection.
    pub fn resolve(&self, path: &Path) -> Result<PathBuf, SafeFileError> {
        if path.is_absolute() {
            return Err(SafeFileError::AbsolutePath(path.to_path_buf()));
        }

        let mut current = self.root.clone();
        for component in path.components() {
            match component {
                Component::ParentDir => {
                    // `..` can never escape the root because we resolve one
                    // component at a time and check containment after each step.
                    current.pop();
                    if !current.starts_with(&self.root) {
                        return Err(SafeFileError::PathEscapesRoot(
                            current.join(component.as_os_str()),
                        ));
                    }
                }
                Component::CurDir => {}
                Component::Normal(name) => {
                    let name_str = name.to_string_lossy();
                    if name_str.contains('\0') {
                        return Err(SafeFileError::ComponentError(
                            current.join(name),
                            "NUL byte rejected".to_string(),
                        ));
                    }
                    // Symlinks first: `write_atomically` treats every other
                    // error as "safe to use the original path".
                    let candidate = current.join(name);
                    if std::fs::symlink_metadata(&candidate)
                        .is_ok_and(|m| m.file_type().is_symlink())
                    {
                        return Err(SafeFileError::SymlinkRejected(candidate));
                    }
                    if name_str.starts_with('.') {
                        return Err(SafeFileError::HiddenFile(current.join(name).to_path_buf()));
                    }
                    if name_str.ends_with('.') || name_str.ends_with(' ') {
                        return Err(SafeFileError::ComponentError(
                            current.join(name),
                            "trailing dot or space rejected (Windows canonicalization hazard)"
                                .to_string(),
                        ));
                    }
                    if is_windows_reserved_name(&name_str) {
                        return Err(SafeFileError::ComponentError(
                            current.join(name),
                            format!("Windows reserved device name rejected: {name_str}"),
                        ));
                    }
                    let next = current.join(name);
                    if fs_symlink_metadata(&next)?.file_type().is_symlink() {
                        return Err(SafeFileError::SymlinkRejected(next));
                    }
                    current = fs_canonicalize(&next)
                        .map_err(|e| SafeFileError::ComponentError(next, e.to_string()))?;
                    if !current.starts_with(&self.root) {
                        return Err(SafeFileError::PathEscapesRoot(current));
                    }
                }
                Component::Prefix(_) | Component::RootDir => {
                    // These cannot appear in a relative path, but defend anyway.
                    return Err(SafeFileError::AbsolutePath(path.to_path_buf()));
                }
            }
        }
        Ok(current)
    }

    /// Returns `true` if `path` (relative to the resolver root) would resolve
    /// to a path inside the root without symlinks or hidden components.
    /// Equivalent to [`resolve`](Self::resolve).is_ok().
    pub fn is_within_root(&self, path: &Path) -> bool {
        self.resolve(path).is_ok()
    }

    /// The canonical root of this resolver.
    pub fn root(&self) -> &Path {
        &self.root
    }
}

/// Canonicalizes `path`, following symlinks for the final component only (the
/// caller has already verified each intermediate component is not a symlink).
fn fs_canonicalize(path: &Path) -> std::io::Result<PathBuf> {
    std::fs::canonicalize(path)
}

/// Returns symlink metadata without following the final symlink.
fn fs_symlink_metadata(path: &Path) -> std::io::Result<std::fs::Metadata> {
    std::fs::symlink_metadata(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    #[cfg(unix)]
    use std::os::unix::fs::symlink;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    struct TestTempDir(PathBuf);

    impl TestTempDir {
        fn new() -> std::io::Result<Self> {
            let id = COUNTER.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "nexus-acp-safe-resolver-{}-{id}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir)?;
            Ok(Self(dir))
        }

        fn path(&self) -> &Path {
            &self.0
        }

        fn into_path(self) -> PathBuf {
            let p = self.0.clone();
            std::mem::forget(self);
            p
        }
    }

    impl Drop for TestTempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn make_resolver_with_file(dir: &TestTempDir, name: &str) -> (SafeFileResolver, PathBuf) {
        File::create(dir.path().join(name)).unwrap();
        let resolver = SafeFileResolver::new(dir.path()).unwrap();
        (resolver, dir.path().to_path_buf())
    }

    #[test]
    fn relative_path_within_root_resolves() {
        let dir = TestTempDir::new().unwrap();
        let (_resolver, _root) = make_resolver_with_file(&dir, "agents.json");
        let resolver = SafeFileResolver::new(dir.path()).unwrap();
        let resolved = resolver.resolve(Path::new("agents.json")).unwrap();
        assert_eq!(resolved, resolver.root().join("agents.json"));
        assert!(resolved.starts_with(resolver.root()));
    }

    #[test]
    fn nested_relative_path_resolves() {
        let dir = TestTempDir::new().unwrap();
        fs::create_dir_all(dir.path().join("agents/foo")).unwrap();
        File::create(dir.path().join("agents/foo/bar.json")).unwrap();
        let resolver = SafeFileResolver::new(dir.path()).unwrap();
        let resolved = resolver.resolve(Path::new("agents/foo/bar.json")).unwrap();
        assert_eq!(resolved, resolver.root().join("agents/foo/bar.json"));
    }

    #[test]
    fn absolute_path_is_rejected() {
        let dir = TestTempDir::new().unwrap();
        let resolver = SafeFileResolver::new(dir.path()).unwrap();
        assert!(matches!(
            resolver.resolve(Path::new("/etc/passwd")),
            Err(SafeFileError::AbsolutePath(_))
        ));
    }

    #[test]
    fn dotdot_escape_is_rejected() {
        let dir = TestTempDir::new().unwrap();
        let resolver = SafeFileResolver::new(dir.path()).unwrap();
        assert!(matches!(
            resolver.resolve(Path::new("../secret.json")),
            Err(SafeFileError::PathEscapesRoot(_))
        ));
    }

    #[test]
    fn hidden_file_is_rejected() {
        let dir = TestTempDir::new().unwrap();
        File::create(dir.path().join(".env")).unwrap();
        let resolver = SafeFileResolver::new(dir.path()).unwrap();
        assert!(matches!(
            resolver.resolve(Path::new(".env")),
            Err(SafeFileError::HiddenFile(_))
        ));
    }

    #[cfg(unix)]
    #[test]
    fn symlink_is_rejected() {
        let dir = TestTempDir::new().unwrap();
        File::create(dir.path().join("target.json")).unwrap();
        symlink(dir.path().join("target.json"), dir.path().join("link.json")).unwrap();
        let resolver = SafeFileResolver::new(dir.path()).unwrap();
        assert!(matches!(
            resolver.resolve(Path::new("link.json")),
            Err(SafeFileError::SymlinkRejected(_))
        ));
    }

    #[test]
    fn invalid_root_is_rejected() {
        let nonexistent = TestTempDir::new()
            .unwrap()
            .into_path()
            .join("does_not_exist");
        assert!(matches!(
            SafeFileResolver::new(&nonexistent),
            Err(SafeFileError::InvalidRoot(..))
        ));
    }

    #[test]
    fn is_within_root_matches_resolve() {
        let dir = TestTempDir::new().unwrap();
        File::create(dir.path().join("ok.json")).unwrap();
        let resolver = SafeFileResolver::new(dir.path()).unwrap();
        assert_eq!(
            resolver.is_within_root(Path::new("ok.json")),
            resolver.resolve(Path::new("ok.json")).is_ok()
        );
        assert!(!resolver.is_within_root(Path::new("../escape.json")));
    }
}
