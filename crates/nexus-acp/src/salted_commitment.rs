//! Salted commitments for selectively disclosed evidence.
//!
//! A salted commitment binds a secret value to a public commitment without
//! revealing the secret. The commitment is `H(salt || secret)` where `salt`
//! is a random nonce. The verifier can later check `H(salt || revealed_secret)
//! == commitment` without ever learning the secret from the commitment alone.
//!
//! This module is pure (no I/O, no unsafe) and lives in the invariant layer
//! (`nexus-acp`) so it can be used by both the gateway and external verifiers.

use sha2::{Digest, Sha256};

/// A salted commitment: `H(salt || secret)`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SaltedCommitment {
    /// Random salt used to blind the secret.
    #[serde(with = "serde_with_hex")]
    pub salt: [u8; 32],
    /// Commitment digest: `SHA-256(salt || secret)`.
    #[serde(with = "serde_with_hex")]
    pub commitment: [u8; 32],
}

/// Serde helper for hex-encoded 32-byte arrays.
mod serde_with_hex {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(bytes: &[u8; 32], serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&super::hex_encode(bytes))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<[u8; 32], D::Error> {
        let s = String::deserialize(deserializer)?;
        super::hex_decode(&s).map_err(serde::de::Error::custom)
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn hex_decode(hex: &str) -> Result<[u8; 32], String> {
    if hex.len() != 64 {
        return Err(format!("expected 64 hex chars, got {}", hex.len()));
    }
    let mut out = [0u8; 32];
    for (i, slot) in out.iter_mut().enumerate() {
        let hi = hex_digit(hex.as_bytes()[i * 2])?;
        let lo = hex_digit(hex.as_bytes()[i * 2 + 1])?;
        *slot = (hi << 4) | lo;
    }
    Ok(out)
}

fn hex_digit(b: u8) -> Result<u8, String> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(format!("invalid hex digit: {}", b as char)),
    }
}

impl SaltedCommitment {
    /// Create a new salted commitment from a secret value.
    ///
    /// The `salt` must be a random 32-byte value. The same salt + secret always
    /// produces the same commitment, but the commitment reveals nothing about
    /// the secret without the salt.
    #[must_use]
    pub fn new(salt: [u8; 32], secret: &[u8]) -> Self {
        let mut hasher = Sha256::new();
        hasher.update(salt);
        hasher.update(secret);
        let commitment = hasher.finalize();
        let mut commitment_arr = [0u8; 32];
        commitment_arr.copy_from_slice(&commitment);
        Self {
            salt,
            commitment: commitment_arr,
        }
    }

    /// Verify that `secret` opens this commitment in constant time.
    ///
    /// Returns `true` if `H(salt || secret) == commitment`.
    #[must_use]
    pub fn verify(&self, secret: &[u8]) -> bool {
        let mut hasher = Sha256::new();
        hasher.update(self.salt);
        hasher.update(secret);
        let computed = hasher.finalize();
        let mut diff = 0u8;
        for (a, b) in computed.as_slice().iter().zip(self.commitment.iter()) {
            diff |= a ^ b;
        }
        diff == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commitment_opens_with_correct_secret() {
        let salt = [42u8; 32];
        let secret = b"top-secret-evidence";
        let commitment = SaltedCommitment::new(salt, secret);
        assert!(commitment.verify(secret));
    }

    #[test]
    fn commitment_rejects_wrong_secret() {
        let salt = [42u8; 32];
        let commitment = SaltedCommitment::new(salt, b"correct");
        assert!(!commitment.verify(b"wrong"));
    }

    #[test]
    fn commitment_is_deterministic() {
        let salt = [7u8; 32];
        let secret = b"deterministic";
        let c1 = SaltedCommitment::new(salt, secret);
        let c2 = SaltedCommitment::new(salt, secret);
        assert_eq!(c1, c2);
    }

    #[test]
    fn commitment_changes_with_salt() {
        let secret = b"same-secret";
        let c1 = SaltedCommitment::new([1u8; 32], secret);
        let c2 = SaltedCommitment::new([2u8; 32], secret);
        assert_ne!(c1, c2);
    }
}
