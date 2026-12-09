//! Encrypted on-disk store for captured session cookies.
//!
//! This is the broker-less fallback required by the self-hosted profile: when no
//! Basil broker is running (always the case on Windows, and typical on a
//! workstation) captured cookies still need a durable home. The store keeps a
//! single JSON file mapping a `(provider, account_id, user_id)` key to an
//! authenticated ciphertext of the cookie jar plus a little plaintext metadata.
//!
//! # Encryption
//!
//! Cookie jars are sealed with XChaCha20-Poly1305 (pure-Rust `chacha20poly1305`)
//! using a random 192-bit nonce per record. This is authenticated encryption with
//! associated data, equivalent in guarantees to the Fernet scheme the roadmap
//! sketches, but with no native/OpenSSL build dependency — the wider workspace is
//! deliberately OpenSSL-free (F3 selected `aws-lc-rs`). The 256-bit master key is
//! resolved from [`MasterKeySource`]:
//!
//! - [`MasterKeySource::Keyring`] — the OS keyring entry `nexus-zt/master-key`,
//!   generated (base64) on first use. On a host with no keyring backend this
//!   yields a typed [`StoreError::StoreUnavailable`] rather than a panic.
//! - [`MasterKeySource::File`] — a key file, generated (with restrictive
//!   permissions on Unix) on first use so a temp dir works in tests.
//!
//! All operations are async-safe (`tokio::sync::Mutex` serialises the
//! read-modify-write of the JSON file) and use `tokio::fs`; no path unwraps,
//! expects, or panics.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use chacha20poly1305::aead::{Aead, KeyInit, OsRng};
use chacha20poly1305::{Key, XChaCha20Poly1305, XNonce};
use nexus_core::config::MasterKeySource;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use crate::error::{StoreError, StoreResult};

/// Service name used for the OS-keyring master-key entry.
const KEYRING_SERVICE: &str = "nexus-zt";
/// Account name used for the OS-keyring master-key entry.
const KEYRING_ACCOUNT: &str = "master-key";

/// One captured session, as persisted on disk.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CaptureRecord {
    /// Provider the session belongs to (e.g. a model provider id).
    pub provider: String,
    /// Account identifier within the provider.
    pub account_id: String,
    /// End user the session was captured for.
    pub user_id: String,
    /// Raw cookie-jar bytes (encrypted at rest).
    pub cookies: Vec<u8>,
    /// Optional user-agent string captured alongside the cookies.
    pub user_agent: Option<String>,
    /// Unix timestamp (seconds) at which the session was captured.
    pub captured_at: f64,
}

/// Plaintext metadata for a captured session (never includes cookies).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CaptureMetadata {
    /// Provider the session belongs to (e.g. `claude-web`).
    pub provider: String,
    /// Account identifier within the provider.
    pub account_id: String,
    /// End user the session was captured for.
    pub user_id: String,
    /// Optional user-agent string captured alongside the cookies.
    pub user_agent: Option<String>,
    /// Unix timestamp (seconds) at which the session was captured.
    pub captured_at: f64,
}

/// The on-disk representation: a map of composite key to stored entry.
#[derive(Debug, Default, Serialize, Deserialize)]
struct StoreFile {
    entries: BTreeMap<String, StoredEntry>,
}

#[derive(Debug, Serialize, Deserialize)]
struct StoredEntry {
    /// Base64 of `nonce (24 bytes) || ciphertext`.
    sealed: String,
    #[serde(default)]
    provider: String,
    #[serde(default)]
    account_id: String,
    #[serde(default)]
    user_id: String,
    user_agent: Option<String>,
    captured_at: f64,
}

/// Build the composite key for a `(provider, account_id, user_id)` triple.
///
/// Each field is length-prefixed so distinct triples cannot collide regardless
/// of separator characters inside the field values.
fn composite_key(provider: &str, account_id: &str, user_id: &str) -> String {
    fn enc(field: &str) -> String {
        format!("{}:{field}", field.len())
    }
    format!("{}{}{}", enc(provider), enc(account_id), enc(user_id))
}

/// An encrypted, file-backed capture store.
pub struct CaptureStore {
    cipher: XChaCha20Poly1305,
    path: PathBuf,
    write_lock: Mutex<()>,
}

impl std::fmt::Debug for CaptureStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CaptureStore")
            .field("path", &self.path)
            .finish_non_exhaustive()
    }
}

impl CaptureStore {
    /// Open (or create) a store at `path`, resolving the master key from `source`.
    ///
    /// # Errors
    ///
    /// Returns a typed [`StoreError`] when the key source is unavailable
    /// ([`StoreError::StoreUnavailable`]), the key material is invalid
    /// ([`StoreError::InvalidKey`]), or the parent directory cannot be created.
    pub fn open(path: impl Into<PathBuf>, source: &MasterKeySource) -> StoreResult<Self> {
        let path = path.into();
        let key_bytes = resolve_master_key(source)?;
        let key = Key::from_slice(&key_bytes);
        let cipher = XChaCha20Poly1305::new(key);
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() && !parent.exists() {
                std::fs::create_dir_all(parent).map_err(|source| StoreError::Io {
                    path: parent.to_path_buf(),
                    source,
                })?;
            }
        }
        Ok(Self {
            cipher,
            path,
            write_lock: Mutex::new(()),
        })
    }

    /// The path of the backing file.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Persist (insert or replace) a captured session.
    ///
    /// # Errors
    ///
    /// Returns a typed [`StoreError`] if the file cannot be read, written, or
    /// parsed.
    pub async fn put(&self, record: CaptureRecord) -> StoreResult<()> {
        let _guard = self.write_lock.lock().await;
        let mut file = self.read_file().await?;
        let key = composite_key(&record.provider, &record.account_id, &record.user_id);
        let sealed = self.seal(&record.cookies)?;
        file.entries.insert(
            key,
            StoredEntry {
                sealed,
                provider: record.provider,
                account_id: record.account_id,
                user_id: record.user_id,
                user_agent: record.user_agent,
                captured_at: record.captured_at,
            },
        );
        self.write_file(&file).await
    }

    /// Load a captured session by its `(provider, account_id, user_id)` triple.
    ///
    /// Returns `Ok(None)` when no entry exists. A tampered ciphertext yields
    /// [`StoreError::Decrypt`].
    ///
    /// # Errors
    ///
    /// Returns a typed [`StoreError`] if the file cannot be read/parsed or the
    /// ciphertext fails to authenticate.
    pub async fn get(
        &self,
        provider: &str,
        account_id: &str,
        user_id: &str,
    ) -> StoreResult<Option<CaptureRecord>> {
        let file = self.read_file().await?;
        let key = composite_key(provider, account_id, user_id);
        let Some(entry) = file.entries.get(&key) else {
            return Ok(None);
        };
        let cookies = self.open_sealed(&entry.sealed)?;
        Ok(Some(CaptureRecord {
            provider: provider.to_owned(),
            account_id: account_id.to_owned(),
            user_id: user_id.to_owned(),
            cookies,
            user_agent: entry.user_agent.clone(),
            captured_at: entry.captured_at,
        }))
    }

    /// List plaintext metadata for every captured session in the store.
    ///
    /// # Errors
    ///
    /// Returns a typed [`StoreError`] if the store file cannot be read or parsed.
    pub async fn list_metadata(&self) -> StoreResult<Vec<CaptureMetadata>> {
        let file = self.read_file().await?;
        let mut out: Vec<CaptureMetadata> = file
            .entries
            .into_values()
            .filter(|e| !e.provider.is_empty())
            .map(|e| CaptureMetadata {
                provider: e.provider,
                account_id: e.account_id,
                user_id: e.user_id,
                user_agent: e.user_agent,
                captured_at: e.captured_at,
            })
            .collect();
        out.sort_by(|a, b| {
            b.captured_at
                .partial_cmp(&a.captured_at)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        Ok(out)
    }

    /// Find and decrypt the most recently captured session matching `provider`
    /// (and optionally `account_id` / `user_id`).
    ///
    /// # Errors
    ///
    /// Returns a typed [`StoreError`] if the store file cannot be read or the
    /// matching ciphertext fails to authenticate.
    pub async fn find_latest_for_provider(
        &self,
        provider: &str,
        account_id: Option<&str>,
        user_id: Option<&str>,
    ) -> StoreResult<Option<CaptureRecord>> {
        let file = self.read_file().await?;
        let best = file
            .entries
            .into_values()
            .filter(|e| e.provider == provider)
            .filter(|e| account_id.is_none_or(|a| e.account_id == a))
            .filter(|e| user_id.is_none_or(|u| e.user_id == u))
            .max_by(|a, b| {
                a.captured_at
                    .partial_cmp(&b.captured_at)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });

        let Some(entry) = best else {
            return Ok(None);
        };
        let cookies = self.open_sealed(&entry.sealed)?;
        Ok(Some(CaptureRecord {
            provider: entry.provider,
            account_id: entry.account_id,
            user_id: entry.user_id,
            cookies,
            user_agent: entry.user_agent,
            captured_at: entry.captured_at,
        }))
    }

    /// Delete a captured session, returning whether an entry was removed.
    ///
    /// # Errors
    ///
    /// Returns a typed [`StoreError`] if the file cannot be read or written.
    pub async fn delete(
        &self,
        provider: &str,
        account_id: &str,
        user_id: &str,
    ) -> StoreResult<bool> {
        let _guard = self.write_lock.lock().await;
        let mut file = self.read_file().await?;
        let key = composite_key(provider, account_id, user_id);
        let removed = file.entries.remove(&key).is_some();
        if removed {
            self.write_file(&file).await?;
        }
        Ok(removed)
    }

    fn seal(&self, plaintext: &[u8]) -> StoreResult<String> {
        use base64::Engine;
        let mut nonce_bytes = [0u8; 24];
        OsRng.fill_bytes(&mut nonce_bytes);
        let nonce = XNonce::from_slice(&nonce_bytes);
        let ciphertext = self
            .cipher
            .encrypt(nonce, plaintext)
            .map_err(|_| StoreError::Encrypt)?;
        let mut combined = Vec::with_capacity(24 + ciphertext.len());
        combined.extend_from_slice(&nonce_bytes);
        combined.extend_from_slice(&ciphertext);
        Ok(base64::engine::general_purpose::STANDARD.encode(combined))
    }

    fn open_sealed(&self, sealed: &str) -> StoreResult<Vec<u8>> {
        use base64::Engine;
        let combined = base64::engine::general_purpose::STANDARD
            .decode(sealed.as_bytes())
            .map_err(|_| StoreError::Decrypt)?;
        if combined.len() < 24 {
            return Err(StoreError::Decrypt);
        }
        let (nonce_bytes, ciphertext) = combined.split_at(24);
        let nonce = XNonce::from_slice(nonce_bytes);
        self.cipher
            .decrypt(nonce, ciphertext)
            .map_err(|_| StoreError::Decrypt)
    }

    async fn read_file(&self) -> StoreResult<StoreFile> {
        match tokio::fs::read(&self.path).await {
            Ok(bytes) if bytes.is_empty() => Ok(StoreFile::default()),
            Ok(bytes) => {
                serde_json::from_slice(&bytes).map_err(|err| StoreError::Corrupt(err.to_string()))
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(StoreFile::default()),
            Err(source) => Err(StoreError::Io {
                path: self.path.clone(),
                source,
            }),
        }
    }

    async fn write_file(&self, file: &StoreFile) -> StoreResult<()> {
        let bytes = serde_json::to_vec(file).map_err(|err| StoreError::Corrupt(err.to_string()))?;
        tokio::fs::write(&self.path, bytes)
            .await
            .map_err(|source| StoreError::Io {
                path: self.path.clone(),
                source,
            })
    }
}

/// Resolve a 32-byte master key from `source`.
fn resolve_master_key(source: &MasterKeySource) -> StoreResult<[u8; 32]> {
    let encoded = match source {
        MasterKeySource::Keyring => keyring_key()?,
        MasterKeySource::File(path) => file_key(path)?,
    };
    decode_key(&encoded)
}

/// Decode a base64-encoded 32-byte key.
fn decode_key(encoded: &str) -> StoreResult<[u8; 32]> {
    use base64::Engine;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded.trim().as_bytes())
        .map_err(|_| StoreError::InvalidKey)?;
    let arr: [u8; 32] = bytes.try_into().map_err(|_| StoreError::InvalidKey)?;
    Ok(arr)
}

/// Generate a fresh base64-encoded 256-bit key.
fn generate_key() -> String {
    use base64::Engine;
    let mut key = [0u8; 32];
    OsRng.fill_bytes(&mut key);
    base64::engine::general_purpose::STANDARD.encode(key)
}

/// Fetch the master key from the OS keyring, generating one on first use.
fn keyring_key() -> StoreResult<String> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_ACCOUNT)
        .map_err(|err| StoreError::StoreUnavailable(err.to_string()))?;
    match entry.get_password() {
        Ok(key) => Ok(key),
        Err(keyring::Error::NoEntry) => {
            let key = generate_key();
            entry
                .set_password(&key)
                .map_err(|err| StoreError::StoreUnavailable(err.to_string()))?;
            Ok(key)
        }
        Err(err) => Err(StoreError::StoreUnavailable(err.to_string())),
    }
}

/// Fetch the master key from a file, generating one on first use.
fn file_key(path: &Path) -> StoreResult<String> {
    match std::fs::read_to_string(path) {
        Ok(key) => Ok(key.trim().to_owned()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            let key = generate_key();
            if let Some(parent) = path.parent() {
                if !parent.as_os_str().is_empty() && !parent.exists() {
                    std::fs::create_dir_all(parent).map_err(|source| StoreError::Io {
                        path: parent.to_path_buf(),
                        source,
                    })?;
                }
            }
            std::fs::write(path, &key).map_err(|source| StoreError::Io {
                path: path.to_path_buf(),
                source,
            })?;
            restrict_permissions(path);
            Ok(key)
        }
        Err(source) => Err(StoreError::Io {
            path: path.to_path_buf(),
            source,
        }),
    }
}

/// Best-effort tightening of key-file permissions on Unix; a no-op elsewhere.
#[cfg(unix)]
fn restrict_permissions(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
}

#[cfg(not(unix))]
fn restrict_permissions(_path: &Path) {}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(provider: &str, account: &str, user: &str, cookies: &[u8]) -> CaptureRecord {
        CaptureRecord {
            provider: provider.to_owned(),
            account_id: account.to_owned(),
            user_id: user.to_owned(),
            cookies: cookies.to_vec(),
            user_agent: Some("UA/1.0".to_owned()),
            captured_at: 1_700_000_000.0,
        }
    }

    #[tokio::test]
    async fn put_then_get_roundtrips_with_file_key() {
        let dir = tempfile::tempdir().expect("temp dir");
        let key_path = dir.path().join("master.key");
        let store_path = dir.path().join("sessions.json");
        let store =
            CaptureStore::open(&store_path, &MasterKeySource::File(key_path)).expect("open store");

        store
            .put(record("deepseek", "acct-1", "user-1", b"cookie-jar-bytes"))
            .await
            .expect("put should succeed");

        let loaded = store
            .get("deepseek", "acct-1", "user-1")
            .await
            .expect("get should succeed")
            .expect("record should exist");
        assert_eq!(loaded.cookies, b"cookie-jar-bytes");
        assert_eq!(loaded.user_agent.as_deref(), Some("UA/1.0"));
    }

    #[tokio::test]
    async fn get_missing_returns_none() {
        let dir = tempfile::tempdir().expect("temp dir");
        let store = CaptureStore::open(
            dir.path().join("sessions.json"),
            &MasterKeySource::File(dir.path().join("master.key")),
        )
        .expect("open store");
        assert!(store
            .get("p", "a", "u")
            .await
            .expect("get should succeed")
            .is_none());
    }

    #[tokio::test]
    async fn cookies_are_encrypted_at_rest() {
        let dir = tempfile::tempdir().expect("temp dir");
        let store_path = dir.path().join("sessions.json");
        let store = CaptureStore::open(
            &store_path,
            &MasterKeySource::File(dir.path().join("master.key")),
        )
        .expect("open store");
        store
            .put(record("p", "a", "u", b"PLAINTEXT-SECRET"))
            .await
            .expect("put");

        let raw = std::fs::read_to_string(&store_path).expect("store file should exist");
        assert!(!raw.contains("PLAINTEXT-SECRET"));
    }

    #[tokio::test]
    async fn delete_removes_entry() {
        let dir = tempfile::tempdir().expect("temp dir");
        let store = CaptureStore::open(
            dir.path().join("sessions.json"),
            &MasterKeySource::File(dir.path().join("master.key")),
        )
        .expect("open store");
        store.put(record("p", "a", "u", b"x")).await.expect("put");
        assert!(store.delete("p", "a", "u").await.expect("delete"));
        assert!(!store.delete("p", "a", "u").await.expect("delete again"));
    }

    #[tokio::test]
    async fn wrong_key_file_cannot_decrypt() {
        let dir = tempfile::tempdir().expect("temp dir");
        let store_path = dir.path().join("sessions.json");
        let key_a = dir.path().join("a.key");
        let store_a =
            CaptureStore::open(&store_path, &MasterKeySource::File(key_a)).expect("store a");
        store_a
            .put(record("p", "a", "u", b"secret"))
            .await
            .expect("put");

        // Reopen with a different key file: decryption must fail typed.
        let key_b = dir.path().join("b.key");
        std::fs::write(&key_b, generate_key()).expect("write key b");
        let store_b =
            CaptureStore::open(&store_path, &MasterKeySource::File(key_b)).expect("store b");
        let err = store_b
            .get("p", "a", "u")
            .await
            .expect_err("wrong key must fail");
        assert!(matches!(err, StoreError::Decrypt));
    }

    #[tokio::test]
    async fn tampered_ciphertext_is_rejected() {
        let dir = tempfile::tempdir().expect("temp dir");
        let store_path = dir.path().join("sessions.json");
        let store = CaptureStore::open(
            &store_path,
            &MasterKeySource::File(dir.path().join("master.key")),
        )
        .expect("open store");
        store.put(record("p", "a", "u", b"x")).await.expect("put");

        // Corrupt the file contents; authentication must reject it.
        std::fs::write(&store_path, b"{\"entries\": {}}").expect("overwrite");
        // Now craft an entry whose sealed blob is valid base64 but too short.
        std::fs::write(
            &store_path,
            br#"{"entries":{"1:p1:a1:u":{"sealed":"AAAA","user_agent":null,"captured_at":0.0}}}"#,
        )
        .expect("overwrite");
        let err = store
            .get("p", "a", "u")
            .await
            .expect_err("short sealed blob must fail");
        assert!(matches!(err, StoreError::Decrypt));
    }

    #[test]
    fn keyring_source_resolves_to_typed_result_without_backend() {
        // On a headless CI host with no keyring backend this is StoreUnavailable;
        // on a desktop it may succeed. Either way it must be a typed Result and
        // never panic.
        if let Ok(encoded) = resolve_master_key(&MasterKeySource::Keyring) {
            assert_eq!(encoded.len(), 32);
        }
    }

    #[test]
    fn generated_key_is_a_valid_32_byte_key() {
        let decoded = decode_key(&generate_key()).expect("generated key should decode");
        assert_eq!(decoded.len(), 32);
    }
}
