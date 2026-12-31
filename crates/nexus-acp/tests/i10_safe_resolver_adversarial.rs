// SPDX-License-Identifier: Apache-2.0
//! Phase I — Invariant I10 adversarial tests for `SafeFileResolver`.
//!
//! Proves that `SafeFileResolver::resolve` rejects Windows reserved device
//! names (with or without extensions), trailing dots/spaces, hidden files,
//! absolute paths, UNC prefixes, and `..` escapes BEFORE touching disk.

use std::fs;
use std::path::{Path, PathBuf};

use nexus_acp::safe_resolver::SafeFileResolver;

struct ScopedDir(PathBuf);

impl ScopedDir {
    fn new(tag: &str) -> Self {
        let p = std::env::temp_dir().join(format!("nexus-acp-i10-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        Self(p)
    }
}

impl Drop for ScopedDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn i10_rejects_windows_reserved_names_before_fs_access() {
    let dir = ScopedDir::new("reserved");
    let resolver = SafeFileResolver::new(&dir.0).unwrap();

    for name in [
        "CON",
        "con",
        "CON.txt",
        "PRN",
        "AUX.json",
        "NUL",
        "COM1",
        "com9.log",
        "LPT1",
        "lpt9.dat",
        "foo/CON.yaml",
    ] {
        assert!(
            resolver.resolve(Path::new(name)).is_err(),
            "I10 violated: reserved name `{name}` was not rejected"
        );
    }
}

#[test]
fn i10_rejects_trailing_dots_spaces_traversal_and_absolute_paths() {
    let dir = ScopedDir::new("paths");
    let resolver = SafeFileResolver::new(&dir.0).unwrap();

    for bad in [
        "file.",
        "file ",
        "dir /file.json",
        ".hidden",
        "../outside.json",
        "/etc/passwd",
        r"\\?\C:\Windows\System32",
    ] {
        assert!(
            resolver.resolve(Path::new(bad)).is_err(),
            "I10 violated: unsafe path `{bad}` was not rejected"
        );
    }
}
