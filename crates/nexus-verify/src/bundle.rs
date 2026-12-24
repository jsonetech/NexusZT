//! The bundle model the verifier reads.

use nexus_acp::receipt::SignedReceipt;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::keydir::KeyDirectory;
use crate::redaction::RedactionDescriptor;

/// One self-contained anchor evidence bundle.
///
/// Field names are the bundle's own in camelCase; the snake_case spellings of
/// the gateway's file form (`leaf_index`, `tree_size`, `inclusion_proof`, ...)
/// are accepted too, so one JSON works with both verifiers.
///
/// Besides the fields the gateway's `POST /v1/verify` already reads, a bundle
/// may carry:
///
/// - `keyDirectory`: whose signing key the receipt claims to use (see
///   [`KeyDirectory`]);
/// - `payload`: the attested content for display, outside the signed receipt;
/// - `redaction`: which `payload` fields the producer exported hash-only (see
///   [`RedactionDescriptor`]).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Bundle {
    /// The signed receipt, exactly as the log stores it.
    pub receipt: SignedReceipt,
    /// Index of the receipt's leaf in the tree.
    #[serde(alias = "leaf_index")]
    pub leaf_index: u64,
    /// Size of the tree the checkpoint commits to.
    #[serde(alias = "tree_size")]
    pub tree_size: u64,
    /// The checkpoint root (64 lowercase hex characters).
    pub root: String,
    /// The RFC 9162 inclusion proof, bottom-up, one 64-hex hash per element.
    #[serde(alias = "inclusion_proof")]
    pub inclusion_proof: Vec<String>,
    /// The previous receipt hash the chain should link to, when the caller
    /// has the predecessor.
    #[serde(default, alias = "expected_prev_hash")]
    pub expected_prev_hash: Option<String>,
    /// The RFC 3161 `TimeStampResp` over the checkpoint root bytes (hex DER).
    #[serde(default, alias = "tsa_token")]
    pub tsa_token: Option<String>,
    /// Trusted TSA roots (hex DER X.509 certificates).
    #[serde(default, alias = "tsa_roots")]
    pub tsa_roots: Vec<String>,
    /// The key directory that says whose key signed the receipt.
    #[serde(default, alias = "key_directory")]
    pub key_directory: Option<KeyDirectory>,
    /// The attested content for display, outside the signed receipt.
    #[serde(default)]
    pub payload: Option<Value>,
    /// Selective-redaction descriptor of the `payload`.
    #[serde(default)]
    pub redaction: Option<RedactionDescriptor>,
}

/// Why a bundle could not be read.
#[derive(Debug, thiserror::Error)]
pub enum BundleError {
    /// The text is not JSON of the bundle shape.
    #[error("the bundle is not valid JSON of its shape: {0}")]
    Json(#[from] serde_json::Error),
}

impl Bundle {
    /// Parses a bundle from JSON text.
    ///
    /// # Errors
    ///
    /// Returns [`BundleError`] when the text is not JSON, or when a field has
    /// the wrong type or a required one is missing.
    pub fn from_json(text: &str) -> Result<Self, BundleError> {
        Ok(serde_json::from_str(text)?)
    }

    /// Parses a bundle from JSON bytes.
    ///
    /// # Errors
    ///
    /// Returns [`BundleError`] for the same reasons as [`Bundle::from_json`].
    pub fn from_slice(bytes: &[u8]) -> Result<Self, BundleError> {
        Ok(serde_json::from_slice(bytes)?)
    }

    /// The JSON form of this bundle.
    ///
    /// # Errors
    ///
    /// Returns [`BundleError`] if a value cannot be serialized (never for a
    /// bundle parsed from JSON).
    pub fn to_json(&self) -> Result<String, BundleError> {
        Ok(serde_json::to_string(self)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snake_case_aliases_parse_to_the_same_bundle() {
        let text = r#"{
            "receipt": {
                "receipt": {"v": "1.2", "kind": "decision", "alg": "Ed25519", "seq": 0},
                "payloadSha256": "00",
                "signatureHex": "00",
                "publicKeyHex": "00",
                "kid": "00",
                "alg": "Ed25519"
            },
            "leaf_index": 1,
            "tree_size": 2,
            "root": "aa",
            "inclusion_proof": [],
            "expected_prev_hash": null,
            "tsa_token": null,
            "tsa_roots": [],
            "key_directory": {"keys": []}
        }"#;
        let bundle = Bundle::from_json(text).expect("aliases parse");
        assert_eq!(bundle.leaf_index, 1);
        assert_eq!(bundle.tree_size, 2);
        assert!(bundle.key_directory.is_some());
        let camel = bundle.to_json().expect("serializes");
        assert!(camel.contains("\"leafIndex\":1"), "{camel}");
    }

    #[test]
    fn a_missing_required_field_is_a_typed_error() {
        let error = Bundle::from_json(r#"{"root": "aa"}"#).expect_err("no receipt");
        assert!(error.to_string().contains("receipt"), "{error}");
    }
}
