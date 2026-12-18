// SPDX-License-Identifier: Apache-2.0
//! The receipt signing key of the ACP proxy: where it lives, how it is created, and how
//! the gateway learns which public key to trust.
//!
//! The key is a 32-byte Ed25519 seed stored as hex in [`SIGNING_KEY_FILE`] inside the ACP
//! state directory. It is created on first use (`nexus-gateway --setup`, `nexus-gateway acp`
//! or `nexus-acp-proxy`) with owner-only permissions on Unix; on Windows the file inherits
//! the ACL of the user profile it lives in.
//!
//! A key that was never stored cannot be trusted later, because nothing would say which
//! public key is "ours", so there is deliberately no ephemeral-key mode.

use std::error::Error;
use std::ffi::OsString;
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use nexus_acp::{decode_hex, encode_hex};
use nexus_crypto::{CryptoError, Ed25519ReceiptSigner};

/// File name of the receipt signing key inside the ACP state directory.
pub const SIGNING_KEY_FILE: &str = "acp-signing-key.hex";

/// Why the receipt signing key could not be loaded or created.
#[derive(Debug)]
pub enum SigningKeyError {
    /// Reading, writing or publishing the key file failed.
    Io {
        /// The key file.
        path: PathBuf,
        /// The underlying error.
        source: io::Error,
    },
    /// The key file exists but does not hold a hex-encoded 32-byte seed.
    Malformed {
        /// The key file.
        path: PathBuf,
        /// What is wrong with it.
        reason: String,
    },
    /// The operating system could not supply random bytes for a new key.
    Generate(CryptoError),
}

impl fmt::Display for SigningKeyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => {
                write!(
                    f,
                    "cannot use the signing key file {}: {source}",
                    path.display()
                )
            }
            Self::Malformed { path, reason } => write!(
                f,
                "the signing key file {} is not a valid key ({reason}); restore it from a backup, \
                 or remove it to start a new key (receipts signed with the old key will then no \
                 longer verify as trusted)",
                path.display()
            ),
            Self::Generate(err) => write!(f, "cannot generate a signing key: {err}"),
        }
    }
}

impl Error for SigningKeyError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Malformed { .. } => None,
            Self::Generate(err) => Some(err),
        }
    }
}

/// Path of the signing key file inside `state_dir`.
#[must_use]
pub fn signing_key_path(state_dir: &Path) -> PathBuf {
    state_dir.join(SIGNING_KEY_FILE)
}

/// Loads the signer stored in `state_dir`, or `None` if no key has been created yet.
///
/// On Unix a key file that group or others can access (older versions created it with the
/// default permissions) is restricted to its owner; this is best effort and never an error.
///
/// # Errors
///
/// Returns [`SigningKeyError`] if the file cannot be read or does not hold a valid seed.
pub fn load_signer(state_dir: &Path) -> Result<Option<Ed25519ReceiptSigner>, SigningKeyError> {
    load_signer_at(&signing_key_path(state_dir))
}

/// The public key a receipt must carry to count as ours: the one belonging to the key in
/// `state_dir`, or `None` if no key has been created yet.
///
/// # Errors
///
/// Returns [`SigningKeyError`] under the same conditions as [`load_signer`].
pub fn trusted_public_key(state_dir: &Path) -> Result<Option<[u8; 32]>, SigningKeyError> {
    Ok(load_signer(state_dir)?.map(|signer| signer.public_key_bytes()))
}

/// Loads the signer stored in `state_dir`, creating and storing a fresh key if there is none.
///
/// Creation is safe against concurrent first starts: the key is written to a private
/// temporary file and linked into place, so no process sees a half-written key, an existing
/// key is never overwritten, and a process that loses the race uses the winner's key.
///
/// # Errors
///
/// Returns [`SigningKeyError`] if the existing file is unusable, no key can be generated, or
/// the new key cannot be stored.
pub fn load_or_create_signer(state_dir: &Path) -> Result<Ed25519ReceiptSigner, SigningKeyError> {
    let path = signing_key_path(state_dir);
    if let Some(signer) = load_signer_at(&path)? {
        return Ok(signer);
    }

    let (seed, signer) =
        Ed25519ReceiptSigner::generate_with_seed().map_err(SigningKeyError::Generate)?;
    match publish_new_seed(&path, &seed) {
        Ok(()) => Ok(signer),
        // Another process created the key first: use theirs.
        Err(err) if err.kind() == io::ErrorKind::AlreadyExists => load_signer_at(&path)?
            .ok_or_else(|| SigningKeyError::Io {
                path: path.clone(),
                source: io::Error::new(
                    io::ErrorKind::NotFound,
                    "the signing key disappeared while it was being created",
                ),
            }),
        Err(source) => Err(SigningKeyError::Io { path, source }),
    }
}

fn load_signer_at(path: &Path) -> Result<Option<Ed25519ReceiptSigner>, SigningKeyError> {
    let raw = match fs::read_to_string(path) {
        Ok(raw) => raw,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(source) => {
            return Err(SigningKeyError::Io {
                path: path.to_owned(),
                source,
            })
        }
    };

    let malformed = |reason: String| SigningKeyError::Malformed {
        path: path.to_owned(),
        reason,
    };
    let bytes = decode_hex(raw.trim()).map_err(|err| malformed(err.to_string()))?;
    let seed: [u8; 32] = bytes.try_into().map_err(|bytes: Vec<u8>| {
        malformed(format!(
            "expected a 32-byte seed (64 hex characters), found {} bytes",
            bytes.len()
        ))
    })?;

    restrict_to_owner(path);
    Ok(Some(Ed25519ReceiptSigner::from_bytes(&seed)))
}

/// Stores `seed` at `path` without ever replacing an existing file (`AlreadyExists`).
fn publish_new_seed(path: &Path, seed: &[u8; 32]) -> io::Result<()> {
    publish_with(path, seed, hard_link)
}

fn hard_link(original: &Path, link: &Path) -> io::Result<()> {
    fs::hard_link(original, link)
}

/// [`publish_new_seed`] with the way the finished file is put in place made explicit, so that
/// the fallback for file systems without hard links can be exercised by a test.
fn publish_with(
    path: &Path,
    seed: &[u8; 32],
    link: impl FnOnce(&Path, &Path) -> io::Result<()>,
) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let contents = format!("{}\n", encode_hex(seed));

    // Unique per process and per call, so concurrent first starts, in one process or in
    // several, never write to the same temporary file.
    static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);
    let mut temp_name = path
        .file_name()
        .map(OsString::from)
        .unwrap_or_else(|| OsString::from(SIGNING_KEY_FILE));
    temp_name.push(format!(
        ".{}.{}.tmp",
        std::process::id(),
        NEXT_TEMP.fetch_add(1, Ordering::Relaxed)
    ));
    let temp = path.with_file_name(temp_name);

    // A leftover from a crashed run with the same name must not be reused: it may have looser
    // permissions than the ones set below.
    let _ = fs::remove_file(&temp);
    let published =
        write_private_file(&temp, contents.as_bytes()).and_then(|()| match link(&temp, path) {
            // The key already exists: report it so the caller loads that one.
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => Err(err),
            // This file system cannot hard-link (FAT, some network shares): create the key in
            // place instead, still exclusively. A process that loses a race there may see the
            // file half written and report it malformed; the next start succeeds.
            Err(_) => write_private_file(path, contents.as_bytes()),
            Ok(()) => Ok(()),
        });
    let _ = fs::remove_file(&temp);
    published
}

/// Creates `path` (it must not exist), readable and writable by its owner only on Unix, and
/// flushes `contents` to disk.
fn write_private_file(path: &Path, contents: &[u8]) -> io::Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    file.write_all(contents)?;
    file.sync_all()
}

/// Takes group and other access away from `path` on Unix. Best effort: a read-only mount
/// cannot be changed, and the key is still usable.
#[cfg(unix)]
fn restrict_to_owner(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    if let Ok(metadata) = fs::metadata(path) {
        if metadata.permissions().mode() & 0o077 != 0 {
            let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
        }
    }
}

/// Windows keeps the key file under the ACL it inherits from the user profile.
#[cfg(not(unix))]
fn restrict_to_owner(_path: &Path) {}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(label: &str) -> PathBuf {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "nexus-signing-key-unit-{label}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    fn no_hard_links(_original: &Path, _link: &Path) -> io::Result<()> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "hard links are not supported here",
        ))
    }

    #[test]
    fn a_file_system_without_hard_links_still_gets_an_exclusive_key() {
        let dir = scratch("no-links");
        let path = dir.join(SIGNING_KEY_FILE);

        publish_with(&path, &[1; 32], no_hard_links).expect("the key is created in place");
        let stored = fs::read_to_string(&path).unwrap();
        assert_eq!(stored.trim(), encode_hex(&[1; 32]));

        // The key exists now: a later start must neither replace it nor report success.
        let err = publish_with(&path, &[2; 32], no_hard_links)
            .expect_err("an existing key must not be overwritten");
        assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read_to_string(&path).unwrap(), stored);

        let files = fs::read_dir(&dir).unwrap().count();
        assert_eq!(files, 1, "no temporary file may be left behind");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_error_converts_into_the_error_types_the_entry_points_return() {
        // `acp` and `--setup` return `anyhow::Result`, the proxy binary returns
        // `Box<dyn Error + Send + Sync>`: both need `Error + Send + Sync + 'static`.
        fn load(dir: &Path) -> Result<(), Box<dyn Error + Send + Sync>> {
            load_or_create_signer(dir)?;
            Ok(())
        }
        let dir = scratch("convert");
        load(&dir).expect("a fresh directory gets a key");

        fs::write(dir.join(SIGNING_KEY_FILE), "not a key\n").unwrap();
        let err = load(&dir).expect_err("an unusable key file is an error");
        assert!(
            err.to_string().contains(SIGNING_KEY_FILE),
            "the message must name the file: {err}"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_existing_key_is_reported_when_the_link_finds_it() {
        let dir = scratch("exists");
        let path = dir.join(SIGNING_KEY_FILE);
        publish_with(&path, &[1; 32], hard_link).unwrap();

        let err = publish_with(&path, &[2; 32], hard_link).expect_err("must not overwrite");
        assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(
            fs::read_to_string(&path).unwrap().trim(),
            encode_hex(&[1; 32])
        );
        let _ = fs::remove_dir_all(&dir);
    }
}
