// SPDX-License-Identifier: Apache-2.0
//! The receipt signing key: created once, kept private, shared by concurrent first starts.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use nexus_acp_nexus::signing_key::{
    load_or_create_signer, load_signer, signing_key_path, trusted_public_key, SigningKeyError,
    SIGNING_KEY_FILE,
};

fn scratch(label: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "nexus-acp-nexus-{label}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn the_key_is_created_once_stored_and_reloaded() {
    let dir = scratch("create");
    assert!(load_signer(&dir).unwrap().is_none());
    assert_eq!(trusted_public_key(&dir).unwrap(), None);

    let first = load_or_create_signer(&dir).unwrap();
    let second = load_or_create_signer(&dir).unwrap();
    assert_eq!(first.public_key_bytes(), second.public_key_bytes());
    assert_eq!(
        trusted_public_key(&dir).unwrap(),
        Some(first.public_key_bytes())
    );

    let stored = std::fs::read_to_string(signing_key_path(&dir)).unwrap();
    assert_eq!(stored.trim().len(), 64, "a 32-byte seed as hex");
    assert!(stored.trim().bytes().all(|b| b.is_ascii_hexdigit()));

    let files: Vec<OsString> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(
        files,
        vec![OsString::from(SIGNING_KEY_FILE)],
        "no temporary file may be left behind"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn a_new_key_file_is_private_to_its_owner() {
    use std::os::unix::fs::PermissionsExt;

    let dir = scratch("private");
    load_or_create_signer(&dir).unwrap();
    let mode = std::fs::metadata(signing_key_path(&dir))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600);
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn a_key_file_left_readable_by_an_older_version_is_restricted_when_loaded() {
    use std::os::unix::fs::PermissionsExt;

    let dir = scratch("legacy");
    std::fs::create_dir_all(&dir).unwrap();
    let path = signing_key_path(&dir);
    // What `--setup` used to write: the hex seed without a newline, default permissions.
    std::fs::write(&path, "07".repeat(32)).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();

    let signer = load_signer(&dir).unwrap().expect("the key exists");
    let mode = std::fs::metadata(&path).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    assert_eq!(
        load_signer(&dir).unwrap().unwrap().public_key_bytes(),
        signer.public_key_bytes(),
        "restricting the permissions must not change the key"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_unusable_key_file_is_an_error_and_is_never_overwritten() {
    for (label, contents) in [
        ("garbage", "not hex at all"),
        ("short", "abcd"),
        ("empty", ""),
    ] {
        let dir = scratch(label);
        std::fs::create_dir_all(&dir).unwrap();
        let path = signing_key_path(&dir);
        std::fs::write(&path, contents).unwrap();

        assert!(
            matches!(
                load_or_create_signer(&dir),
                Err(SigningKeyError::Malformed { .. })
            ),
            "{label}"
        );
        assert!(
            matches!(
                trusted_public_key(&dir),
                Err(SigningKeyError::Malformed { .. })
            ),
            "{label}"
        );
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            contents,
            "{label}: a key file that cannot be read must be left alone"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn concurrent_first_starts_end_up_with_the_same_key() {
    let dir = scratch("race");
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let dir = dir.clone();
            std::thread::spawn(move || load_or_create_signer(&dir).unwrap().public_key_bytes())
        })
        .collect();
    let keys: BTreeSet<[u8; 32]> = handles
        .into_iter()
        .map(|handle| handle.join().unwrap())
        .collect();

    assert_eq!(keys.len(), 1, "every process must use the same key");
    assert_eq!(trusted_public_key(&dir).unwrap(), keys.into_iter().next());
    let _ = std::fs::remove_dir_all(&dir);
}
