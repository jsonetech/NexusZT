//! Key custody seam: `KmsKeyProvider` with a local-file implementation today
//! and a documented HSM/KMS adapter contract (F5, BLUEPRINT v3.0 §10.4).
//!
//! The trait deliberately has **no `export_private_key` or `read_key` method**.
//! A KMS/HSM adapter can therefore keep the private key non-extractable inside
//! hardware and only expose `sign`, `public_key_bytes`, `key_id` and `destroy`.
//! `LocalFileKms` is the development/single-node implementation: it stores a
//! 32-byte Ed25519 seed in a private file, never replaces an existing key, and
//! zeroizes its in-memory copy on [`KmsKeyProvider::destroy`].
//!
//! # HSM / KMS adapter contract
//!
//! A production adapter must satisfy:
//!
//! 1. **Non-extractable key**: created with `extractable = false` (PKCS#11
//!    `CKA_EXTRACTABLE = CK_FALSE`, or the KMS equivalent). Only `sign` is
//!    exposed; there is no API that returns the private key bytes.
//! 2. **Distinct credentials**: the application role can sign and read the
//!    public key, but cannot delete keys, change key policies, or shorten
//!    retention. A separate custodian/admin identity controls destruction.
//! 3. **Signing**: Ed25519 (`Ed25519ReceiptSigner`-compatible, RFC 8032) over
//!    the exact message bytes, returning a 64-byte signature; no local hashing
//!    or truncation. Reject an unknown `logical_id` (never create one inside
//!    `sign`).
//! 4. **Audit and attestation**: every `sign` and `destroy` call is logged in
//!    the KMS/HSM audit trail with key id, caller identity and timestamp;
//!    key creation carries a hardware attestation where available.
//! 5. **Destruction**: `destroy` schedules key deletion under the custodian's
//!    dual-control policy. For compliance-retained tenants, cryptographic
//!    erasure must respect legal hold: destroying a signing key makes future
//!    seals impossible and breaks trust in new bundles, while destroying a
//!    tenant *data* key is the GDPR crypto-shredding operation.
//! 6. **No fake cloud credentials**: configuration comes from the deployment
//!    environment, never from a committed file. This module performs no network
//!    calls and does not invent AWS/GCP/Azure credentials.

use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use nexus_acp::receipt::decode_hex;
use nexus_crypto::Ed25519ReceiptSigner;

/// Errors from key custody operations.
#[derive(Debug, thiserror::Error)]
pub enum KeyCustodyError {
    /// The key file or directory could not be read or written.
    #[error("key custody I/O: {0}")]
    Io(#[from] io::Error),
    /// A stored key is not 32 hex-encoded bytes.
    #[error("key custody material is malformed: {0}")]
    Malformed(String),
    /// The HSM/KMS refused the operation.
    #[error("key custody provider refused: {0}")]
    Provider(String),
}

/// Port implemented by local files today and by HSM/KMS adapters in production.
///
/// There is intentionally no method to read or export the private key.
pub trait KmsKeyProvider: Send + Sync {
    /// Human-readable name of the implementation (for diagnostics and audit).
    fn provider_name(&self) -> &'static str;

    /// Stable identifier of the key behind `logical_id`.
    ///
    /// # Errors
    ///
    /// Returns [`KeyCustodyError`] when the key cannot be resolved.
    fn key_id(&self, logical_id: &str) -> Result<String, KeyCustodyError>;

    /// 32-byte Ed25519 public key of `logical_id`.
    ///
    /// # Errors
    ///
    /// Returns [`KeyCustodyError`] when the key cannot be resolved.
    fn public_key_bytes(&self, logical_id: &str) -> Result<[u8; 32], KeyCustodyError>;

    /// Produces a 64-byte Ed25519 signature over the exact `message` bytes.
    ///
    /// # Errors
    ///
    /// Returns [`KeyCustodyError`] when signing fails or `logical_id` is unknown.
    fn sign(&self, logical_id: &str, message: &[u8]) -> Result<[u8; 64], KeyCustodyError>;

    /// Destroys the key material behind `logical_id` (crypto-shredding).
    ///
    /// # Errors
    ///
    /// Returns [`KeyCustodyError`] when destruction fails.
    fn destroy(&self, logical_id: &str) -> Result<(), KeyCustodyError>;
}

/// Local-file implementation of [`KmsKeyProvider`]: one private hex seed file
/// per logical key id under `directory`.
///
/// This is a development/single-node custody seam, **not** HSM-grade custody.
pub struct LocalFileKms {
    directory: PathBuf,
    seeds: Mutex<std::collections::HashMap<String, [u8; 32]>>,
    next_temp: AtomicU64,
}

impl LocalFileKms {
    /// Opens (creating if needed) the local key directory.
    ///
    /// # Errors
    ///
    /// Returns [`KeyCustodyError::Io`] if the directory cannot be created.
    pub fn new(directory: impl Into<PathBuf>) -> Result<Self, KeyCustodyError> {
        let directory = directory.into();
        fs::create_dir_all(&directory)?;
        Ok(Self {
            directory,
            seeds: Mutex::new(std::collections::HashMap::new()),
            next_temp: AtomicU64::new(0),
        })
    }

    fn path(&self, logical_id: &str) -> Result<PathBuf, KeyCustodyError> {
        if logical_id.is_empty()
            || logical_id.len() > 128
            || !logical_id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
        {
            return Err(KeyCustodyError::Provider(format!(
                "unsafe logical key id {logical_id:?}"
            )));
        }
        Ok(self.directory.join(format!("{logical_id}.ed25519.hex")))
    }

    fn load_or_create(&self, logical_id: &str) -> Result<Ed25519ReceiptSigner, KeyCustodyError> {
        let path = self.path(logical_id)?;
        let mut seeds = self
            .seeds
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let seed = if let Some(seed) = seeds.get(logical_id) {
            *seed
        } else {
            let seed = match fs::read_to_string(&path) {
                Ok(text) => parse_seed(&text)?,
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    let (seed, _) = Ed25519ReceiptSigner::generate_with_seed()
                        .map_err(|error| KeyCustodyError::Provider(error.to_string()))?;
                    match publish_seed(&path, &seed, &self.next_temp) {
                        Ok(()) => seed,
                        // Another process created the key first: use theirs.
                        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                            parse_seed(&fs::read_to_string(&path)?)?
                        }
                        Err(error) => return Err(error.into()),
                    }
                }
                Err(error) => return Err(error.into()),
            };
            seeds.insert(logical_id.to_owned(), seed);
            seed
        };
        Ok(Ed25519ReceiptSigner::from_bytes(&seed))
    }
}

fn parse_seed(text: &str) -> Result<[u8; 32], KeyCustodyError> {
    let bytes =
        decode_hex(text.trim()).map_err(|error| KeyCustodyError::Malformed(error.to_string()))?;
    bytes.try_into().map_err(|v: Vec<u8>| {
        KeyCustodyError::Malformed(format!("expected 32 bytes, got {}", v.len()))
    })
}

/// Publishes a seed once, with private permissions and no half-written key.
fn publish_seed(path: &Path, seed: &[u8; 32], counter: &AtomicU64) -> io::Result<()> {
    let mut temp_name = path
        .file_name()
        .map(OsString::from)
        .unwrap_or_else(|| OsString::from("key.hex"));
    temp_name.push(format!(
        ".{}.{}.tmp",
        std::process::id(),
        counter.fetch_add(1, Ordering::Relaxed)
    ));
    let temp = path.with_file_name(temp_name);
    let _ = fs::remove_file(&temp);
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let contents = nexus_acp::encode_hex(seed);
    let result = (|| {
        let mut file = options.open(&temp)?;
        file.write_all(contents.as_bytes())?;
        file.sync_all()?;
        match fs::hard_link(&temp, path) {
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Err(error),
            Err(_) => {
                let mut direct = OpenOptions::new();
                direct.write(true).create_new(true);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt;
                    direct.mode(0o600);
                }
                let mut file = direct.open(path)?;
                file.write_all(contents.as_bytes())?;
                file.sync_all()
            }
            Ok(()) => Ok(()),
        }
    })();
    let _ = fs::remove_file(&temp);
    result
}

impl KmsKeyProvider for LocalFileKms {
    fn provider_name(&self) -> &'static str {
        "local-file"
    }

    fn key_id(&self, logical_id: &str) -> Result<String, KeyCustodyError> {
        let signer = self.load_or_create(logical_id)?;
        Ok(nexus_acp::encode_hex(&Sha256::digest(signer.public_key_bytes()))[..16].to_owned())
    }

    fn public_key_bytes(&self, logical_id: &str) -> Result<[u8; 32], KeyCustodyError> {
        Ok(self.load_or_create(logical_id)?.public_key_bytes())
    }

    fn sign(&self, logical_id: &str, message: &[u8]) -> Result<[u8; 64], KeyCustodyError> {
        Ok(self.load_or_create(logical_id)?.sign(message))
    }

    fn destroy(&self, logical_id: &str) -> Result<(), KeyCustodyError> {
        let path = self.path(logical_id)?;
        let mut seeds = self
            .seeds
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(mut seed) = seeds.remove(logical_id) {
            seed.fill(0);
        }
        if path.exists() {
            // Overwrite before unlinking so a free-page copy is less likely.
            let len = fs::metadata(&path)?.len();
            let mut file = OpenOptions::new().write(true).open(&path)?;
            file.write_all(&vec![0u8; len as usize])?;
            file.sync_all()?;
            drop(file);
            fs::remove_file(&path)?;
        }
        Ok(())
    }
}

use sha2::{Digest, Sha256};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_local_kms_signs_verifies_and_never_replaces_an_existing_key() {
        let dir = std::env::temp_dir().join(format!(
            "nexus-kms-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0)
        ));
        let _ = fs::remove_dir_all(&dir);
        let provider = LocalFileKms::new(&dir).expect("kms");
        assert_eq!(provider.provider_name(), "local-file");
        let public = provider.public_key_bytes("tenant-a").expect("public key");
        let key_id = provider.key_id("tenant-a").expect("key id");
        assert_eq!(key_id.len(), 16);
        let signature = provider.sign("tenant-a", b"checkpoint note").expect("sign");
        nexus_crypto::verify_ed25519_receipt(&public, b"checkpoint note", &signature)
            .expect("signature verifies");
        let other = provider.public_key_bytes("tenant-b").expect("other key");
        assert_ne!(public, other, "logical ids get distinct keys");
        assert_eq!(
            provider.public_key_bytes("tenant-a").expect("same key"),
            public,
            "an existing key is never replaced"
        );

        provider.destroy("tenant-a").expect("destroy");
        assert!(!provider.path("tenant-a").expect("path").exists());
        let rotated = provider.public_key_bytes("tenant-a").expect("new key");
        assert_ne!(rotated, public, "destroyed key is not reused");
        assert!(provider.sign("../escape", b"x").is_err());
        let _ = fs::remove_dir_all(&dir);
    }
}
