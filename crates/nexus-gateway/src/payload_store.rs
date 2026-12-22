//! The encrypted, erasable payload sidecar of the ACP receipt log, and the
//! payload commitment the receipt carries.
//!
//! A receipt with `redaction: "hash-only"` must not hold its payload in clear
//! (audit finding H8). It holds a commitment instead:
//!
//! ```text
//! commitment = HMAC-SHA-256(salt, canonical_strict(payload))
//! ```
//!
//! (BLUEPRINT v3.0 §2: a plain hash of low-entropy data - a temperature, a
//! name, a plate - is brute-forceable; a per-record salt is not). The salt is
//! 256 random bits and lives only inside the encrypted sidecar, never in the
//! receipt: erasing the sidecar row destroys salt and payload together, and
//! the commitment left in the receipt can no longer be matched against a
//! guess.
//!
//! The sidecar is one SQLite file per tenant scope (`payloads` in the
//! blueprint's data model): the payload is sealed with ChaCha20-Poly1305
//! under the tenant's data key, following the `nexus-auth` store precedent
//! ([`SessionCipher`]). The ciphertext is bound to the tenant label and the
//! receipt id as authenticated data, so a row copied into another tenant's
//! store, or onto another receipt id, does not open. Deleting a row is the
//! erasure: `secure_delete` zeroes the freed pages and the WAL is truncated.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use nexus_acp::sha256_hex;
use nexus_auth::{AuthError, SessionCipher};
use rusqlite::{params, Connection, OptionalExtension};
use sha2::{Digest, Sha256};

use crate::tenant_scope::{TenantScope, PAYLOAD_DATA_KEY_FILE};

/// How long a process waits for another writer of the same sidecar.
const STORE_BUSY_TIMEOUT: Duration = Duration::from_secs(10);

/// Why the payload sidecar or the commitment failed.
#[derive(Debug, thiserror::Error)]
pub enum PayloadError {
    /// Reading or writing the sidecar, the key file or the directory failed.
    #[error("payload store I/O: {0}")]
    Io(#[from] io::Error),
    /// SQLite failed.
    #[error("payload store database: {0}")]
    Database(#[from] rusqlite::Error),
    /// The tenant data key is invalid, or a ciphertext did not authenticate.
    #[error("payload encryption: {0}")]
    Crypto(#[from] AuthError),
}

/// A fresh 256-bit salt, URL-safe base64: random bytes from the platform
/// CSPRNG through `nexus-auth`'s key generator. A salt is never reused.
#[must_use]
pub fn fresh_salt() -> String {
    SessionCipher::generate_key()
}

/// HMAC-SHA-256 of `message` under `salt`, lowercase hex (RFC 2104).
///
/// The blueprint's commitment formula; SHA-256 is already a dependency and
/// the construction is tested against the RFC 4231 vectors.
#[must_use]
pub fn payload_commitment(salt: &str, message: &[u8]) -> String {
    nexus_acp::encode_hex(&hmac_sha256(salt.as_bytes(), message))
}

/// HMAC-SHA-256 per RFC 2104 over `sha2`'s SHA-256.
fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    const BLOCK: usize = 64;
    let mut key_block = [0u8; BLOCK];
    if key.len() > BLOCK {
        key_block[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        key_block[..key.len()].copy_from_slice(key);
    }
    let mut inner = Sha256::new();
    let mut outer = Sha256::new();
    let mut pad = [0u8; BLOCK];
    for (slot, byte) in pad.iter_mut().zip(key_block) {
        *slot = byte ^ 0x36;
    }
    inner.update(pad);
    inner.update(message);
    let inner_digest = inner.finalize();
    for (slot, byte) in pad.iter_mut().zip(key_block) {
        *slot = byte ^ 0x5c;
    }
    outer.update(pad);
    outer.update(inner_digest);
    outer.finalize().into()
}

/// What the sidecar kept for one receipt: the salt of its commitment and the
/// canonical payload it committed to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetainedPayload {
    /// The per-record salt (inside the ciphertext, gone when the row is
    /// erased).
    pub salt: String,
    /// `canonical_strict` bytes of the payload.
    pub canonical: Vec<u8>,
}

/// The encrypted payload sidecar of one tenant scope.
pub struct PayloadStore {
    conn: Connection,
    cipher: SessionCipher,
    scope: String,
    dek_id: String,
}

impl PayloadStore {
    /// Opens (creating if needed) the sidecar of `scope` and loads its data
    /// key, creating it on first use.
    ///
    /// # Errors
    ///
    /// Returns [`PayloadError`] if the directory, the key file or the database
    /// cannot be used.
    pub fn open(scope: &TenantScope) -> Result<Self, PayloadError> {
        fs::create_dir_all(scope.directory())?;
        let (cipher, dek_id) = load_or_create_data_key(scope.directory())?;
        let conn = Connection::open(scope.payload_store_path())?;
        conn.busy_timeout(STORE_BUSY_TIMEOUT)?;
        conn.execute_batch(
            r#"
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA secure_delete = ON;
            CREATE TABLE IF NOT EXISTS payloads (
                receipt_id    TEXT PRIMARY KEY NOT NULL,
                ciphertext    TEXT NOT NULL,
                dek_id        TEXT NOT NULL,
                created_at_ms INTEGER NOT NULL
            );
            "#,
        )?;
        Ok(Self {
            conn,
            cipher,
            scope: scope.label().to_owned(),
            dek_id,
        })
    }

    /// Seals `canonical` (with `salt`) under the tenant data key, bound to
    /// `receipt_id`. An existing row for the same receipt id is left as it is.
    ///
    /// # Errors
    ///
    /// Returns [`PayloadError`] if encryption or the write fails.
    pub fn store(
        &self,
        receipt_id: &str,
        salt: &str,
        canonical: &[u8],
    ) -> Result<(), PayloadError> {
        let mut plaintext = Vec::with_capacity(salt.len() + 1 + canonical.len());
        plaintext.extend_from_slice(salt.as_bytes());
        plaintext.push(b'\n');
        plaintext.extend_from_slice(canonical);
        let ciphertext = self.cipher.encrypt(&plaintext, &[&self.scope, receipt_id]);
        // The clear payload is not needed any more: overwrite it before the
        // buffer is released.
        plaintext.fill(0);
        let ciphertext = ciphertext?;
        self.conn.execute(
            "INSERT INTO payloads (receipt_id, ciphertext, dek_id, created_at_ms) \
             VALUES (?1, ?2, ?3, ?4) ON CONFLICT(receipt_id) DO NOTHING",
            params![receipt_id, ciphertext, self.dek_id, now_ms()],
        )?;
        Ok(())
    }

    /// Opens the retained payload of `receipt_id`, or `None` when nothing is
    /// kept (never stored, or erased).
    ///
    /// # Errors
    ///
    /// Returns [`PayloadError`] on a database failure or a ciphertext that
    /// does not authenticate (another tenant's row, another receipt id, or
    /// another data key).
    pub fn read(&self, receipt_id: &str) -> Result<Option<RetainedPayload>, PayloadError> {
        let ciphertext: Option<String> = self
            .conn
            .query_row(
                "SELECT ciphertext FROM payloads WHERE receipt_id = ?1",
                [receipt_id],
                |row| row.get(0),
            )
            .optional()?;
        let Some(ciphertext) = ciphertext else {
            return Ok(None);
        };
        let mut plaintext = self
            .cipher
            .decrypt(&ciphertext, &[&self.scope, receipt_id])?;
        let split = plaintext.iter().position(|byte| *byte == b'\n');
        let Some(split) = split else {
            plaintext.fill(0);
            return Err(PayloadError::Crypto(AuthError::Decryption(
                "the retained payload has no salt separator".to_owned(),
            )));
        };
        let canonical = plaintext[split + 1..].to_vec();
        let salt = String::from_utf8_lossy(&plaintext[..split]).into_owned();
        plaintext.fill(0);
        Ok(Some(RetainedPayload { salt, canonical }))
    }

    /// Erases the retained payload of `receipt_id`: the row is deleted, freed
    /// pages are zeroed (`secure_delete`) and the WAL is truncated and the
    /// database vacuumed, so neither ciphertext nor salt survives on disk.
    /// Returns whether a row existed.
    ///
    /// # Errors
    ///
    /// Returns [`PayloadError`] if the delete or the cleanup fails.
    pub fn erase(&self, receipt_id: &str) -> Result<bool, PayloadError> {
        let erased = self
            .conn
            .execute("DELETE FROM payloads WHERE receipt_id = ?1", [receipt_id])?;
        self.conn.execute_batch(
            "PRAGMA wal_checkpoint(TRUNCATE);
             VACUUM;",
        )?;
        Ok(erased > 0)
    }

    /// Identifier of the data key that sealed the rows (a rotation handle).
    #[must_use]
    pub fn dek_id(&self) -> &str {
        &self.dek_id
    }
}

/// Loads the tenant data key from `dir`, creating it on first use; returns the
/// cipher and a short key id.
fn load_or_create_data_key(dir: &Path) -> Result<(SessionCipher, String), PayloadError> {
    let path = dir.join(PAYLOAD_DATA_KEY_FILE);
    let key_text = match fs::read_to_string(&path) {
        Ok(raw) => raw.trim().to_owned(),
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            let candidate = SessionCipher::generate_key();
            match write_new_key(&path, &candidate) {
                Ok(()) => candidate,
                // Another process created it first: use theirs.
                Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {
                    fs::read_to_string(&path)?.trim().to_owned()
                }
                Err(err) => return Err(err.into()),
            }
        }
        Err(err) => return Err(err.into()),
    };
    let dek_id = sha256_hex(key_text.as_bytes())[..16].to_owned();
    Ok((SessionCipher::from_key(&key_text)?, dek_id))
}

/// Creates `path` exclusively (never replacing a key) and flushes the key.
fn write_new_key(path: &Path, key: &str) -> io::Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    file.write_all(key.as_bytes())?;
    file.write_all(b"\n")?;
    file.sync_all()
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::tenant_scope::TenantScope;

    fn scratch(label: &str) -> std::path::PathBuf {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "nexus-payload-store-{label}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("scratch dir");
        dir
    }

    /// Every byte of every file below `dir`.
    fn persisted_bytes(dir: &Path) -> Vec<u8> {
        let mut all = Vec::new();
        let mut stack = vec![dir.to_path_buf()];
        while let Some(next) = stack.pop() {
            let Ok(entries) = fs::read_dir(&next) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if let Ok(mut bytes) = fs::read(&path) {
                    all.append(&mut bytes);
                }
            }
        }
        all
    }

    fn contains(haystack: &[u8], needle: &[u8]) -> bool {
        needle.is_empty()
            || haystack
                .windows(needle.len())
                .any(|window| window == needle)
    }

    #[test]
    fn the_commitment_matches_the_rfc_4231_hmac_sha256_vectors() {
        // RFC 4231, section 4: HMAC-SHA-256 test cases. Two keys are not valid
        // UTF-8, so the raw construction is checked; `payload_commitment` is
        // its hex form over a text salt.
        let cases: [(&[u8], &[u8], &str); 4] = [
            (
                &[0x0b; 20],
                b"Hi There",
                "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7",
            ),
            (
                b"Jefe",
                b"what do ya want for nothing?",
                "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843",
            ),
            (
                &[0xaa; 20],
                &[0xdd; 50],
                "773ea91e36800e46854db8ebd09181a72959098b3ef8c122d9635514ced565fe",
            ),
            (
                // A key longer than the SHA-256 block is hashed first.
                &[0xaa; 131],
                b"Test Using Larger Than Block-Size Key - Hash Key First",
                "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54",
            ),
        ];
        for (key, message, expected) in cases {
            assert_eq!(nexus_acp::encode_hex(&hmac_sha256(key, message)), expected);
        }
        assert_eq!(
            payload_commitment("Jefe", b"what do ya want for nothing?"),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
    }

    #[test]
    fn a_stored_payload_round_trips_and_never_touches_the_disk_in_clear() {
        let dir = scratch("round-trip");
        let scope = TenantScope::for_tenant(&dir, "acme").expect("scope");
        let store = PayloadStore::open(&scope).expect("open");
        let canonical = nexus_acp::canonical_strict(&json!({"canary": "clear-payload-canary"}))
            .expect("canonical");
        let salt = fresh_salt();
        store.store("receipt-1", &salt, &canonical).expect("store");

        let retained = store.read("receipt-1").expect("read").expect("kept");
        assert_eq!(retained.salt, salt);
        assert_eq!(retained.canonical, canonical);

        let persisted = persisted_bytes(&dir);
        assert!(
            !contains(&persisted, b"clear-payload-canary"),
            "the payload must never be persisted in clear"
        );
    }

    #[test]
    fn a_ciphertext_copied_onto_another_receipt_id_does_not_open() {
        let dir = scratch("bind");
        let scope = TenantScope::for_tenant(&dir, "acme").expect("scope");
        let store = PayloadStore::open(&scope).expect("open");
        store
            .store("receipt-1", &fresh_salt(), b"{\"a\":1}")
            .expect("store");
        let ciphertext: String = store
            .conn
            .query_row(
                "SELECT ciphertext FROM payloads WHERE receipt_id = 'receipt-1'",
                [],
                |row| row.get(0),
            )
            .expect("ciphertext");
        store
            .conn
            .execute(
                "INSERT INTO payloads (receipt_id, ciphertext, dek_id, created_at_ms) \
                 VALUES ('receipt-2', ?1, 'x', 0)",
                [&ciphertext],
            )
            .expect("copy");
        assert!(matches!(
            store.read("receipt-2"),
            Err(PayloadError::Crypto(_))
        ));
        assert_eq!(
            store
                .read("receipt-1")
                .expect("opens")
                .expect("kept")
                .canonical,
            b"{\"a\":1}"
        );
    }

    #[test]
    fn another_tenants_store_cannot_open_a_copied_row() {
        let dir = scratch("cross-tenant");
        let first = TenantScope::for_tenant(&dir, "alpha").expect("scope");
        let second = TenantScope::for_tenant(&dir, "bravo").expect("scope");
        let store_a = PayloadStore::open(&first).expect("open a");
        let store_b = PayloadStore::open(&second).expect("open b");
        store_a
            .store("receipt-1", &fresh_salt(), b"{\"secret\":\"alpha\"}")
            .expect("store");
        let ciphertext: String = store_a
            .conn
            .query_row(
                "SELECT ciphertext FROM payloads WHERE receipt_id = 'receipt-1'",
                [],
                |row| row.get(0),
            )
            .expect("ciphertext");
        // Someone with file access copies the row into the other tenant's store.
        store_b
            .conn
            .execute(
                "INSERT INTO payloads (receipt_id, ciphertext, dek_id, created_at_ms) \
                 VALUES ('receipt-1', ?1, 'x', 0)",
                [&ciphertext],
            )
            .expect("copy");
        assert!(matches!(
            store_b.read("receipt-1"),
            Err(PayloadError::Crypto(_))
        ));
    }

    #[test]
    fn erasure_destroys_the_salt_with_the_ciphertext() {
        let dir = scratch("erase");
        let scope = TenantScope::for_tenant(&dir, "acme").expect("scope");
        let store = PayloadStore::open(&scope).expect("open");
        store
            .store("receipt-1", &fresh_salt(), b"{\"canary\":\"erase-me\"}")
            .expect("store");
        let ciphertext: String = store
            .conn
            .query_row(
                "SELECT ciphertext FROM payloads WHERE receipt_id = 'receipt-1'",
                [],
                |row| row.get(0),
            )
            .expect("ciphertext");

        assert!(store.erase("receipt-1").expect("erase"));
        assert_eq!(store.read("receipt-1").expect("read"), None);
        assert!(!store.erase("receipt-1").expect("erase again"));

        let persisted = persisted_bytes(scope.directory());
        assert!(
            !contains(&persisted, ciphertext.as_bytes()),
            "the ciphertext (and with it the salt) must not survive erasure"
        );
    }

    #[test]
    fn the_data_key_is_created_once_and_reused() {
        let dir = scratch("data-key");
        let scope = TenantScope::for_tenant(&dir, "acme").expect("scope");
        let first = PayloadStore::open(&scope).expect("open");
        let second = PayloadStore::open(&scope).expect("open again");
        assert_eq!(first.dek_id(), second.dek_id());
        let stored = fs::read_to_string(scope.payload_data_key_path()).expect("key file");
        assert_eq!(stored.trim().len(), 43, "32 bytes as URL-safe base64");
    }
}
