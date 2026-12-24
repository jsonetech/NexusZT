//! The key directory: whose signing key a receipt claims to use.
//!
//! Format (JSON, one file):
//!
//! ```json
//! {
//!   "keys": [
//!     {
//!       "kid": "a1b2c3d4e5f60718",
//!       "publicKey": "<64 hex: the 32-byte Ed25519 key>",
//!       "fingerprint": "<64 hex: SHA-256 of the public key>",
//!       "label": "ACME installation key"
//!     }
//!   ]
//! }
//! ```
//!
//! `kid` is the first 8 bytes of the fingerprint, hex (`compute_kid`), and
//! `label` is optional. The directory travels inside the bundle, so it is the
//! producer's claim, not an independent trust source: the verifier reports an
//! unknown key id as a failure ([`crate::VerifyCode::UnknownIssuer`]) and a
//! match as "the receipt key is the one listed", never as "the key is
//! trusted".

use nexus_acp::receipt::{compute_kid, decode_hex, encode_hex};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// One key the directory knows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyEntry {
    /// 16-char lowercase hex key id (`SHA-256(pubkey)[0..8]`).
    pub kid: String,
    /// The 32-byte Ed25519 public key, lowercase hex.
    pub public_key: String,
    /// SHA-256 of the public key, lowercase hex (the key id is its prefix).
    pub fingerprint: String,
    /// Human-readable name of the key; optional and never trusted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

/// Why a key entry cannot be used.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum KeyEntryError {
    /// The public key is not hex.
    #[error("the public key is not hex: {0}")]
    NotHex(String),
    /// The public key does not decode to 32 bytes.
    #[error("the public key is {0} bytes, not 32")]
    WrongLength(usize),
}

impl KeyEntry {
    /// The 32-byte public key.
    ///
    /// # Errors
    ///
    /// Returns [`KeyEntryError`] when `publicKey` is not 32 hex-encoded bytes.
    pub fn public_key_bytes(&self) -> Result<[u8; 32], KeyEntryError> {
        let bytes = decode_hex(&self.public_key)
            .map_err(|error| KeyEntryError::NotHex(error.to_string()))?;
        bytes
            .try_into()
            .map_err(|value: Vec<u8>| KeyEntryError::WrongLength(value.len()))
    }

    /// SHA-256 of the public key, lowercase hex: what `fingerprint` must hold.
    ///
    /// # Errors
    ///
    /// Returns [`KeyEntryError`] when `publicKey` is not 32 hex-encoded bytes.
    pub fn computed_fingerprint(&self) -> Result<String, KeyEntryError> {
        Ok(encode_hex(&Sha256::digest(self.public_key_bytes()?)))
    }

    /// The key id the public key hashes to: what `kid` must hold.
    ///
    /// # Errors
    ///
    /// Returns [`KeyEntryError`] when `publicKey` is not 32 hex-encoded bytes.
    pub fn computed_kid(&self) -> Result<String, KeyEntryError> {
        Ok(compute_kid(&self.public_key_bytes()?))
    }
}

/// The JSON key directory loaded by the verifier.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyDirectory {
    /// The keys, in file order.
    #[serde(default)]
    pub keys: Vec<KeyEntry>,
}

/// Why a key directory could not be read.
#[derive(Debug, thiserror::Error)]
pub enum KeyDirectoryError {
    /// The text is not JSON of the directory shape.
    #[error("the key directory is not valid JSON of its shape: {0}")]
    Json(#[from] serde_json::Error),
}

impl KeyDirectory {
    /// Parses a key directory from JSON text.
    ///
    /// # Errors
    ///
    /// Returns [`KeyDirectoryError`] when the text is not JSON of the
    /// directory shape.
    pub fn from_json(text: &str) -> Result<Self, KeyDirectoryError> {
        Ok(serde_json::from_str(text)?)
    }

    /// Parses a key directory from JSON bytes.
    ///
    /// # Errors
    ///
    /// Returns [`KeyDirectoryError`] for the same reasons as
    /// [`KeyDirectory::from_json`].
    pub fn from_slice(bytes: &[u8]) -> Result<Self, KeyDirectoryError> {
        Ok(serde_json::from_slice(bytes)?)
    }

    /// The entry whose `kid` is `kid`.
    #[must_use]
    pub fn get(&self, kid: &str) -> Option<&KeyEntry> {
        self.keys.iter().find(|entry| entry.kid == kid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_entry_hashes_to_its_own_fingerprint_and_kid() {
        let entry = KeyEntry {
            kid: "21fe31dfa154a261".to_owned(),
            public_key: "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a"
                .to_owned(),
            fingerprint: "21fe31dfa154a261626bf854046fd2271b7bed4b6abe45aa58877ef47f9721b9"
                .to_owned(),
            label: None,
        };
        assert_eq!(entry.computed_kid().expect("kid"), "21fe31dfa154a261");
        assert_eq!(
            entry.computed_fingerprint().expect("fingerprint"),
            "21fe31dfa154a261626bf854046fd2271b7bed4b6abe45aa58877ef47f9721b9"
        );
    }

    #[test]
    fn a_directory_parses_and_looks_up_by_kid() {
        let text =
            r#"{"keys": [{"kid": "00", "publicKey": "00", "fingerprint": "00", "label": "x"}]}"#;
        let dir = KeyDirectory::from_json(text).expect("directory");
        assert_eq!(dir.keys.len(), 1);
        assert_eq!(dir.get("00").expect("entry").label.as_deref(), Some("x"));
        assert!(dir.get("01").is_none());
    }
}
