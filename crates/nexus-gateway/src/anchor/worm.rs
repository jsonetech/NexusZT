//! Append-only WORM witness adapter with compliance-mode retention (F5).
//!
//! Two implementations of the [`Witness`] port live here, and **neither exposes
//! a delete, overwrite or retention-shortening API**:
//!
//! - [`WormWitness`]: local compliance-mode file witness. Each published record
//!   is written once to its own read-only file and its SHA-256 digest is
//!   appended to an append-only manifest. Any out-of-band deletion or rewrite is
//!   detected by [`WormWitness::audit`] and [`WormWitness::records`].
//! - [`S3ObjectLockWitness`]: S3 Object Lock in `COMPLIANCE` mode, signed with
//!   AWS Signature Version 4 over `reqwest`'s existing `sha2` stack (no
//!   `aws-sdk-s3`). The `S3Transport` seam keeps the HTTP call synchronous for
//!   the `Witness` trait; the production async adapter is documented below.
//!
//! Retention is expressed as an absolute `retention_until` timestamp. Once set
//! on a published record it can only move forward (never shorten); in COMPLIANCE
//! mode even the bucket owner cannot delete or overwrite before that date.
//!
//! **Honest boundary:** a local file witness is a reference/dev implementation,
//! not a third party on its own. Real third-party WORM requires the locked
//! bucket in a separate cloud account with credentials the installation
//! operator does not hold (docs/security/anchor-witness.md).

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use nexus_acp::append_line_durably;
use nexus_acp_wire::format_rfc3339_utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::anchor::aggregator::{Witness, WitnessError, WitnessRecord};

/// Object Lock mode; only COMPLIANCE is accepted (GOVERNANCE can be bypassed by
/// the bucket owner with `BypassGovernanceRetention`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RetentionMode {
    /// Compliance mode: no operator, including the account owner, can delete
    /// or shorten retention before `retention_until`.
    Compliance,
}

/// Compliance retention policy attached to every published record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RetentionPolicy {
    /// Lock mode (always [`RetentionMode::Compliance`]).
    pub mode: RetentionMode,
    /// Absolute UNIX timestamp (seconds) until which the record is locked.
    pub retention_until: u64,
}

impl RetentionPolicy {
    /// Creates a COMPLIANCE policy locked until `retention_until` (UNIX secs).
    #[must_use]
    pub const fn compliance(retention_until: u64) -> Self {
        Self {
            mode: RetentionMode::Compliance,
            retention_until,
        }
    }

    /// Whether the lock is still active at `now` (UNIX secs).
    #[must_use]
    pub const fn active_at(self, now: u64) -> bool {
        self.mode as u8 == RetentionMode::Compliance as u8 && now < self.retention_until
    }

    /// RFC 3339 UTC timestamp for S3's `x-amz-object-lock-retain-until-date`.
    #[must_use]
    pub fn retain_until_rfc3339(self) -> String {
        format_rfc3339_utc(self.retention_until)
    }

    /// Whether `new_until` would shorten an existing retention period.
    #[must_use]
    pub const fn shortens(self, new_until: u64) -> bool {
        new_until < self.retention_until
    }
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

/// One line of the local witness's append-only manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ManifestEntry {
    record: WitnessRecord,
    file: String,
    sha256: String,
    retention: RetentionPolicy,
}

/// Result of auditing a local WORM witness directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WormAudit {
    /// Number of manifest entries.
    pub records: usize,
    /// Entries whose file is present and byte-identical to its digest.
    pub intact: usize,
    /// Entries whose published file disappeared (out-of-band deletion).
    pub missing: Vec<String>,
    /// Entries whose published file was modified.
    pub tampered: Vec<String>,
    /// Entries whose compliance retention has expired (not deleted).
    pub expired: Vec<String>,
}

impl WormAudit {
    /// Whether no deletion or tampering was detected.
    #[must_use]
    pub fn is_intact(&self) -> bool {
        self.missing.is_empty() && self.tampered.is_empty()
    }
}

/// Local compliance-mode WORM witness: one immutable file per checkpoint plus
/// an append-only SHA-256 manifest. There is deliberately no delete/overwrite
/// method; an installation operator cannot call one even with `&mut self`.
#[derive(Debug)]
pub struct WormWitness {
    directory: PathBuf,
    retention: RetentionPolicy,
}

impl WormWitness {
    /// Creates (or opens) a compliance-mode witness directory with `retention`.
    ///
    /// # Errors
    ///
    /// Returns [`WitnessError::Io`] if the directory cannot be created.
    pub fn new(
        directory: impl Into<PathBuf>,
        retention: RetentionPolicy,
    ) -> Result<Self, WitnessError> {
        let directory = directory.into();
        std::fs::create_dir_all(&directory)?;
        Ok(Self {
            directory,
            retention,
        })
    }

    /// The directory holding the manifest and immutable record files.
    #[must_use]
    pub fn directory(&self) -> &Path {
        &self.directory
    }

    /// Compliance retention policy of this witness.
    #[must_use]
    pub const fn retention(&self) -> RetentionPolicy {
        self.retention
    }

    fn manifest_path(&self) -> PathBuf {
        self.directory.join("manifest.jsonl")
    }

    fn entries(&self) -> Result<Vec<ManifestEntry>, WitnessError> {
        let path = self.manifest_path();
        if !path.exists() {
            return Ok(Vec::new());
        }
        let text = std::fs::read_to_string(&path)?;
        text.lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| Ok(serde_json::from_str(line)?))
            .collect()
    }

    /// Audits every published record against its manifest digest and retention.
    ///
    /// # Errors
    ///
    /// Returns [`WitnessError`] when the manifest cannot be read.
    pub fn audit(&self) -> Result<WormAudit, WitnessError> {
        let entries = self.entries()?;
        let now = unix_now();
        let mut audit = WormAudit {
            records: entries.len(),
            intact: 0,
            missing: Vec::new(),
            tampered: Vec::new(),
            expired: Vec::new(),
        };
        for entry in entries {
            let path = self.directory.join(&entry.file);
            match std::fs::read(&path) {
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    audit.missing.push(entry.file.clone());
                }
                Err(error) => return Err(WitnessError::Io(error)),
                Ok(bytes) => {
                    let digest = Sha256::digest(&bytes);
                    if nexus_acp::encode_hex(&digest) == entry.sha256 {
                        audit.intact += 1;
                    } else {
                        audit.tampered.push(entry.file.clone());
                    }
                }
            }
            if !entry.retention.active_at(now) {
                audit.expired.push(entry.file.clone());
            }
        }
        Ok(audit)
    }

    /// Key identifying one immutable record file (never reused).
    fn file_name(entry_index: usize, record: &WitnessRecord) -> String {
        format!(
            "{:08}-{}-{}-{}.witness.json",
            entry_index,
            safe_component(&record.log_id),
            record.tree_size,
            record.root
        )
    }
}

impl Witness for WormWitness {
    fn append(&mut self, record: &WitnessRecord) -> Result<(), WitnessError> {
        let entries = self.entries()?;
        if entries.iter().any(|entry| {
            entry.record.log_id == record.log_id
                && entry.record.tree_size == record.tree_size
                && entry.record.root == record.root
        }) {
            // Retry of an already published checkpoint: idempotent, never a
            // second file or a shortened retention.
            return Ok(());
        }
        let file = Self::file_name(entries.len(), record);
        let bytes = serde_json::to_vec(record)?;
        let path = self.directory.join(&file);
        // create_new + read-only permissions: a published record cannot be
        // rewritten through the API or deleted by a normal file operation.
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o444);
        }
        use std::io::Write as _;
        let mut handle = options.open(&path)?;
        handle.write_all(&bytes)?;
        handle.sync_all()?;
        drop(handle);
        let mut permissions = std::fs::metadata(&path)?.permissions();
        permissions.set_readonly(true);
        std::fs::set_permissions(&path, permissions)?;

        let entry = ManifestEntry {
            record: record.clone(),
            file,
            sha256: nexus_acp::encode_hex(&Sha256::digest(&bytes)),
            retention: self.retention,
        };
        let line = serde_json::to_string(&entry)?;
        append_line_durably(&self.manifest_path(), line.as_bytes())
            .map_err(|error| WitnessError::Append(error.to_string()))
    }
}

fn safe_component(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_' {
            out.push(byte as char);
        } else {
            out.push('_');
        }
    }
    if out.len() > 64 {
        out.truncate(64);
    }
    out
}

// ---------------------------------------------------------------- SigV4

/// One signed S3 HTTP request produced by [`sign_s3_request`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct S3Request {
    /// HTTP method (`PUT`, `GET`, `HEAD`).
    pub method: String,
    /// Full request URL including host and path.
    pub url: String,
    /// Signed headers plus `x-amz-content-sha256` and `Authorization`.
    pub headers: Vec<(String, String)>,
    /// Request body bytes (empty for GET/HEAD).
    pub body: Vec<u8>,
}

/// HMAC-SHA256 per RFC 2104 over `sha2` (no new crypto dependency).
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

fn hex(bytes: &[u8]) -> String {
    nexus_acp::encode_hex(bytes)
}

/// Standard RFC 4648 base64 encoder (with `=` padding) for S3 checksum headers.
pub(crate) fn base64_std_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(triple & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

/// URI-encodes one path segment exactly once per AWS SigV4 S3 rules
/// (`unreserved = A-Z a-z 0-9 - _ . ~`).
fn uri_encode_segment(segment: &str) -> String {
    let mut out = String::with_capacity(segment.len());
    for byte in segment.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// AWS SigV4 signing parameters for one S3 request.
#[derive(Debug, Clone, Copy)]
pub struct S3SignParams<'a> {
    /// AWS region of the target bucket.
    pub region: &'a str,
    /// Writer access key id.
    pub access_key_id: &'a str,
    /// Writer secret access key.
    pub secret_access_key: &'a str,
    /// SigV4 basic ISO8601 timestamp (`YYYYMMDDTHHMMSSZ`).
    pub amz_date: &'a str,
}

/// Signs an S3 request with AWS Signature Version 4 (AWS4-HMAC-SHA256).
///
/// Implements the documented design in `docs/security/anchor-witness.md`:
/// canonical URI/query/headers, `x-amz-date`, `x-amz-content-sha256`,
/// `Authorization`, and the HMAC chain `AWS4<secret> -> date -> region ->
/// s3 -> aws4_request`.
#[must_use]
pub fn sign_s3_request(
    method: &str,
    url: &str,
    extra_headers: &[(&str, &str)],
    body: &[u8],
    params: S3SignParams<'_>,
) -> S3Request {
    let S3SignParams {
        region,
        access_key_id,
        secret_access_key,
        amz_date,
    } = params;
    // Split URL into authority, path and optional query.
    let without_scheme = url.split_once("://").map(|(_, rest)| rest).unwrap_or(url);
    let (authority, path_and_query) = without_scheme
        .split_once('/')
        .unwrap_or((without_scheme, ""));
    let (path, query) = match path_and_query.split_once('?') {
        Some((path, query)) => (path, query),
        None => (path_and_query, ""),
    };
    let path = if path.starts_with('/') {
        path.to_owned()
    } else {
        format!("/{path}")
    };
    let canonical_uri = path
        .split('/')
        .map(uri_encode_segment)
        .collect::<Vec<_>>()
        .join("/");
    let mut query_params: Vec<String> = query
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            format!("{}={}", uri_encode_segment(key), uri_encode_segment(value))
        })
        .collect();
    query_params.sort();
    let canonical_query = query_params.join("&");

    let payload_hash = hex(&Sha256::digest(body));
    let mut headers: Vec<(String, String)> = vec![
        ("host".to_owned(), authority.to_owned()),
        ("x-amz-content-sha256".to_owned(), payload_hash.clone()),
        ("x-amz-date".to_owned(), amz_date.to_owned()),
    ];
    for (name, value) in extra_headers {
        headers.push((name.to_ascii_lowercase(), value.trim().to_owned()));
    }
    headers.sort_by(|left, right| left.0.cmp(&right.0));
    let signed_headers = headers
        .iter()
        .map(|(name, _)| name.as_str())
        .collect::<Vec<_>>()
        .join(";");
    let canonical_headers = headers
        .iter()
        .map(|(name, value)| format!("{name}:{value}\n"))
        .collect::<String>();

    let canonical_request = format!(
        "{method}\n{canonical_uri}\n{canonical_query}\n{canonical_headers}\n{signed_headers}\n{payload_hash}"
    );
    let date = amz_date.get(..8).unwrap_or(amz_date);
    let scope = format!("{date}/{region}/s3/aws4_request");
    let string_to_sign = format!(
        "AWS4-HMAC-SHA256\n{amz_date}\n{scope}\n{}",
        hex(&Sha256::digest(canonical_request.as_bytes()))
    );
    let k_date = hmac_sha256(
        format!("AWS4{secret_access_key}").as_bytes(),
        date.as_bytes(),
    );
    let k_region = hmac_sha256(&k_date, region.as_bytes());
    let k_service = hmac_sha256(&k_region, b"s3");
    let k_signing = hmac_sha256(&k_service, b"aws4_request");
    let signature = hex(&hmac_sha256(&k_signing, string_to_sign.as_bytes()));

    headers.push((
        "authorization".to_owned(),
        format!(
            "AWS4-HMAC-SHA256 Credential={access_key_id}/{scope}, \
             SignedHeaders={signed_headers}, Signature={signature}"
        ),
    ));
    S3Request {
        method: method.to_owned(),
        url: url.to_owned(),
        headers,
        body: body.to_vec(),
    }
}

/// Configuration for an S3 Object Lock witness bucket in a separate account.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct S3ObjectLockConfig {
    /// S3 endpoint (e.g. `https://s3.us-east-1.amazonaws.com`).
    pub endpoint: String,
    /// AWS region of the locked bucket.
    pub region: String,
    /// Bucket name with versioning and Object Lock enabled at creation.
    pub bucket: String,
    /// Optional key prefix.
    #[serde(default)]
    pub prefix: String,
    /// Writer access key id (no delete or bypass-governance permissions).
    pub access_key_id: String,
    /// Writer secret access key.
    pub secret_access_key: String,
    /// Compliance retention policy applied to every PUT.
    pub retention: RetentionPolicy,
}

/// Synchronous S3 transport seam behind [`S3ObjectLockWitness`].
///
/// The trait deliberately has **no delete, overwrite or retention-override
/// operation**. A production implementation wraps an async HTTP client
/// (e.g. `reqwest::Client` inside a dedicated runtime handle) and maps only
/// `PutObject` here; `GetObject`/`ListObjectsV2` belong to the auditor side.
pub trait S3Transport: Send + Sync {
    /// Sends a pre-signed `PutObject` request with COMPLIANCE Object Lock.
    ///
    /// # Errors
    ///
    /// Returns [`WitnessError`] when S3 rejects the put (including an
    /// existing object under `If-None-Match: *` whose content differs).
    fn put_object(&self, request: &S3Request) -> Result<(), WitnessError>;
}

impl<S: S3Transport + ?Sized> S3Transport for &S {
    fn put_object(&self, request: &S3Request) -> Result<(), WitnessError> {
        (**self).put_object(request)
    }
}

/// Production HTTP `S3Transport` over `reqwest::blocking::Client` (rustls).
///
/// Exposes **only** `PutObject` — never deletes, overwrites, or overrides
/// Object Lock retention.
pub struct ReqwestS3Transport {
    client: reqwest::blocking::Client,
}

impl ReqwestS3Transport {
    /// Builds a transport with the given request timeout.
    pub fn new(timeout: std::time::Duration) -> Result<Self, WitnessError> {
        let client = reqwest::blocking::Client::builder()
            .timeout(timeout)
            .build()
            .map_err(|err| WitnessError::Append(format!("S3 HTTP client init failed: {err}")))?;
        Ok(Self { client })
    }
}

impl S3Transport for ReqwestS3Transport {
    fn put_object(&self, request: &S3Request) -> Result<(), WitnessError> {
        let has_content_type = request
            .headers
            .iter()
            .any(|(name, _)| name.eq_ignore_ascii_case("content-type"));
        let mut req = self.client.put(&request.url);
        if !has_content_type {
            req = req.header("Content-Type", "application/json");
        }
        req = req.body(request.body.clone());
        for (name, value) in &request.headers {
            if name.eq_ignore_ascii_case("host") {
                continue;
            }
            req = req.header(name, value);
        }
        let resp = req
            .send()
            .map_err(|err| WitnessError::Append(format!("S3 PutObject failed: {err}")))?;
        if !resp.status().is_success() {
            return Err(WitnessError::Append(format!(
                "S3 PutObject rejected with HTTP {}",
                resp.status()
            )));
        }
        Ok(())
    }
}

/// Server-side S3/R2/MinIO connection settings for WORM archival and off-site backups.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct S3UploadConfig {
    /// S3 endpoint URL (e.g. `https://s3.eu-west-1.amazonaws.com` or `http://127.0.0.1:9000`).
    pub endpoint: String,
    /// AWS region (defaults to `us-east-1` when unset for MinIO/R2 compatibility).
    pub region: String,
    /// Writer access key id.
    pub access_key_id: String,
    /// Writer secret access key.
    pub secret_access_key: String,
}

fn load_secret_var(primary: &str, fallback: Option<&str>) -> Result<Option<String>, String> {
    for name in std::iter::once(primary).chain(fallback) {
        let file_var = format!("{name}_FILE");
        if let Ok(path) = std::env::var(&file_var) {
            let trimmed_path = path.trim();
            if !trimmed_path.is_empty() {
                let raw = std::fs::read_to_string(trimmed_path)
                    .map_err(|e| format!("failed to read {file_var} ({trimmed_path}): {e}"))?;
                let val = raw.trim();
                if !val.is_empty() {
                    return Ok(Some(val.to_owned()));
                }
            }
        }
        if let Ok(val) = std::env::var(name) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                return Ok(Some(trimmed.to_owned()));
            }
        }
    }
    Ok(None)
}

impl S3UploadConfig {
    /// Loads server-side S3 credentials from `NEXUS_S3_*` (preferring `*_FILE`
    /// secret mounts), falling back to `AWS_*` where appropriate.
    ///
    /// Returns `Ok(None)` when required credentials are not configured.
    pub fn from_env() -> Result<Option<Self>, String> {
        let Some(access_key_id) =
            load_secret_var("NEXUS_S3_ACCESS_KEY_ID", Some("AWS_ACCESS_KEY_ID"))?
        else {
            return Ok(None);
        };
        let Some(secret_access_key) =
            load_secret_var("NEXUS_S3_SECRET_ACCESS_KEY", Some("AWS_SECRET_ACCESS_KEY"))?
        else {
            return Ok(None);
        };
        let region = load_secret_var("NEXUS_S3_REGION", Some("AWS_REGION"))?
            .unwrap_or_else(|| "us-east-1".to_owned());
        let endpoint = load_secret_var("NEXUS_S3_ENDPOINT", Some("AWS_ENDPOINT_URL_S3"))?
            .unwrap_or_else(|| format!("https://s3.{region}.amazonaws.com"));
        Ok(Some(Self {
            endpoint: endpoint.trim_end_matches('/').to_owned(),
            region,
            access_key_id,
            secret_access_key,
        }))
    }
}

/// Receipt returned after a successful SigV4 `PutObject` upload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct S3UploadReceipt {
    /// Canonical `s3://<bucket>/<key>` URI of the uploaded object.
    pub uri: String,
    /// Lowercase hex SHA-256 digest of the uploaded bytes.
    pub sha256_hex: String,
    /// Exact byte length uploaded.
    pub size: u64,
    /// Optional COMPLIANCE retention deadline (UNIX seconds).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retain_until_unix: Option<u64>,
    /// Lock mode (`"COMPLIANCE"` when `retain_until_unix` is set).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
}

/// Parses and validates an `s3://<bucket>/<optional-prefix>` URI.
///
/// Rejects non-`s3://` schemes, empty buckets, query strings, fragments, and
/// any `..` traversal segment.
pub fn parse_s3_uri(uri: &str) -> Result<(String, String), String> {
    let trimmed = uri.trim();
    let rest = trimmed
        .strip_prefix("s3://")
        .ok_or_else(|| format!("expected s3:// URI, got '{trimmed}'"))?;
    if rest.contains('?') || rest.contains('#') || rest.contains('\\') {
        return Err("s3:// URI must not contain query, fragment, or backslash".to_owned());
    }
    let (bucket, prefix) = rest.split_once('/').unwrap_or((rest, ""));
    let bucket = bucket.trim();
    if bucket.is_empty()
        || !bucket
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.'))
    {
        return Err(format!("invalid S3 bucket name '{bucket}'"));
    }
    let prefix = prefix.trim_matches('/');
    if !prefix.is_empty()
        && prefix
            .split('/')
            .any(|seg| seg.is_empty() || seg == "." || seg == "..")
    {
        return Err(format!("unsafe S3 prefix '{prefix}'"));
    }
    Ok((bucket.to_owned(), prefix.to_owned()))
}

/// Uploads one immutable object via SigV4 `PutObject` with
/// `x-amz-checksum-sha256`, `If-None-Match: *`, and optional `COMPLIANCE`
/// Object Lock retention.
pub fn put_worm_object<T: S3Transport>(
    transport: &T,
    cfg: &S3UploadConfig,
    bucket: &str,
    key: &str,
    content_type: &str,
    body: &[u8],
    retain_until_unix: Option<u64>,
) -> Result<S3UploadReceipt, WitnessError> {
    let clean_key = key.trim_start_matches('/');
    if clean_key.is_empty()
        || clean_key
            .split('/')
            .any(|seg| seg.is_empty() || seg == "." || seg == "..")
    {
        return Err(WitnessError::Append(format!(
            "unsafe S3 object key '{key}'"
        )));
    }
    let url = format!(
        "{}/{}/{}",
        cfg.endpoint.trim_end_matches('/'),
        bucket,
        clean_key
    );
    let digest = Sha256::digest(body);
    let sha256_hex = hex(&digest);
    let checksum_b64 = base64_std_encode(&digest);
    let amz_date = format_rfc3339_utc(unix_now()).replace(['-', ':'], "");
    let retain_str = retain_until_unix.map(format_rfc3339_utc);

    let mut headers: Vec<(&str, &str)> = vec![
        ("content-type", content_type),
        ("x-amz-checksum-sha256", checksum_b64.as_str()),
        ("if-none-match", "*"),
    ];
    if let Some(ref until) = retain_str {
        headers.push(("x-amz-object-lock-mode", "COMPLIANCE"));
        headers.push(("x-amz-object-lock-retain-until-date", until.as_str()));
    }

    let req = sign_s3_request(
        "PUT",
        &url,
        &headers,
        body,
        S3SignParams {
            region: &cfg.region,
            access_key_id: &cfg.access_key_id,
            secret_access_key: &cfg.secret_access_key,
            amz_date: &amz_date,
        },
    );
    transport.put_object(&req)?;
    Ok(S3UploadReceipt {
        uri: format!("s3://{bucket}/{clean_key}"),
        sha256_hex,
        size: body.len() as u64,
        retain_until_unix,
        mode: retain_until_unix.map(|_| "COMPLIANCE".to_owned()),
    })
}

/// S3 Object Lock witness implementing [`Witness`] via SigV4 `PutObject`.
///
/// Each checkpoint is stored under
/// `<prefix>/<log_id>/<tree_size>/<root>.json` with:
/// - `x-amz-object-lock-mode: COMPLIANCE`
/// - `x-amz-object-lock-retain-until-date: <RFC 3339 UTC>`
/// - `If-None-Match: *` (idempotent retry, never overwrites)
///
/// No delete/overwrite API exists on this type or on [`S3Transport`].
pub struct S3ObjectLockWitness<T: S3Transport> {
    config: S3ObjectLockConfig,
    transport: T,
    clock: fn() -> String,
}

impl<T: S3Transport> S3ObjectLockWitness<T> {
    /// Builds the witness over `config` and `transport`.
    #[must_use]
    pub fn new(config: S3ObjectLockConfig, transport: T) -> Self {
        Self {
            config,
            transport,
            clock: || {
                let secs = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|duration| duration.as_secs())
                    .unwrap_or(0);
                // SigV4 uses basic ISO8601: YYYYMMDDTHHMMSSZ
                let rfc3339 = format_rfc3339_utc(secs);
                rfc3339.replace(['-', ':'], "")
            },
        }
    }

    /// Object key for one published record.
    #[must_use]
    pub fn object_key(&self, record: &WitnessRecord) -> String {
        let prefix = self.config.prefix.trim_matches('/');
        let base = format!(
            "{}/{}/{}/{}.json",
            safe_component(&record.log_id),
            record.tree_size,
            record.root,
            self.config.retention.retain_until_rfc3339()
        );
        if prefix.is_empty() {
            base
        } else {
            format!("{prefix}/{base}")
        }
    }

    /// Builds (but does not send) the SigV4 `PutObject` request for `record`.
    #[must_use]
    pub fn put_request(&self, record: &WitnessRecord, amz_date: &str) -> S3Request {
        let key = self.object_key(record);
        let url = format!(
            "{}/{}/{}",
            self.config.endpoint.trim_end_matches('/'),
            self.config.bucket,
            key
        );
        let body = serde_json::to_vec(record).unwrap_or_default();
        let retain_until = self.config.retention.retain_until_rfc3339();
        let headers: Vec<(&str, &str)> = vec![
            (
                "x-amz-object-lock-mode",
                match self.config.retention.mode {
                    RetentionMode::Compliance => "COMPLIANCE",
                },
            ),
            ("x-amz-object-lock-retain-until-date", retain_until.as_str()),
            ("if-none-match", "*"),
        ];
        sign_s3_request(
            "PUT",
            &url,
            &headers,
            &body,
            S3SignParams {
                region: &self.config.region,
                access_key_id: &self.config.access_key_id,
                secret_access_key: &self.config.secret_access_key,
                amz_date,
            },
        )
    }
}

impl<T: S3Transport> Witness for S3ObjectLockWitness<T> {
    fn append(&mut self, record: &WitnessRecord) -> Result<(), WitnessError> {
        let amz_date = (self.clock)();
        let request = self.put_request(record, &amz_date);
        self.transport.put_object(&request)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::Mutex;

    use super::*;

    fn record(root: u8, tree_size: u64) -> WitnessRecord {
        WitnessRecord {
            log_id: "tenant-1".to_owned(),
            tree_size,
            root: nexus_acp::encode_hex(&[root; 32]),
            token: "aabb".to_owned(),
        }
    }

    #[test]
    fn a_compliance_policy_cannot_be_shortened() {
        let policy = RetentionPolicy::compliance(1_900_000_000);
        assert_eq!(policy.mode, RetentionMode::Compliance);
        assert!(policy.active_at(1_899_999_999));
        assert!(!policy.active_at(1_900_000_000));
        assert!(policy.shortens(1_800_000_000));
        assert!(!policy.shortens(2_000_000_000));
    }

    #[test]
    fn worm_witness_appends_durably_and_exposes_no_delete_api() {
        let dir =
            std::env::temp_dir().join(format!("nexus-worm-{}-{}", std::process::id(), unix_now()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut witness = WormWitness::new(&dir, RetentionPolicy::compliance(unix_now() + 86_400))
            .expect("worm witness");
        let first = record(0x11, 3);
        let second = record(0x22, 4);
        witness.append(&first).expect("first append");
        witness.append(&second).expect("second append");
        witness.append(&first).expect("idempotent retry");

        let audit = witness.audit().expect("audit");
        assert_eq!(audit.records, 2);
        assert_eq!(audit.intact, 2);
        assert!(audit.is_intact());
        assert!(audit.expired.is_empty());

        // The operator has &mut witness and still cannot call delete/overwrite:
        // the only file operations are append() and audit(). Trying out of band
        // fails on a read-only published file (Windows) and is always caught by
        // the manifest digest audit if forced.
        let file = std::fs::read_dir(&dir)
            .expect("dir")
            .flatten()
            .map(|entry| entry.path())
            .find(|path| path.extension().is_some_and(|ext| ext == "json"))
            .expect("a published record file");
        let direct_delete = std::fs::remove_file(&file);
        if direct_delete.is_ok() {
            // On platforms where an administrator can bypass the read-only bit,
            // the tamper is detected rather than silently accepted.
            let audit = witness.audit().expect("audit after forced delete");
            assert!(!audit.is_intact());
            assert!(!audit.missing.is_empty());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn sigv4_matches_the_aws_s3_get_object_example() {
        // AWS SigV4 documentation, "Example: GET Object" (s3, us-east-1).
        let request = sign_s3_request(
            "GET",
            "https://examplebucket.s3.amazonaws.com/test.txt",
            &[("range", "bytes=0-9")],
            b"",
            S3SignParams {
                region: "us-east-1",
                access_key_id: "AKIAIOSFODNN7EXAMPLE",
                secret_access_key: "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY",
                amz_date: "20130524T000000Z",
            },
        );
        let auth = request
            .headers
            .iter()
            .find(|(name, _)| name == "authorization")
            .map(|(_, value)| value.as_str())
            .expect("authorization header");
        assert!(
            auth.contains(
                "Signature=f0e8bdb87c964420e857bd35b5d6ed310bd44f0170aba48dd91039c6036bdb41"
            ),
            "unexpected authorization: {auth}"
        );
        assert!(auth.contains("Credential=AKIAIOSFODNN7EXAMPLE/20130524/us-east-1/s3/aws4_request"));
    }

    /// In-memory Object Lock bucket enforcing COMPLIANCE retention: no delete
    /// or overwrite is possible while the lock is active.
    #[derive(Default)]
    struct MockObjectLock {
        objects: Mutex<HashMap<String, Vec<u8>>>,
        rejected_deletes: Mutex<usize>,
    }

    impl MockObjectLock {
        /// Simulates an operator calling DeleteObject with valid credentials.
        fn attempt_delete(
            &self,
            key: &str,
            now: u64,
            retention_until: u64,
        ) -> Result<(), WitnessError> {
            *self.rejected_deletes.lock().expect("lock") += 1;
            if now < retention_until {
                return Err(WitnessError::Append(
                    "AccessDenied: Object Lock COMPLIANCE retention is active".to_owned(),
                ));
            }
            self.objects.lock().expect("lock").remove(key);
            Ok(())
        }

        fn get(&self, key: &str) -> Option<Vec<u8>> {
            self.objects.lock().expect("lock").get(key).cloned()
        }
    }

    impl S3Transport for MockObjectLock {
        fn put_object(&self, request: &S3Request) -> Result<(), WitnessError> {
            let auth = request
                .headers
                .iter()
                .find(|(name, _)| name == "authorization")
                .map(|(_, value)| value.as_str())
                .ok_or_else(|| WitnessError::Append("missing SigV4 header".to_owned()))?;
            if !auth.starts_with("AWS4-HMAC-SHA256 Credential=") || !auth.contains("Signature=") {
                return Err(WitnessError::Append("malformed SigV4 header".to_owned()));
            }
            let mode = request
                .headers
                .iter()
                .find(|(name, _)| name == "x-amz-object-lock-mode")
                .map(|(_, value)| value.as_str());
            if mode != Some("COMPLIANCE") {
                return Err(WitnessError::Append(
                    "Object Lock COMPLIANCE required".to_owned(),
                ));
            }
            if !request.headers.iter().any(|(name, value)| {
                name == "x-amz-object-lock-retain-until-date" && !value.is_empty()
            }) {
                return Err(WitnessError::Append("retention date required".to_owned()));
            }
            let mut objects = self.objects.lock().expect("lock");
            if let Some(existing) = objects.get(&request.url) {
                if existing == &request.body {
                    // 412 PreconditionFailed from If-None-Match: * with an
                    // identical body is the idempotent retry path.
                    return Ok(());
                }
                return Err(WitnessError::Append(
                    "AccessDenied: Object Lock COMPLIANCE forbids overwrite".to_owned(),
                ));
            }
            objects.insert(request.url.clone(), request.body.clone());
            Ok(())
        }
    }

    #[test]
    fn s3_object_lock_witness_signs_puts_and_operator_delete_fails() {
        let until = unix_now() + 86_400;
        let config = S3ObjectLockConfig {
            endpoint: "https://s3.us-east-1.amazonaws.com".to_owned(),
            region: "us-east-1".to_owned(),
            bucket: "nexus-witness-locked".to_owned(),
            prefix: "tenant-1".to_owned(),
            access_key_id: "AKIAEXAMPLE".to_owned(),
            secret_access_key: "secret-example".to_owned(),
            retention: RetentionPolicy::compliance(until),
        };
        let endpoint = config.endpoint.clone();
        let bucket = config.bucket.clone();
        let transport = MockObjectLock::default();
        let mut witness = S3ObjectLockWitness::new(config, &transport);
        let item = record(0x33, 9);
        witness.append(&item).expect("put with object lock");
        let key = witness.object_key(&item);
        let url = format!("{endpoint}/{bucket}/{key}");
        let stored = transport.get(&url).expect("the checkpoint is stored");
        assert_eq!(stored, serde_json::to_vec(&item).expect("record JSON"));

        // Retry is idempotent (If-None-Match: *) and never overwrites.
        witness.append(&item).expect("idempotent retry");
        // The installation operator tries to delete the locked object:
        let denied = transport.attempt_delete(&url, unix_now(), until);
        assert!(denied.is_err(), "COMPLIANCE lock must refuse DeleteObject");
        assert!(
            transport.get(&url).is_some(),
            "published checkpoint survives"
        );
    }

    #[test]
    fn reqwest_s3_transport_sends_signed_compliance_put_and_fails_closed() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::thread;

        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().expect("addr").port();
        let srv = thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept");
            let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(2)));
            let mut buf = vec![0u8; 8192];
            let n = stream.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]).into_owned();
            let _ = stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            let _ = stream.flush();
            req
        });

        let config = S3ObjectLockConfig {
            endpoint: format!("http://127.0.0.1:{port}"),
            region: "us-east-1".to_owned(),
            bucket: "locked-bucket".to_owned(),
            prefix: "prod".to_owned(),
            access_key_id: "AKIATEST".to_owned(),
            secret_access_key: "SECRETTEST".to_owned(),
            retention: RetentionPolicy::compliance(unix_now() + 86_400),
        };
        let transport = ReqwestS3Transport::new(std::time::Duration::from_secs(3)).expect("client");
        let mut witness = S3ObjectLockWitness::new(config, transport);
        witness.append(&record(0x44, 12)).expect("http put ok");
        let req = srv.join().expect("join").to_ascii_lowercase();
        assert!(req.starts_with("put /locked-bucket/prod/"));
        assert!(req.contains("x-amz-object-lock-mode: compliance"));
        assert!(req.contains("if-none-match: *"));
        assert!(req.contains("authorization: aws4-hmac-sha256 credential=akiatest/"));
    }

    #[test]
    fn parse_s3_uri_validates_bucket_and_rejects_traversal() {
        assert_eq!(
            parse_s3_uri("s3://audit-worm-bucket/eu/ai-act/").unwrap(),
            ("audit-worm-bucket".to_owned(), "eu/ai-act".to_owned())
        );
        assert_eq!(
            parse_s3_uri("s3://audit-worm-bucket").unwrap(),
            ("audit-worm-bucket".to_owned(), String::new())
        );
        assert!(parse_s3_uri("https://example.com/bucket").is_err());
        assert!(parse_s3_uri("s3://bucket/../escape").is_err());
        assert!(parse_s3_uri("s3://bucket/a?foo=bar").is_err());
        assert!(parse_s3_uri("s3:///empty").is_err());
    }

    #[test]
    fn put_worm_object_preserves_content_type_checksum_and_compliance_headers() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::thread;

        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().expect("addr").port();
        let srv = thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept");
            let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(2)));
            let mut buf = vec![0u8; 8192];
            let n = stream.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]).into_owned();
            let _ = stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            let _ = stream.flush();
            req
        });
        let cfg = S3UploadConfig {
            endpoint: format!("http://127.0.0.1:{port}"),
            region: "eu-west-1".to_owned(),
            access_key_id: "AKIAWORM".to_owned(),
            secret_access_key: "SECRETWORM".to_owned(),
        };
        let transport = ReqwestS3Transport::new(std::time::Duration::from_secs(3)).expect("client");
        let until = unix_now() + 86_400;
        let receipt = put_worm_object(
            &transport,
            &cfg,
            "ev-bucket",
            "tenant-a/sys-1/pack.bin",
            "application/octet-stream",
            b"binary-bytes",
            Some(until),
        )
        .expect("put_worm_object ok");
        assert_eq!(receipt.uri, "s3://ev-bucket/tenant-a/sys-1/pack.bin");
        assert_eq!(receipt.mode.as_deref(), Some("COMPLIANCE"));
        assert_eq!(receipt.size, 12);

        let req = srv.join().expect("join").to_ascii_lowercase();
        assert!(req.contains("content-type: application/octet-stream"));
        assert!(req.contains("x-amz-checksum-sha256:"));
        assert!(req.contains("x-amz-object-lock-mode: compliance"));
        assert!(req.contains("x-amz-object-lock-retain-until-date:"));
        assert!(req.contains("if-none-match: *"));
    }
}
