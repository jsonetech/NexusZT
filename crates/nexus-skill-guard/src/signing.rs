// SPDX-License-Identifier: Apache-2.0
//! Deterministic directory hashing and OpenSSF Model Signing (OMS) verification SPI.

use std::collections::BTreeMap;

use aws_lc_rs::signature::{
    UnparsedPublicKey, ECDSA_P256_SHA256_ASN1, ECDSA_P384_SHA384_ASN1, ED25519,
    RSA_PKCS1_2048_8192_SHA256, RSA_PKCS1_2048_8192_SHA384, RSA_PKCS1_2048_8192_SHA512,
};
use der::asn1::ObjectIdentifier;
use der::Decode;
use sha2::{Digest, Sha256};
use thiserror::Error;
use x509_cert::Certificate;

const OID_EC_PUBLIC_KEY: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.10045.2.1");
const OID_SECP256R1: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.10045.3.1.7");
const OID_SECP384R1: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.3.132.0.34");
const OID_RSA_ENCRYPTION: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.1.1");
const OID_ED25519: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.3.101.112");

/// Errors when computing a deterministic skill directory digest.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum SkillDigestError {
    #[error("empty skill bundle")]
    EmptyBundle,
}

/// Errors returned by [`SkillSignatureVerifier`] implementations.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum SkillSignatureError {
    #[error("signature verification failed: {0}")]
    InvalidSignature(String),
    #[error("missing trust anchor certificate")]
    MissingTrustAnchor,
    #[error("invalid trust anchor certificate: {0}")]
    InvalidTrustAnchor(String),
    #[error("unsupported public key algorithm: {0}")]
    UnsupportedAlgorithm(String),
}

/// SPI port for verifying detached OpenSSF Model Signing (`skill.oms.sig` /
/// `plugin.oms.sig`) signatures against a pinned trust anchor (e.g.
/// `nv-agent-root-cert.pem`).
pub trait SkillSignatureVerifier: Send + Sync {
    /// Verify `signature_bytes` over the canonical `bundle_digest` (32 bytes SHA-256).
    fn verify_bundle_digest(
        &self,
        bundle_digest: &[u8; 32],
        signature_bytes: &[u8],
    ) -> Result<(), SkillSignatureError>;
}

/// Fail-closed X.509 public-key verifier implementing [`SkillSignatureVerifier`].
///
/// Accepts a DER-encoded X.509 certificate (or standard PEM certificate block
/// such as `nv-agent-root-cert.pem`) and verifies detached signatures over the
/// canonical 32-byte SHA-256 bundle digest using `aws-lc-rs`:
/// - Ed25519
/// - ECDSA P-256 / SHA-256 (ASN.1 DER)
/// - ECDSA P-384 / SHA-384 (ASN.1 DER)
/// - RSA-PKCS1-v1.5 (2048–8192 bit, SHA-256 / SHA-384 / SHA-512)
#[derive(Debug, Clone)]
pub struct X509OmsVerifier {
    algorithm: KeyAlgorithm,
    spki_key_bytes: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KeyAlgorithm {
    Ed25519,
    EcdsaP256,
    EcdsaP384,
    Rsa,
}

impl X509OmsVerifier {
    /// Build a verifier from a DER-encoded X.509 certificate.
    pub fn from_der(cert_der: &[u8]) -> Result<Self, SkillSignatureError> {
        if cert_der.is_empty() {
            return Err(SkillSignatureError::MissingTrustAnchor);
        }
        let cert = Certificate::from_der(cert_der)
            .map_err(|e| SkillSignatureError::InvalidTrustAnchor(e.to_string()))?;
        let spki = &cert.tbs_certificate.subject_public_key_info;
        let oid = spki.algorithm.oid;
        let algorithm = if oid == OID_ED25519 {
            KeyAlgorithm::Ed25519
        } else if oid == OID_RSA_ENCRYPTION {
            KeyAlgorithm::Rsa
        } else if oid == OID_EC_PUBLIC_KEY {
            let curve_oid = spki
                .algorithm
                .parameters
                .as_ref()
                .and_then(|p| p.decode_as::<ObjectIdentifier>().ok())
                .ok_or_else(|| {
                    SkillSignatureError::UnsupportedAlgorithm(
                        "EC public key missing named curve OID".to_owned(),
                    )
                })?;
            if curve_oid == OID_SECP256R1 {
                KeyAlgorithm::EcdsaP256
            } else if curve_oid == OID_SECP384R1 {
                KeyAlgorithm::EcdsaP384
            } else {
                return Err(SkillSignatureError::UnsupportedAlgorithm(
                    curve_oid.to_string(),
                ));
            }
        } else {
            return Err(SkillSignatureError::UnsupportedAlgorithm(oid.to_string()));
        };

        let key_bytes = spki
            .subject_public_key
            .as_bytes()
            .ok_or_else(|| {
                SkillSignatureError::InvalidTrustAnchor("public key bit string is not byte-aligned".to_owned())
            })?
            .to_vec();
        if key_bytes.is_empty() || key_bytes.iter().all(|&b| b == 0) {
            return Err(SkillSignatureError::InvalidTrustAnchor(
                "public key is empty or all-zero".to_owned(),
            ));
        }
        Ok(Self {
            algorithm,
            spki_key_bytes: key_bytes,
        })
    }

    /// Build a verifier from a PEM-encoded X.509 certificate (`BEGIN CERTIFICATE`).
    pub fn from_pem(pem: &str) -> Result<Self, SkillSignatureError> {
        const BEGIN: &str = "-----BEGIN CERTIFICATE-----";
        const END: &str = "-----END CERTIFICATE-----";
        let start = pem
            .find(BEGIN)
            .ok_or(SkillSignatureError::MissingTrustAnchor)?
            + BEGIN.len();
        let end = pem[start..]
            .find(END)
            .ok_or_else(|| SkillSignatureError::InvalidTrustAnchor("unterminated PEM block".to_owned()))?
            + start;
        let b64: String = pem[start..end]
            .chars()
            .filter(|c| !c.is_ascii_whitespace())
            .collect();
        let der = decode_base64(&b64)
            .map_err(|msg| SkillSignatureError::InvalidTrustAnchor(msg.to_owned()))?;
        Self::from_der(&der)
    }
}

impl SkillSignatureVerifier for X509OmsVerifier {
    fn verify_bundle_digest(
        &self,
        bundle_digest: &[u8; 32],
        signature_bytes: &[u8],
    ) -> Result<(), SkillSignatureError> {
        if signature_bytes.is_empty() {
            return Err(SkillSignatureError::InvalidSignature(
                "empty signature bytes".to_owned(),
            ));
        }
        if self.spki_key_bytes.is_empty() || self.spki_key_bytes.iter().all(|&b| b == 0) {
            return Err(SkillSignatureError::InvalidTrustAnchor(
                "public key is empty or all-zero".to_owned(),
            ));
        }
        let ok = match self.algorithm {
            KeyAlgorithm::Ed25519 => UnparsedPublicKey::new(&ED25519, &self.spki_key_bytes)
                .verify(bundle_digest, signature_bytes)
                .is_ok(),
            KeyAlgorithm::EcdsaP256 => {
                UnparsedPublicKey::new(&ECDSA_P256_SHA256_ASN1, &self.spki_key_bytes)
                    .verify(bundle_digest, signature_bytes)
                    .is_ok()
            }
            KeyAlgorithm::EcdsaP384 => {
                UnparsedPublicKey::new(&ECDSA_P384_SHA384_ASN1, &self.spki_key_bytes)
                    .verify(bundle_digest, signature_bytes)
                    .is_ok()
            }
            KeyAlgorithm::Rsa => {
                UnparsedPublicKey::new(&RSA_PKCS1_2048_8192_SHA256, &self.spki_key_bytes)
                    .verify(bundle_digest, signature_bytes)
                    .is_ok()
                    || UnparsedPublicKey::new(&RSA_PKCS1_2048_8192_SHA384, &self.spki_key_bytes)
                        .verify(bundle_digest, signature_bytes)
                        .is_ok()
                    || UnparsedPublicKey::new(&RSA_PKCS1_2048_8192_SHA512, &self.spki_key_bytes)
                        .verify(bundle_digest, signature_bytes)
                        .is_ok()
            }
        };
        if ok {
            Ok(())
        } else {
            Err(SkillSignatureError::InvalidSignature(
                "cryptographic verification failed against pinned X.509 anchor".to_owned(),
            ))
        }
    }
}

fn decode_base64(input: &str) -> Result<Vec<u8>, &'static str> {
    if !input.len().is_multiple_of(4) {
        return Err("invalid base64 length");
    }
    fn val(b: u8) -> Option<u8> {
        match b {
            b'A'..=b'Z' => Some(b - b'A'),
            b'a'..=b'z' => Some(b - b'a' + 26),
            b'0'..=b'9' => Some(b - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 4 * 3);
    for chunk in bytes.as_chunks::<4>().0 {
        let a = val(chunk[0]).ok_or("invalid base64 character")?;
        let b = val(chunk[1]).ok_or("invalid base64 character")?;
        out.push((a << 2) | (b >> 4));
        if chunk[2] != b'=' {
            let c = val(chunk[2]).ok_or("invalid base64 character")?;
            out.push((b << 4) | (c >> 2));
            if chunk[3] != b'=' {
                let d = val(chunk[3]).ok_or("invalid base64 character")?;
                out.push((c << 6) | d);
            }
        } else if chunk[3] != b'=' {
            return Err("invalid base64 padding");
        }
    }
    Ok(out)
}

/// Compute a cross-OS reproducible SHA-256 digest over `(relative_path, content)`
/// pairs, normalizing CRLF to LF and sorting paths lexicographically.
pub fn hash_directory_deterministic<'a>(
    files: impl IntoIterator<Item = (&'a str, &'a [u8])>,
) -> Result<[u8; 32], SkillDigestError> {
    let mut sorted: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for (rel_path, bytes) in files {
        let key = rel_path.replace('\\', "/");
        // Normalize CRLF -> LF for Windows/Linux reproducibility.
        let mut norm = Vec::with_capacity(bytes.len());
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'\r' && i + 1 < bytes.len() && bytes[i + 1] == b'\n' {
                norm.push(b'\n');
                i += 2;
            } else {
                norm.push(bytes[i]);
                i += 1;
            }
        }
        sorted.insert(key, norm);
    }
    if sorted.is_empty() {
        return Err(SkillDigestError::EmptyBundle);
    }

    let mut hasher = Sha256::new();
    for (path, data) in sorted {
        hasher.update((path.len() as u64).to_be_bytes());
        hasher.update(path.as_bytes());
        hasher.update((data.len() as u64).to_be_bytes());
        hasher.update(&data);
    }
    let out = hasher.finalize();
    let mut digest = [0u8; 32];
    digest.copy_from_slice(&out);
    Ok(digest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digest_is_order_and_line_ending_independent() {
        let a = hash_directory_deterministic([
            ("b.txt", b"hello\r\nworld\r\n".as_slice()),
            ("a\\SKILL.md", b"---\r\nname: x\r\n---\n".as_slice()),
        ])
        .unwrap();
        let b = hash_directory_deterministic([
            ("a/SKILL.md", b"---\nname: x\n---\n".as_slice()),
            ("b.txt", b"hello\nworld\n".as_slice()),
        ])
        .unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn empty_bundle_fails_closed() {
        assert_eq!(
            hash_directory_deterministic([]).unwrap_err(),
            SkillDigestError::EmptyBundle
        );
    }

    #[test]
    fn x509_verifier_fails_closed_on_missing_or_malformed_certs() {
        assert_eq!(
            X509OmsVerifier::from_der(&[]).unwrap_err(),
            SkillSignatureError::MissingTrustAnchor
        );
        assert_eq!(
            X509OmsVerifier::from_pem("no pem block here").unwrap_err(),
            SkillSignatureError::MissingTrustAnchor
        );
        assert!(matches!(
            X509OmsVerifier::from_der(&[0x30, 0x00]).unwrap_err(),
            SkillSignatureError::InvalidTrustAnchor(_)
        ));
    }

    #[test]
    fn x509_verifier_rejects_empty_signature_all_zero_key_and_bad_bytes() {
        let zero_verifier = X509OmsVerifier {
            algorithm: KeyAlgorithm::Ed25519,
            spki_key_bytes: vec![0u8; 32],
        };
        let digest = [0x42u8; 32];
        assert!(matches!(
            zero_verifier
                .verify_bundle_digest(&digest, &[0u8; 64])
                .unwrap_err(),
            SkillSignatureError::InvalidTrustAnchor(_)
        ));

        // RFC 8032 test vector 1 public key
        let pubkey: [u8; 32] = [
            0xd7, 0x5a, 0x98, 0x01, 0x82, 0xb1, 0x0a, 0xb7, 0xd5, 0x4b, 0xfe, 0xd3, 0xc9, 0x64,
            0x07, 0x3a, 0x0e, 0xe1, 0x72, 0xf3, 0xda, 0xa6, 0x23, 0x25, 0xaf, 0x02, 0x1a, 0x68,
            0xf7, 0x07, 0x51, 0x1a,
        ];
        let verifier = X509OmsVerifier {
            algorithm: KeyAlgorithm::Ed25519,
            spki_key_bytes: pubkey.to_vec(),
        };
        assert!(matches!(
            verifier.verify_bundle_digest(&digest, &[]).unwrap_err(),
            SkillSignatureError::InvalidSignature(_)
        ));
        assert!(matches!(
            verifier
                .verify_bundle_digest(&digest, &[0u8; 64])
                .unwrap_err(),
            SkillSignatureError::InvalidSignature(_)
        ));
    }
}
