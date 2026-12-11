//! Canonical JSON serialization, SHA-256 hashing, and Ed25519 receipt signing.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

use nexus_crypto::{verify_ed25519_receipt, Ed25519ReceiptSigner};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

use crate::policy::{Budget, Decision, Verdict};

/// Errors produced during receipt signing, verification, or persistence.
#[derive(Debug, thiserror::Error)]
pub enum ReceiptError {
    /// Failed to decode hex-encoded key or signature.
    #[error("invalid hex encoding: {0}")]
    InvalidHex(String),
    /// Key or signature length did not match Ed25519 requirements.
    #[error("invalid length: expected {expected} bytes, got {actual}")]
    InvalidLength {
        /// Expected byte length.
        expected: usize,
        /// Actual decoded byte length.
        actual: usize,
    },
    /// Ed25519 signature or payload hash verification failed.
    #[error("receipt verification failed: {0}")]
    VerificationFailed(String),
    /// File I/O or JSON serialization error.
    #[error("receipt store I/O error: {0}")]
    Io(#[from] std::io::Error),
    /// JSON parsing error.
    #[error("receipt JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

/// Signed audit receipt emitted for an intercepted ACP decision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignedReceipt {
    /// Canonical receipt payload.
    pub receipt: Value,
    /// Lowercase hex SHA-256 of `canonical(&receipt)`.
    pub payload_sha256: String,
    /// Lowercase hex 64-byte Ed25519 signature over `canonical(&receipt)`.
    pub signature_hex: String,
    /// Lowercase hex 32-byte Ed25519 verifying key.
    pub public_key_hex: String,
}

/// Recursively sorts all JSON object keys lexicographically and serializes without whitespace.
#[must_use]
pub fn canonical(v: &Value) -> Vec<u8> {
    let sorted = sort_value(v);
    serde_json::to_vec(&sorted).unwrap_or_default()
}

fn sort_value(v: &Value) -> Value {
    match v {
        Value::Object(map) => {
            let mut btree = BTreeMap::new();
            for (k, val) in map {
                btree.insert(k.clone(), sort_value(val));
            }
            let mut ordered = Map::new();
            for (k, val) in btree {
                ordered.insert(k, val);
            }
            Value::Object(ordered)
        }
        Value::Array(arr) => Value::Array(arr.iter().map(sort_value).collect()),
        other => other.clone(),
    }
}

/// Computes lowercase hexadecimal SHA-256 of `bytes`.
#[must_use]
pub fn sha256_hex(bytes: &[u8]) -> String {
    encode_hex(&Sha256::digest(bytes))
}

/// Builds the canonical v1 audit receipt JSON payload.
#[must_use]
pub fn build(
    params: &Value,
    verdict: &Verdict,
    policy_hash: &str,
    budget: &Budget,
    ts: &str,
) -> Value {
    let decision_str = match verdict.decision {
        Decision::Allow => "allow",
        Decision::Deny => "deny",
        Decision::Ask => "ask",
        Decision::Cancelled => "cancelled",
    };

    serde_json::json!({
        "v": 1,
        "ts": ts,
        "sessionId": params["sessionId"],
        "toolCallId": params["toolCall"]["toolCallId"],
        "decision": decision_str,
        "optionId": verdict.option_id,
        "ruleId": verdict.rule_id,
        "toolKind": params["toolCall"]["kind"],
        "policyHash": policy_hash,
        "requestHash": sha256_hex(&canonical(params)),
        "budgetUsed": {
            "toolCalls": budget.tool_calls,
            "execute": budget.execute,
        }
    })
}

/// Signs `receipt` using `signer` over `canonical(&receipt)`.
#[must_use]
pub fn sign_receipt(signer: &Ed25519ReceiptSigner, receipt: Value) -> SignedReceipt {
    let canon = canonical(&receipt);
    let payload_sha256 = sha256_hex(&canon);
    let sig = signer.sign(&canon);
    let pk = signer.public_key_bytes();

    SignedReceipt {
        receipt,
        payload_sha256,
        signature_hex: encode_hex(&sig),
        public_key_hex: encode_hex(&pk),
    }
}

/// Verifies both the SHA-256 payload digest and the Ed25519 signature of `signed`.
///
/// # Errors
///
/// Returns [`ReceiptError`] if decoding fails, the payload hash mismatches, or
/// the Ed25519 signature is invalid.
pub fn verify_receipt(signed: &SignedReceipt) -> Result<(), ReceiptError> {
    let canon = canonical(&signed.receipt);
    let expected_hash = sha256_hex(&canon);
    if expected_hash != signed.payload_sha256 {
        return Err(ReceiptError::VerificationFailed(
            "payload SHA-256 mismatch".to_owned(),
        ));
    }

    let pk_bytes = decode_hex(&signed.public_key_hex)?;
    let pk: [u8; 32] = pk_bytes
        .try_into()
        .map_err(|v: Vec<u8>| ReceiptError::InvalidLength {
            expected: 32,
            actual: v.len(),
        })?;

    let sig_bytes = decode_hex(&signed.signature_hex)?;
    let sig: [u8; 64] = sig_bytes
        .try_into()
        .map_err(|v: Vec<u8>| ReceiptError::InvalidLength {
            expected: 64,
            actual: v.len(),
        })?;

    verify_ed25519_receipt(&pk, &canon, &sig)
        .map_err(|err| ReceiptError::VerificationFailed(err.to_string()))
}

/// Append-only JSONL store for signed ACP receipts.
#[derive(Debug, Clone)]
pub struct ReceiptStore {
    path: PathBuf,
}

impl ReceiptStore {
    /// Creates a new receipt store backed by `path`.
    #[must_use]
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Returns the underlying JSONL file path.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Appends a signed receipt as a single JSON line.
    ///
    /// # Errors
    ///
    /// Returns [`ReceiptError`] if creating parent directories, serializing, or
    /// writing fails.
    pub fn append(&self, receipt: &SignedReceipt) -> Result<(), ReceiptError> {
        if let Some(parent) = self.path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        let line = serde_json::to_string(receipt)?;
        writeln!(file, "{line}")?;
        Ok(())
    }

    /// Reads up to `limit` most recent receipts (newest first).
    ///
    /// # Errors
    ///
    /// Returns [`ReceiptError`] if reading or parsing fails.
    pub fn read_recent(&self, limit: usize) -> Result<Vec<SignedReceipt>, ReceiptError> {
        if !self.path.exists() {
            return Ok(Vec::new());
        }
        let file = fs::File::open(&self.path)?;
        let reader = BufReader::new(file);
        let mut items = Vec::new();
        for line in reader.lines() {
            let line = line?;
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            items.push(serde_json::from_str::<SignedReceipt>(trimmed)?);
        }
        items.reverse();
        items.truncate(limit);
        Ok(items)
    }
}

/// Encodes `bytes` as lowercase hexadecimal.
#[must_use]
pub fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

/// Decodes a hexadecimal string into raw bytes.
///
/// # Errors
///
/// Returns [`ReceiptError::InvalidHex`] if the length is odd or any character is non-hex.
pub fn decode_hex(s: &str) -> Result<Vec<u8>, ReceiptError> {
    if !s.len().is_multiple_of(2) {
        return Err(ReceiptError::InvalidHex("odd hex string length".to_owned()));
    }
    let mut out = Vec::with_capacity(s.len() / 2);
    for chunk in s.as_bytes().as_chunks::<2>().0 {
        let hi = hex_nibble(chunk[0])?;
        let lo = hex_nibble(chunk[1])?;
        out.push((hi << 4) | lo);
    }
    Ok(out)
}

fn hex_nibble(b: u8) -> Result<u8, ReceiptError> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(ReceiptError::InvalidHex(format!(
            "invalid hex byte 0x{b:02x}"
        ))),
    }
}
