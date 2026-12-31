// SPDX-License-Identifier: Apache-2.0
//! Deterministic directory hashing and OpenSSF Model Signing (OMS) verification SPI.

use std::collections::BTreeMap;

use sha2::{Digest, Sha256};
use thiserror::Error;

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
}
