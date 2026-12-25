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
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use nexus_acp::{encode_hex, receipt::decode_hex};
use serde::{Deserialize, Serialize};

use crate::checkpoint_note::{WitnessDirectory, WitnessKey};

/// Serde helper: serializes/deserializes `[u8; 4]` as hex (8 hex chars).
mod hex4 {
    use serde::{de::Error as _, Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(value: &[u8; 4], serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&nexus_acp::encode_hex(value))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<[u8; 4], D::Error> {
        let text = String::deserialize(deserializer)?;
        let bytes = nexus_acp::receipt::decode_hex(&text).map_err(D::Error::custom)?;
        bytes
            .try_into()
            .map_err(|_| D::Error::custom("expected 4 bytes"))
    }
}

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
    /// A log entry's key id does not match `SHA-256(origin ‖ 0x0A ‖ 0x01 ‖ pubkey)[:4]`.
    #[error("logs[{index}] key id {expected:?} does not match its origin and public key")]
    InvalidLogKeyId {
        /// Index in `logs`.
        index: usize,
        /// Expected key id as hex.
        expected: String,
    },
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
    /// 32-byte Ed25519 verifying key, hex or C2SP base64.
    #[serde(alias = "vkey_hex", alias = "publicKey")]
    pub vkey: String,
}

/// A trusted log checkpoint key declared by the verifier's policy.
///
/// G3: the origin can be any string declared in policy, not only
/// `nexus-zt.log/<opaque-hex>`. G4: the `vkey` accepts both hex-32-byte and
/// C2SP base64 formats.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PolicyLog {
    /// The origin this log key signs (any string declared in policy).
    pub origin: String,
    /// `SHA-256(origin ‖ 0x0A ‖ 0x01 ‖ public_key)[:4]`.
    #[serde(with = "crate::policy::hex4")]
    pub key_id: [u8; 4],
    /// 32-byte Ed25519 log checkpoint public key, hex or C2SP base64.
    #[serde(with = "hex_or_c2sp32")]
    pub public_key: [u8; 32],
}

impl PolicyLog {
    /// Converts this policy log entry into a [`LogVkey`].
    #[must_use]
    pub fn to_log_vkey(&self) -> crate::checkpoint_note::LogVkey {
        crate::checkpoint_note::LogVkey::new(&self.origin, self.public_key)
    }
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
    /// Trusted log checkpoint keys (G2). Each entry declares an origin, key id
    /// and public key used to verify a note's log signature.
    #[serde(default)]
    pub logs: Vec<PolicyLog>,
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
        for (index, log) in self.logs.iter().enumerate() {
            let expected = crate::checkpoint_note::key_id(
                &log.origin,
                crate::checkpoint_note::SignatureType::Log,
                &log.public_key,
            );
            if log.key_id != expected {
                return Err(PolicyError::InvalidLogKeyId {
                    index,
                    expected: encode_hex(&expected),
                });
            }
        }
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
            let bytes =
                decode_hex_or_c2sp(&witness.vkey).map_err(|error| PolicyError::InvalidHex {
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

    #[test]
    fn c2sp_vkey_accepts_base64_and_hex() {
        let key_hex = "00".repeat(32);
        let key_b64 = BASE64.encode([0u8; 32]);

        // Hex form still works
        let hex_policy: Policy = serde_json::from_str(&format!(
            r#"{{"policyVersion":1,"witnesses":[{{"name":"w1","operator":"org-a","vkey":"{key_hex}"}}]}}"#
        ))
        .expect("hex vkey parses");
        assert_eq!(hex_policy.witnesses[0].vkey, key_hex);

        // C2SP base64 form is accepted at the raw string level
        let c2sp_policy: Policy = serde_json::from_str(&format!(
            r#"{{"policyVersion":1,"witnesses":[{{"name":"w1","operator":"org-a","vkey":"{key_b64}"}}]}}"#
        ))
        .expect("c2sp vkey parses");
        assert_eq!(c2sp_policy.witnesses[0].vkey, key_b64);
    }
}

/// Decodes a verifying key string that may be hex (64 chars = 32 bytes) or
/// C2SP base64 (44 chars = 32 bytes). Tries hex first, then base64.
pub fn decode_hex_or_c2sp(text: &str) -> Result<Vec<u8>, String> {
    if let Ok(bytes) = decode_hex(text) {
        return Ok(bytes);
    }
    BASE64
        .decode(text)
        .map_err(|error| format!("not hex and not base64: {error}"))
}

/// Serde helper: serializes/deserializes `[u8; 32]` as hex or C2SP base64.
mod hex_or_c2sp32 {
    use super::*;
    use serde::{de::Error as _, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(value: &[u8; 32], serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&encode_hex(value))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<[u8; 32], D::Error> {
        let text = String::deserialize(deserializer)?;
        let bytes = decode_hex_or_c2sp(&text).map_err(D::Error::custom)?;
        let len = bytes.len();
        bytes
            .try_into()
            .map_err(|_| D::Error::custom(format!("expected 32 bytes, got {len}")))
    }
}

impl Policy {
    /// Finds the trusted log key for `origin`, if any.
    ///
    /// G3: matches any origin declared in the policy's `logs`, not only
    /// `nexus-zt.log/<opaque-hex>` origins.
    #[must_use]
    pub fn log_for_origin(&self, origin: &str) -> Option<&PolicyLog> {
        self.logs.iter().find(|log| log.origin == origin)
    }
}
