//! Opaque bearer session tokens.
//!
//! A token is [`TOKEN_PREFIX`] (`nxs_`) followed by 64 lowercase hex
//! characters (32 random bytes). Only its SHA-256 hex digest is stored in the
//! database, so the sessions table never holds a usable token: presenting a
//! token is checked by hashing it and looking up the digest.

use argon2::password_hash::rand_core::{OsRng, RngCore};
use sha2::{Digest, Sha256};

/// Prefix of every session token.
pub const TOKEN_PREFIX: &str = "nxs_";

/// Random bytes in a token (64 hex characters after the prefix).
const TOKEN_BYTES: usize = 32;

/// Random bytes in a session id (32 hex characters).
const ID_BYTES: usize = 16;

/// Lowercase hex encoding of `bytes`.
fn to_hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;

    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(out, "{byte:02x}").expect("writing to a String cannot fail");
    }
    out
}

/// `len` random bytes from the OS, hex-encoded.
fn random_hex(len: usize) -> String {
    let mut buf = [0u8; TOKEN_BYTES];
    let bytes = buf.get_mut(..len).expect("len fits the buffer");
    OsRng.fill_bytes(bytes);
    to_hex(bytes)
}

/// Generates a fresh bearer token: `nxs_` plus 32 random bytes as hex.
#[must_use]
pub fn generate_token() -> String {
    format!("{TOKEN_PREFIX}{}", random_hex(TOKEN_BYTES))
}

/// Returns the SHA-256 hex digest of `token`, the only form ever stored.
#[must_use]
pub fn hash_token(token: &str) -> String {
    to_hex(&Sha256::digest(token.as_bytes()))
}

/// Generates a random session id (16 bytes as hex).
#[must_use]
pub fn generate_id() -> String {
    random_hex(ID_BYTES)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_lowercase_hex(s: &str) -> bool {
        s.bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    }

    #[test]
    fn a_token_has_the_documented_shape() {
        let token = generate_token();
        assert!(token.starts_with(TOKEN_PREFIX));
        assert_eq!(token.len(), TOKEN_PREFIX.len() + 64);
        assert!(is_lowercase_hex(&token[TOKEN_PREFIX.len()..]));
    }

    #[test]
    fn two_tokens_differ() {
        assert_ne!(generate_token(), generate_token());
    }

    #[test]
    fn a_token_hash_is_a_stable_sha256_hex_digest() {
        let first = generate_token();
        let second = generate_token();

        let digest = hash_token(&first);
        assert_eq!(digest.len(), 64);
        assert!(is_lowercase_hex(&digest));
        assert_eq!(digest, hash_token(&first), "hashing is deterministic");
        assert_ne!(
            digest,
            hash_token(&second),
            "different tokens, different digests"
        );
    }

    #[test]
    fn a_session_id_is_32_hex_characters() {
        let id = generate_id();
        assert_eq!(id.len(), ID_BYTES * 2);
        assert!(is_lowercase_hex(&id));
        assert_ne!(id, generate_id());
    }
}
