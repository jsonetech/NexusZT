//! The verifier-chosen trust policy (D0).
//!
//! Trust is never read from a bundle: issuers, TSA roots and witness keys come
//! exclusively from the [`Policy`] supplied by the verifier out of band. The
//! bundle's `keyDirectory` and `tsaRoots` are declared information only.
//!
//! ```json
//! {
//!   "policyVersion": 1,
//!   "issuers": [{"kid": "...", "publicKey": "<64 hex>"}],
//!   "tsaRoots": ["<DER X.509 certificate in hex>"],
//!   "witnesses": [{"name": "witness.example/w1", "operator": "org-a", "vkey": "<64 hex>"}],
//!   "require": {"issuer": true, "timestamp": true, "witnessQuorum": 2}
//! }
//! ```

use ::der::Decode as _;
use nexus_acp::receipt::decode_hex;
use serde::{Deserialize, Serialize};

use crate::checkpoint_note::{WitnessDirectory, WitnessKey};

/// The only supported policy version.
pub const POLICY_VERSION: u32 = 1;

/// Why a policy could not be read or is not usable.
#[derive(Debug, thiserror::Error)]
pub enum PolicyError {
    /// The text is not JSON of the policy shape.
    #[error("the policy is not valid JSON of its shape: {0}")]
    Json(#[from] serde_json::Error),
    /// The policy declares an unsupported version.
    #[error("unsupported policy version {0}; expected {POLICY_VERSION}")]
    UnsupportedVersion(u32),
    /// A hex field is not valid hexadecimal.
    #[error("{field} is not hex: {error}")]
    InvalidHex {
        /// Name of the offending field.
        field: &'static str,
        /// Decoder error.
        error: String,
    },
    /// A key has the wrong byte length.
    #[error("{field} must be {expected} bytes, got {actual}")]
    InvalidLength {
        /// Name of the offending field.
        field: &'static str,
        /// Required length.
        expected: usize,
        /// Actual length.
        actual: usize,
    },
    /// A DER X.509 TSA root could not be parsed.
    #[error("tsaRoots[{index}] is not a DER X.509 certificate: {error}")]
    InvalidTsaRoot {
        /// Index in `tsaRoots`.
        index: usize,
        /// Parser error.
        error: String,
    },
    /// An issuer entry has an empty key id.
    #[error("an issuer entry has an empty key id")]
    EmptyIssuerKid,
    /// Two issuer entries declare the same key id.
    #[error("issuers list key id {0} twice")]
    DuplicateIssuer(String),
    /// Two witness entries share a name, operator or verifying key.
    #[error("witnesses are not distinct: {0}")]
    DuplicateWitness(String),
}

/// A trusted issuer: key id and Ed25519 public key chosen by the verifier.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PolicyIssuer {
    /// Key id the receipt must carry (`kid`).
    #[serde(alias = "key_id")]
    pub kid: String,
    /// 32-byte Ed25519 public key in hex.
    #[serde(alias = "public_key")]
    pub public_key: String,
}

/// A trusted witness chosen by the verifier, with its operator identity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PolicyWitness {
    /// Witness name as it appears on checkpoint cosignature lines.
    pub name: String,
    /// Legal/operating entity; a quorum needs distinct operators.
    pub operator: String,
    /// 32-byte Ed25519 verifying key in hex.
    #[serde(alias = "vkey_hex", alias = "publicKey")]
    pub vkey: String,
}

/// Requirements the CLI enforces in its exit status.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PolicyRequirements {
    /// Require the receipt key to be listed in `issuers` (`ISSUER_TRUSTED`).
    #[serde(default)]
    pub issuer: bool,
    /// Require a timestamp token chaining to `tsaRoots` (`timestamped`).
    #[serde(default)]
    pub timestamp: bool,
    /// Minimum number of distinct witness operators (`witnessed`).
    #[serde(default, alias = "witness_quorum")]
    pub witness_quorum: usize,
}

/// The verifier's external trust anchors and requirements.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Policy {
    /// Policy format version; only [`POLICY_VERSION`] is accepted.
    #[serde(alias = "policy_version")]
    pub policy_version: u32,
    /// Trusted receipt issuers.
    #[serde(default)]
    pub issuers: Vec<PolicyIssuer>,
    /// Trusted RFC 3161 TSA root certificates, DER in hex.
    #[serde(default, alias = "tsa_roots")]
    pub tsa_roots: Vec<String>,
    /// Trusted checkpoint witnesses.
    #[serde(default)]
    pub witnesses: Vec<PolicyWitness>,
    /// What the caller demands beyond core coherence.
    #[serde(default)]
    pub require: PolicyRequirements,
}

impl Policy {
    /// Parses and validates a policy from JSON text.
    ///
    /// # Errors
    ///
    /// Returns [`PolicyError`] for malformed JSON, an unsupported version,
    /// invalid hex/lengths or duplicate trust anchors.
    pub fn from_json(text: &str) -> Result<Self, PolicyError> {
        let policy: Self = serde_json::from_str(text)?;
        policy.validate()?;
        Ok(policy)
    }

    /// Checks the structural invariants of a parsed policy.
    ///
    /// # Errors
    ///
    /// Returns [`PolicyError`] when any anchor is unusable or ambiguous.
    pub fn validate(&self) -> Result<(), PolicyError> {
        if self.policy_version != POLICY_VERSION {
            return Err(PolicyError::UnsupportedVersion(self.policy_version));
        }
        let mut kids = std::collections::BTreeSet::new();
        for issuer in &self.issuers {
            if issuer.kid.is_empty() {
                return Err(PolicyError::EmptyIssuerKid);
            }
            let bytes =
                decode_hex(&issuer.public_key).map_err(|error| PolicyError::InvalidHex {
                    field: "issuers[].publicKey",
                    error: error.to_string(),
                })?;
            if bytes.len() != 32 {
                return Err(PolicyError::InvalidLength {
                    field: "issuers[].publicKey",
                    expected: 32,
                    actual: bytes.len(),
                });
            }
            if !kids.insert(issuer.kid.as_str()) {
                return Err(PolicyError::DuplicateIssuer(issuer.kid.clone()));
            }
        }
        for (index, der) in self.tsa_roots.iter().enumerate() {
            let bytes = decode_hex(der).map_err(|error| PolicyError::InvalidHex {
                field: "tsaRoots[]",
                error: error.to_string(),
            })?;
            if let Err(error) = ::x509_cert::Certificate::from_der(&bytes) {
                return Err(PolicyError::InvalidTsaRoot {
                    index,
                    error: error.to_string(),
                });
            }
        }
        self.witness_directory()?
            .validate()
            .map_err(|error| PolicyError::DuplicateWitness(error.to_string()))?;
        Ok(())
    }

    /// Looks up the trusted issuer for `kid`.
    #[must_use]
    pub fn issuer(&self, kid: &str) -> Option<&PolicyIssuer> {
        self.issuers.iter().find(|issuer| issuer.kid == kid)
    }

    /// Decodes the policy's TSA roots as DER certificates.
    #[must_use]
    pub fn tsa_root_ders(&self) -> Vec<Vec<u8>> {
        self.tsa_roots
            .iter()
            .filter_map(|hex| decode_hex(hex).ok())
            .collect()
    }

    /// Converts the policy's witnesses into the offline witness directory.
    ///
    /// # Errors
    ///
    /// Returns [`PolicyError::InvalidHex`] or [`PolicyError::InvalidLength`]
    /// when a `vkey` is not a 32-byte Ed25519 verifying key.
    pub fn witness_directory(&self) -> Result<WitnessDirectory, PolicyError> {
        let mut witnesses = Vec::with_capacity(self.witnesses.len());
        for witness in &self.witnesses {
            let bytes = decode_hex(&witness.vkey).map_err(|error| PolicyError::InvalidHex {
                field: "witnesses[].vkey",
                error: error.to_string(),
            })?;
            let key: [u8; 32] =
                bytes
                    .try_into()
                    .map_err(|v: Vec<u8>| PolicyError::InvalidLength {
                        field: "witnesses[].vkey",
                        expected: 32,
                        actual: v.len(),
                    })?;
            witnesses.push(WitnessKey {
                witness_id: witness.name.clone(),
                operator_id: witness.operator.clone(),
                public_key: key,
                ml_dsa44_public_key: None,
            });
        }
        Ok(WitnessDirectory { witnesses })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_minimal_policy_parses_with_defaults() {
        let policy = Policy::from_json(r#"{"policyVersion": 1}"#).expect("parse");
        assert_eq!(policy.policy_version, 1);
        assert!(policy.issuers.is_empty());
        assert_eq!(policy.require, PolicyRequirements::default());
    }

    #[test]
    fn snake_case_aliases_and_camel_case_parse_alike() {
        let camel = Policy::from_json(
            r#"{
                "policyVersion": 1,
                "issuers": [{"kid": "aa", "publicKey": "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f"}],
                "witnesses": [{"name": "w1", "operator": "org-a", "vkey": "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f"}],
                "require": {"issuer": true, "timestamp": true, "witnessQuorum": 2}
            }"#,
        )
        .expect("camel");
        let snake = Policy::from_json(
            r#"{
                "policy_version": 1,
                "issuers": [{"kid": "aa", "public_key": "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f"}],
                "witnesses": [{"name": "w1", "operator": "org-a", "vkey": "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f"}],
                "require": {"issuer": true, "timestamp": true, "witness_quorum": 2}
            }"#,
        )
        .expect("snake");
        assert_eq!(camel, snake);
        assert_eq!(camel.require.witness_quorum, 2);
    }

    #[test]
    fn bad_version_hex_and_duplicate_operators_are_rejected() {
        assert!(matches!(
            Policy::from_json(r#"{"policyVersion": 2}"#).unwrap_err(),
            PolicyError::UnsupportedVersion(2)
        ));
        assert!(matches!(
            Policy::from_json(r#"{"policyVersion":1,"issuers":[{"kid":"a","publicKey":"zz"}]}"#)
                .unwrap_err(),
            PolicyError::InvalidHex { .. }
        ));
        let key = "00".repeat(32);
        let dup = format!(
            r#"{{"policyVersion":1,"witnesses":[
                {{"name":"w1","operator":"org-a","vkey":"{key}"}},
                {{"name":"w2","operator":"org-a","vkey":"{key}"}}
            ]}}"#
        );
        assert!(matches!(
            Policy::from_json(&dup).unwrap_err(),
            PolicyError::DuplicateWitness(_)
        ));
    }
}
