//! Backup, restore and crypto-shredding of the tenant log, ledger, payload
//! store, witness records and keys (F5, BLUEPRINT v3.0 §8 and §10.5).
//!
//! One backup is a directory of byte-exact copies plus a SHA-256
//! [`BackupManifest`]. Restore refuses a partial or tampered backup, refuses to
//! overwrite a non-empty state directory, and verifies the restored receipt
//! chains before publishing the restored directory.
//!
//! **Honest scope (RPO <= 15 min / RTO <= 4 h):** this module implements the
//! mechanics and measures restore time on a simulated crash. Meeting the RPO
//! *target* in production requires an external scheduler taking backups at
//! least every 15 minutes and off-site copy/retention; meeting RTO requires
//! an operational runbook and tested hardware. Neither can be proven by a local
//! test alone.
//!
//! Crypto-shredding destroys the tenant payload data key (`acp-data-key.hex`):
//! the encrypted sidecar remains, its ciphertext can no longer be authenticated
//! or decrypted, and the salted HMAC commitment in the receipt stays intact.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use nexus_acp::sha256_hex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::payload_store::PayloadError;
use crate::tenant_scope::{TenantScope, PAYLOAD_DATA_KEY_FILE};

/// Format version of the backup manifest.
pub const BACKUP_VERSION: u32 = 1;
/// Name of the manifest file inside a backup directory.
pub const MANIFEST_FILE: &str = "backup-manifest.json";
/// Initial RPO target reported by the blueprint (seconds).
pub const RPO_TARGET_SECS: u64 = 15 * 60;
/// Initial RTO target reported by the blueprint (seconds).
pub const RTO_TARGET_SECS: u64 = 4 * 60 * 60;

/// Why a backup, restore or shred failed.
#[derive(Debug, thiserror::Error)]
pub enum BackupError {
    /// File or directory I/O failed.
    #[error("backup I/O: {0}")]
    Io(#[from] io::Error),
    /// The manifest is not valid JSON of its shape.
    #[error("backup manifest is not valid JSON: {0}")]
    Json(#[from] serde_json::Error),
    /// A backed-up file differs from its manifest digest or is missing.
    #[error("backup integrity failure: {0}")]
    Integrity(String),
    /// The target state directory is not empty.
    #[error("refusing to restore over a non-empty state directory: {0}")]
    NotEmpty(String),
    /// Restored receipt chains or payload store did not verify.
    #[error("restored state failed verification: {0}")]
    Verify(String),
    /// Payload store or key error during shredding.
    #[error("crypto-shredding failed: {0}")]
    Payload(#[from] PayloadError),
}

/// One file in a backup, with its relative path and SHA-256.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupEntry {
    /// Relative path using forward slashes, no `..` or leading `/`.
    pub path: String,
    /// Exact byte length.
    pub size: u64,
    /// Lowercase hex SHA-256 of the file bytes.
    pub sha256: String,
}

/// SHA-256 over every file in a backup manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupManifest {
    /// Format version.
    pub version: u32,
    /// Creation time (UNIX seconds).
    pub created_at_unix_secs: u64,
    /// Files in sorted relative-path order.
    pub entries: Vec<BackupEntry>,
}

impl BackupManifest {
    /// Verifies every entry against the files under `backup_dir`.
    ///
    /// # Errors
    ///
    /// Returns [`BackupError::Integrity`] on a missing, shortened or modified
    /// file, or an unsafe relative path.
    pub fn verify(&self, backup_dir: &Path) -> Result<(), BackupError> {
        if self.version != BACKUP_VERSION {
            return Err(BackupError::Integrity(format!(
                "unsupported backup version {}",
                self.version
            )));
        }
        for entry in &self.entries {
            let relative = Path::new(&entry.path);
            if relative.is_absolute()
                || relative
                    .components()
                    .any(|component| matches!(component, std::path::Component::ParentDir))
            {
                return Err(BackupError::Integrity(format!(
                    "unsafe backup path {}",
                    entry.path
                )));
            }
            let bytes = fs::read(backup_dir.join(relative)).map_err(|error| {
                BackupError::Integrity(format!("missing {}: {error}", entry.path))
            })?;
            if bytes.len() as u64 != entry.size {
                return Err(BackupError::Integrity(format!(
                    "{} has {} bytes, manifest declares {}",
                    entry.path,
                    bytes.len(),
                    entry.size
                )));
            }
            let digest = sha256_hex(&Sha256::digest(&bytes));
            if digest != entry.sha256 {
                return Err(BackupError::Integrity(format!(
                    "{} digest mismatch",
                    entry.path
                )));
            }
        }
        Ok(())
    }
}

/// Outcome of creating one backup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupReport {
    /// The verified manifest.
    pub manifest: BackupManifest,
    /// Total bytes copied (excluding the manifest itself).
    pub bytes: u64,
}

/// Outcome of restoring one backup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreReport {
    /// Number of files restored.
    pub files: usize,
    /// Total bytes restored.
    pub bytes: u64,
    /// Number of receipt logs whose chains recovered.
    pub logs_recovered: usize,
    /// Wall-clock time spent restoring and verifying (for RTO evidence).
    pub elapsed: std::time::Duration,
}

/// Copies `state_dir` into `backup_dir` as a manifest-verified backup.
///
/// Includes the receipt logs, serialized-writer ledgers, payload stores,
/// signing/data keys, auth database and witness records — everything needed to
/// reconstruct tenant evidence and decrypt retained payloads.
///
/// # Errors
///
/// Returns [`BackupError`] on I/O failure or if `backup_dir` already holds a
/// manifest (a backup is immutable: never overwrite one).
pub fn create_backup(state_dir: &Path, backup_dir: &Path) -> Result<BackupReport, BackupError> {
    if !state_dir.is_dir() {
        return Err(BackupError::Io(io::Error::new(
            io::ErrorKind::NotFound,
            format!("state directory {} does not exist", state_dir.display()),
        )));
    }
    if backup_dir.join(MANIFEST_FILE).exists() {
        return Err(BackupError::NotEmpty(
            "a backup manifest already exists in the destination".to_owned(),
        ));
    }
    fs::create_dir_all(backup_dir)?;
    let files = collect_files(state_dir)?;
    let mut entries = Vec::with_capacity(files.len());
    let mut total = 0u64;
    for absolute in files {
        let relative = absolute
            .strip_prefix(state_dir)
            .map_err(|error| BackupError::Verify(error.to_string()))?
            .to_string_lossy()
            .replace('\\', "/");
        let mut bytes = Vec::new();
        File::open(&absolute)?.read_to_end(&mut bytes)?;
        let digest = sha256_hex(&Sha256::digest(&bytes));
        let target = backup_dir.join(&relative);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut out = File::create(&target)?;
        out.write_all(&bytes)?;
        out.sync_all()?;
        total += bytes.len() as u64;
        entries.push(BackupEntry {
            path: relative,
            size: bytes.len() as u64,
            sha256: digest,
        });
    }
    entries.sort_by(|left, right| left.path.cmp(&right.path));
    let manifest = BackupManifest {
        version: BACKUP_VERSION,
        created_at_unix_secs: unix_now(),
        entries,
    };
    manifest.verify(backup_dir)?;
    let mut manifest_file = File::create(backup_dir.join(MANIFEST_FILE))?;
    manifest_file.write_all(serde_json::to_vec_pretty(&manifest)?.as_slice())?;
    manifest_file.sync_all()?;
    Ok(BackupReport {
        manifest,
        bytes: total,
    })
}

/// Outcome of uploading a verified local backup directory to S3-compatible storage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OffsiteBackupReport {
    /// Target bucket name.
    pub bucket: String,
    /// Key prefix holding `<created_at_unix_secs>/...`.
    pub prefix: String,
    /// Number of data files uploaded (excluding `backup-manifest.json`).
    pub files_uploaded: usize,
    /// Total bytes uploaded (excluding `backup-manifest.json`).
    pub bytes_uploaded: u64,
    /// Canonical `s3://` URI of the uploaded commit-marker manifest.
    pub manifest_uri: String,
    /// Optional COMPLIANCE retention deadline applied to every object.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retain_until_unix: Option<u64>,
}

/// Uploads a verified local backup directory to S3/R2/MinIO via a `PUT`-only
/// [`crate::anchor::worm::S3Transport`].
///
/// Always verifies `backup-manifest.json` against disk **before** issuing any
/// `PUT`, uploads data files with `application/octet-stream`, and uploads
/// `backup-manifest.json` **last** as the immutable completion marker.
pub fn upload_backup_s3<T: crate::anchor::worm::S3Transport>(
    backup_dir: &Path,
    transport: &T,
    cfg: &crate::anchor::worm::S3UploadConfig,
    bucket: &str,
    prefix: &str,
    retain_until_unix: Option<u64>,
) -> Result<OffsiteBackupReport, BackupError> {
    let manifest_bytes = fs::read(backup_dir.join(MANIFEST_FILE))?;
    let manifest: BackupManifest = serde_json::from_slice(&manifest_bytes)?;
    // Refuse to upload a partial or tampered backup.
    manifest.verify(backup_dir)?;

    let clean_prefix = prefix.trim_matches('/');
    let run_prefix = if clean_prefix.is_empty() {
        manifest.created_at_unix_secs.to_string()
    } else {
        format!("{clean_prefix}/{}", manifest.created_at_unix_secs)
    };

    let mut bytes_uploaded = 0u64;
    for entry in &manifest.entries {
        let bytes = fs::read(backup_dir.join(&entry.path))?;
        let key = format!("{run_prefix}/{}", entry.path);
        crate::anchor::worm::put_worm_object(
            transport,
            cfg,
            bucket,
            &key,
            "application/octet-stream",
            &bytes,
            retain_until_unix,
        )
        .map_err(|err| {
            BackupError::Verify(format!("S3 upload failed for {}: {err}", entry.path))
        })?;
        bytes_uploaded += bytes.len() as u64;
    }

    // Upload the manifest LAST so readers treat it as the atomic commit marker.
    let manifest_key = format!("{run_prefix}/{MANIFEST_FILE}");
    let manifest_receipt = crate::anchor::worm::put_worm_object(
        transport,
        cfg,
        bucket,
        &manifest_key,
        "application/json",
        &manifest_bytes,
        retain_until_unix,
    )
    .map_err(|err| BackupError::Verify(format!("S3 manifest upload failed: {err}")))?;

    Ok(OffsiteBackupReport {
        bucket: bucket.to_owned(),
        prefix: run_prefix,
        files_uploaded: manifest.entries.len(),
        bytes_uploaded,
        manifest_uri: manifest_receipt.uri,
        retain_until_unix,
    })
}

/// Restores a verified backup into `state_dir`, failing closed on any mismatch
/// or an occupied destination.
///
/// The restore is staged in a sibling directory and renamed into place only
/// after every file and every receipt chain has been verified.
///
/// # Errors
///
/// Same as [`BackupError`].
pub fn restore_backup(backup_dir: &Path, state_dir: &Path) -> Result<RestoreReport, BackupError> {
    let started = std::time::Instant::now();
    let manifest_text = fs::read_to_string(backup_dir.join(MANIFEST_FILE))?;
    let manifest: BackupManifest = serde_json::from_str(&manifest_text)?;
    manifest.verify(backup_dir)?;
    if state_dir.exists() {
        let mut stack = vec![state_dir.to_path_buf()];
        let mut occupied = false;
        while let Some(next) = stack.pop() {
            for entry in fs::read_dir(&next)? {
                let entry = entry?;
                if entry.path().is_dir() {
                    stack.push(entry.path());
                } else {
                    occupied = true;
                    break;
                }
            }
            if occupied {
                break;
            }
        }
        if occupied {
            return Err(BackupError::NotEmpty(state_dir.display().to_string()));
        }
    }
    let parent = state_dir
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)?;
    let staging = parent.join(format!(
        ".nexus-restore-{}-{}",
        std::process::id(),
        unix_now()
    ));
    let _ = fs::remove_dir_all(&staging);
    fs::create_dir_all(&staging)?;
    let restore_result = (|| -> Result<usize, BackupError> {
        for entry in &manifest.entries {
            let target = staging.join(&entry.path);
            if let Some(dir) = target.parent() {
                fs::create_dir_all(dir)?;
            }
            let mut reader = File::open(backup_dir.join(&entry.path))?;
            let mut out = File::create(&target)?;
            io::copy(&mut reader, &mut out)?;
            out.sync_all()?;
        }
        let mut logs = 0;
        for entry in &manifest.entries {
            if entry.path.ends_with(".jsonl") && entry.path.contains("acp-receipts") {
                let log = staging.join(&entry.path);
                nexus_acp::ReceiptStore::new(&log)
                    .recover_chains()
                    .map_err(|error| BackupError::Verify(format!("{}: {error}", entry.path)))?;
                logs += 1;
            }
        }
        Ok(logs)
    })();
    let logs_recovered = match restore_result {
        Ok(logs) => logs,
        Err(error) => {
            let _ = fs::remove_dir_all(&staging);
            return Err(error);
        }
    };
    fs::rename(&staging, state_dir)?;
    Ok(RestoreReport {
        files: manifest.entries.len(),
        bytes: manifest.entries.iter().map(|entry| entry.size).sum(),
        logs_recovered,
        elapsed: started.elapsed(),
    })
}

/// Collects every regular file below `dir`, excluding crash-leftover `.tmp`
/// files, in sorted order.
fn collect_files(dir: &Path) -> Result<Vec<PathBuf>, io::Error> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(next) = stack.pop() {
        for entry in fs::read_dir(&next)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if let Some(name) = path.file_name().and_then(|name| name.to_str()) {
                if !name.contains(".tmp") && name != MANIFEST_FILE {
                    out.push(path);
                }
            }
        }
    }
    out.sort();
    Ok(out)
}

/// Destroys the tenant payload data key (crypto-shredding): the encrypted
/// sidecar stays on disk, but its ciphertext can no longer be authenticated or
/// decrypted. The salted HMAC commitment in the receipt remains verifiable.
///
/// Returns the `dek_id` of the destroyed key for audit records.
///
/// # Errors
///
/// Returns [`BackupError`] when the key cannot be read or destroyed.
pub fn shred_tenant_data_key(scope: &TenantScope) -> Result<String, BackupError> {
    let path = scope.payload_data_key_path();
    let key = fs::read_to_string(&path)?.trim().to_owned();
    let dek_id = nexus_acp::sha256_hex(key.as_bytes())[..16].to_owned();
    let len = fs::metadata(&path)?.len();
    let mut file = OpenOptions::new().write(true).open(&path)?;
    file.write_all(&vec![0u8; len as usize])?;
    file.sync_all()?;
    drop(file);
    fs::remove_file(&path)?;
    Ok(dek_id)
}

/// Destroys a key managed by a [`crate::key_custody::KmsKeyProvider`].
///
/// # Errors
///
/// Returns [`BackupError::Verify`] when the provider refuses destruction.
pub fn shred_kms_key(
    provider: &dyn crate::key_custody::KmsKeyProvider,
    logical_id: &str,
) -> Result<(), BackupError> {
    provider
        .destroy(logical_id)
        .map_err(|error| BackupError::Verify(error.to_string()))
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

/// Path of the payload data key file, for diagnostics.
#[must_use]
pub fn payload_data_key_name() -> &'static str {
    PAYLOAD_DATA_KEY_FILE
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::payload_store::{fresh_salt, payload_commitment, PayloadStore};

    fn scratch(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "nexus-backup-{label}-{}-{}",
            std::process::id(),
            unix_now()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("scratch");
        dir
    }

    #[test]
    fn a_backup_round_trips_and_refuses_tampering() {
        let dir = scratch("round-trip");
        let state = dir.join("state");
        let scope = TenantScope::for_tenant(&state, "acme").expect("scope");
        let store = PayloadStore::open(&scope).expect("open store");
        let salt = fresh_salt();
        let canonical =
            nexus_acp::canonical_strict(&serde_json::json!({"temp": "3.5 C"})).expect("canonical");
        store.store("receipt-1", &salt, &canonical).expect("store");
        drop(store);

        let backup = dir.join("backup");
        let report = create_backup(&state, &backup).expect("backup");
        assert!(report.bytes > 0);
        assert!(report.manifest.verify(&backup).is_ok());

        let restored = dir.join("restored");
        let result = restore_backup(&backup, &restored).expect("restore");
        assert_eq!(result.files, report.manifest.entries.len());
        let restored_scope = TenantScope::for_tenant(&restored, "acme").expect("scope");
        let restored_store = PayloadStore::open(&restored_scope).expect("open restored store");
        let retained = restored_store
            .read("receipt-1")
            .expect("read restored")
            .expect("kept");
        assert_eq!(retained.canonical, canonical);
        assert_eq!(
            payload_commitment(&retained.salt, &retained.canonical),
            payload_commitment(&salt, &canonical)
        );
        // A second restore into a non-empty directory is refused.
        assert!(matches!(
            restore_backup(&backup, &restored),
            Err(BackupError::NotEmpty(_))
        ));

        // Tampering with one backed-up file is detected before restore.
        let key_file = backup
            .join("tenants")
            .join("acme")
            .join(PAYLOAD_DATA_KEY_FILE);
        let mut text = fs::read_to_string(&key_file).expect("key");
        text.push('x');
        fs::write(&key_file, text).expect("tamper");
        assert!(matches!(
            restore_backup(&backup, &dir.join("restored-tampered")),
            Err(BackupError::Integrity(_))
        ));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn shredding_the_tenant_data_key_breaks_the_ciphertext_but_keeps_the_commitment() {
        let dir = scratch("shred");
        let scope = TenantScope::for_tenant(&dir, "acme").expect("scope");
        let store = PayloadStore::open(&scope).expect("open");
        let salt = fresh_salt();
        let canonical = b"{\"secret\":\"shred-me\"}";
        store.store("receipt-1", &salt, canonical).expect("store");
        let commitment = payload_commitment(&salt, canonical);
        assert!(store.read("receipt-1").expect("read").is_some());
        drop(store);

        let destroyed = shred_tenant_data_key(&scope).expect("shred");
        assert_eq!(destroyed.len(), 16);
        assert!(!scope.payload_data_key_path().exists());
        assert!(!persisted_contains(scope.directory(), b"shred-me"));

        // Opening the sidecar now generates a NEW data key: the old ciphertext
        // does not authenticate, so the payload is unreadable.
        let reopened = PayloadStore::open(&scope).expect("reopen with new key");
        assert_ne!(reopened.dek_id(), destroyed);
        assert!(matches!(
            reopened.read("receipt-1"),
            Err(PayloadError::Crypto(_))
        ));
        // The salted commitment is independent of the data key and survives.
        assert_eq!(payload_commitment(&salt, canonical), commitment);
        let _ = fs::remove_dir_all(&dir);
    }

    fn persisted_contains(dir: &Path, needle: &[u8]) -> bool {
        let mut stack = vec![dir.to_path_buf()];
        while let Some(next) = stack.pop() {
            let Ok(entries) = fs::read_dir(&next) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if let Ok(bytes) = fs::read(&path) {
                    if bytes.windows(needle.len()).any(|window| window == needle) {
                        return true;
                    }
                }
            }
        }
        false
    }

    #[test]
    fn upload_backup_s3_verifies_first_and_uploads_manifest_last() {
        use crate::anchor::worm::{S3Request, S3Transport, S3UploadConfig};
        use std::sync::Mutex;

        #[derive(Default)]
        struct RecordingTransport {
            urls: Mutex<Vec<String>>,
        }
        impl S3Transport for RecordingTransport {
            fn put_object(
                &self,
                req: &S3Request,
            ) -> Result<(), crate::anchor::aggregator::WitnessError> {
                self.urls.lock().unwrap().push(req.url.clone());
                Ok(())
            }
        }

        let dir = scratch("s3-upload");
        let state = dir.join("state");
        let backup = dir.join("backup");
        fs::create_dir_all(&state).expect("state");
        fs::write(state.join("a.bin"), b"alpha").expect("write a");
        fs::write(state.join("b.bin"), b"beta").expect("write b");
        create_backup(&state, &backup).expect("create_backup");

        let cfg = S3UploadConfig {
            endpoint: "http://127.0.0.1:9000".to_owned(),
            region: "us-east-1".to_owned(),
            access_key_id: "AKIA".to_owned(),
            secret_access_key: "SECRET".to_owned(),
        };
        let transport = RecordingTransport::default();
        let report = upload_backup_s3(
            &backup,
            &transport,
            &cfg,
            "bkt",
            "nightly",
            Some(2_000_000_000),
        )
        .expect("upload_backup_s3");
        assert_eq!(report.files_uploaded, 2);
        let urls = transport.urls.lock().unwrap().clone();
        assert_eq!(urls.len(), 3);
        assert!(
            urls.last().unwrap().ends_with("/backup-manifest.json"),
            "manifest must be uploaded last: {urls:?}"
        );

        // Tamper a backed-up file -> must refuse BEFORE issuing any PUT.
        fs::write(backup.join("a.bin"), b"CORRUPTED").expect("tamper");
        let transport2 = RecordingTransport::default();
        assert!(upload_backup_s3(&backup, &transport2, &cfg, "bkt", "nightly", None).is_err());
        assert!(transport2.urls.lock().unwrap().is_empty());

        let _ = fs::remove_dir_all(&dir);
    }
}
