//! Opaque bearer session tokens.
//!
//! A token is [`TOKEN_PREFIX`] (`nxs_`) followed by 64 lowercase hex
//! characters (32 random bytes). Only its SHA-256 hex digest is stored in the
//! database, so the sessions table never holds a usable token: presenting a
//! token is checked by hashing it and looking up the digest.

use std::time::{SystemTime, UNIX_EPOCH};

use argon2::password_hash::rand_core::{OsRng, RngCore};
use nexus_acp_wire::format_rfc3339_utc;
use sha2::{Digest, Sha256};

/// Prefix of every session token.
pub const TOKEN_PREFIX: &str = "nxs_";

/// Default lifetime of an idle session, in seconds (24 hours).
pub const DEFAULT_TTL_SECS: u64 = 24 * 60 * 60;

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
    generate_prefixed_token(TOKEN_PREFIX)
}

/// Generates a fresh opaque token with `prefix` plus 32 random bytes as hex.
///
/// Used for the session tokens above and for other one-time secrets (the
/// invitation tokens, `nxi_`), so every opaque credential is shaped the same.
#[must_use]
pub fn generate_prefixed_token(prefix: &str) -> String {
    format!("{prefix}{}", random_hex(TOKEN_BYTES))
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

/// Seconds since the Unix epoch (0 for a clock set before 1970).
#[must_use]
pub fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

/// Milliseconds since the Unix epoch (0 for a clock set before 1970).
#[must_use]
pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as i64)
}

/// Canonical UTC RFC 3339 timestamp for the current second.
///
/// Every timestamp written to the sessions table uses this form, which is
/// what makes the lexical comparisons in SQL chronological.
#[must_use]
pub fn now_rfc3339() -> String {
    format_rfc3339_utc(unix_now())
}

/// Expiry of a session active at `now_secs`: one idle [`DEFAULT_TTL_SECS`]
/// later, in the canonical form the sessions table compares lexically.
#[must_use]
pub fn expires_at(now_secs: u64) -> String {
    format_rfc3339_utc(now_secs.saturating_add(DEFAULT_TTL_SECS))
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
    fn a_prefixed_token_keeps_the_same_shape_under_its_own_prefix() {
        let token = generate_prefixed_token("nxi_");
        assert!(token.starts_with("nxi_"));
        assert_eq!(token.len(), 4 + 64);
        assert!(is_lowercase_hex(&token[4..]));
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

    #[test]
    fn expiry_is_the_idle_ttl_after_now() {
        let now = 1_781_222_400;
        assert_eq!(
            expires_at(now),
            nexus_acp_wire::format_rfc3339_utc(now + DEFAULT_TTL_SECS)
        );
        assert_eq!(
            expires_at(u64::MAX),
            nexus_acp_wire::format_rfc3339_utc(u64::MAX),
            "the TTL saturates instead of overflowing"
        );
    }
}
