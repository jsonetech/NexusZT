//! Password hashing and verification with Argon2id.
//!
//! Parameters follow the OWASP Password Storage Cheat Sheet baseline for
//! Argon2id: memory cost 19456 KiB (19 MiB), two iterations, one lane, the
//! Argon2 version `0x13` (v19) and a fresh random 16-byte salt per hash.
//! Hashes are PHC strings (`$argon2id$v=19$m=19456,t=2,p=1$...`), so the
//! parameters travel with each hash and can be raised later without a schema
//! change; [`verify_password`] always uses the parameters encoded in the
//! stored string.

use argon2::password_hash::{
    rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString,
};
use argon2::{Algorithm, Argon2, Params, Version};
use thiserror::Error;

/// Memory cost in KiB (19 MiB), per the OWASP Argon2id baseline.
pub const MEMORY_KIB: u32 = 19456;
/// Time cost (iterations).
pub const ITERATIONS: u32 = 2;
/// Parallelism (lanes).
pub const LANES: u32 = 1;

/// Errors from hashing or verifying a password.
#[derive(Debug, Error)]
pub enum PasswordError {
    /// Hashing the password failed.
    #[error("password hashing: {0}")]
    Hashing(String),
    /// The stored PHC string could not be parsed.
    #[error("malformed password hash: {0}")]
    Malformed(String),
}

/// Argon2id configured with the approved parameters.
fn hasher() -> Result<Argon2<'static>, PasswordError> {
    let params = Params::new(MEMORY_KIB, ITERATIONS, LANES, None)
        .map_err(|err| PasswordError::Hashing(err.to_string()))?;
    Ok(Argon2::new(Algorithm::Argon2id, Version::V0x13, params))
}

/// Hashes `password` with Argon2id and a fresh random salt.
///
/// Returns the PHC string to store in `users.password_hash`.
///
/// # Errors
///
/// Returns [`PasswordError::Hashing`] if the parameters are rejected or the
/// hashing itself fails.
pub fn hash_password(password: &str) -> Result<String, PasswordError> {
    let salt = SaltString::generate(&mut OsRng);
    hasher()?
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|err| PasswordError::Hashing(err.to_string()))
}

/// Verifies `password` against a stored PHC string.
///
/// Returns `Ok(false)` when the password does not match.
///
/// # Errors
///
/// Returns [`PasswordError::Malformed`] when `phc` is not a valid PHC string,
/// and [`PasswordError::Hashing`] when verification fails for any reason
/// other than a mismatch.
pub fn verify_password(password: &str, phc: &str) -> Result<bool, PasswordError> {
    let parsed = PasswordHash::new(phc).map_err(|err| PasswordError::Malformed(err.to_string()))?;
    match hasher()?.verify_password(password.as_bytes(), &parsed) {
        Ok(()) => Ok(true),
        Err(argon2::password_hash::Error::Password) => Ok(false),
        Err(err) => Err(PasswordError::Hashing(err.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hash_verifies_its_own_password() {
        let phc = hash_password("correct horse battery staple").expect("hash");
        assert!(verify_password("correct horse battery staple", &phc).expect("verify"));
    }

    #[test]
    fn a_wrong_password_does_not_verify() {
        let phc = hash_password("right").expect("hash");
        assert!(!verify_password("wrong", &phc).expect("verify"));
    }

    #[test]
    fn each_hash_uses_a_unique_salt() {
        let password = "same password";
        let first = hash_password(password).expect("first hash");
        let second = hash_password(password).expect("second hash");

        assert_ne!(first, second, "a fresh salt must change the PHC string");
        assert!(verify_password(password, &first).expect("verify first"));
        assert!(verify_password(password, &second).expect("verify second"));
    }

    #[test]
    fn the_phc_string_encodes_the_approved_parameters() {
        let phc = hash_password("params").expect("hash");
        assert!(
            phc.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"),
            "unexpected PHC string: {phc}"
        );
    }

    #[test]
    fn a_malformed_hash_is_an_error() {
        let err = verify_password("whatever", "not a phc string").expect_err("must reject");
        assert!(matches!(err, PasswordError::Malformed(_)));
    }
}
