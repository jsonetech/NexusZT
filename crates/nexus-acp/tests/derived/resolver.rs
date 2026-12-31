use nexus_acp::safe_resolver::{SafeFileError, SafeFileResolver};
use std::path::Path;

/// Invariant claimed by `write_atomically`: every symlink is rejected *as a
/// symlink*, because any other error falls back to the unchecked path.
#[test]
fn hidden_symlink_is_reported_as_symlink() {
    let root = std::env::temp_dir().join(format!("nx-derived-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("target"), b"x").unwrap();
    let link = root.join(".state.json");
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink(root.join("target"), &link).unwrap();
    let got = SafeFileResolver::new(&root)
        .unwrap()
        .resolve(Path::new(".state.json"));
    std::fs::remove_dir_all(&root).unwrap();
    assert!(
        matches!(got, Err(SafeFileError::SymlinkRejected(_))),
        "got {got:?}"
    );
}
