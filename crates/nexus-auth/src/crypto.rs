//! Authenticated symmetric encryption (`ChaCha20-Poly1305`) and master-key
//! resolution for `nexus-auth` (zero OpenSSL dependencies).

use std::path::Path;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use nexus_core::config::MasterKeySource;
use rand::RngCore;

use crate::AuthError;

const NONCE_LEN: usize = 12;

/// Authenticated symmetric cipher wrapping [`ChaCha20Poly1305`].
#[derive(Clone)]
pub struct SessionCipher {
    key_bytes: [u8; 32],
}

impl std::fmt::Debug for SessionCipher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SessionCipher").finish_non_exhaustive()
    }
}

impl SessionCipher {
    /// Construct a cipher from a 32-byte URL-safe base64 key.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError::InvalidKey`] if `key` cannot be decoded to 32 bytes.
    pub fn from_key(key: &str) -> Result<Self, AuthError> {
        let decoded = URL_SAFE_NO_PAD
            .decode(key.trim())
            .map_err(|_| AuthError::InvalidKey)?;
        let key_bytes: [u8; 32] = decoded.try_into().map_err(|_| AuthError::InvalidKey)?;
        Ok(Self { key_bytes })
    }

    /// Generate a fresh random 32-byte URL-safe base64 key.
    #[must_use]
    pub fn generate_key() -> String {
        let mut bytes = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut bytes);
        URL_SAFE_NO_PAD.encode(bytes)
    }

    /// Encrypt `plaintext` into a base64 `nonce || ciphertext` token.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError::Decryption`] if AEAD encryption fails.
    pub fn encrypt(&self, plaintext: &[u8]) -> Result<String, AuthError> {
        let cipher = ChaCha20Poly1305::new(Key::from_slice(&self.key_bytes));
        let mut nonce_bytes = [0u8; NONCE_LEN];
        rand::thread_rng().fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);
        let ct = cipher
            .encrypt(nonce, plaintext)
            .map_err(|err| AuthError::Decryption(err.to_string()))?;
        let mut combined = Vec::with_capacity(NONCE_LEN + ct.len());
        combined.extend_from_slice(&nonce_bytes);
        combined.extend_from_slice(&ct);
        Ok(URL_SAFE_NO_PAD.encode(combined))
    }

    /// Decrypt a base64 `nonce || ciphertext` token and verify its Poly1305 tag.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError::Decryption`] if the token is malformed or tampered.
    pub fn decrypt(&self, token: &str) -> Result<Vec<u8>, AuthError> {
        let raw = URL_SAFE_NO_PAD
            .decode(token.trim())
            .map_err(|err| AuthError::Decryption(err.to_string()))?;
        if raw.len() < NONCE_LEN {
            return Err(AuthError::Decryption("ciphertext too short".to_owned()));
        }
        let (nonce_bytes, ct) = raw.split_at(NONCE_LEN);
        let cipher = ChaCha20Poly1305::new(Key::from_slice(&self.key_bytes));
        cipher
            .decrypt(Nonce::from_slice(nonce_bytes), ct)
            .map_err(|err| AuthError::Decryption(err.to_string()))
    }
}

/// Resolves the master encryption key from [`MasterKeySource`].
pub struct MasterKeyResolver;

impl MasterKeyResolver {
    /// Service name used when resolving from the OS keyring.
    pub const KEYRING_SERVICE: &'static str = "nexus-zt";
    /// Account name used when resolving from the OS keyring.
    pub const KEYRING_USER: &'static str = "auth-master-key";

    /// Resolve a [`SessionCipher`] from `source`.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError::KeyUnavailable`] or [`AuthError::InvalidKey`].
    pub fn resolve(source: &MasterKeySource) -> Result<SessionCipher, AuthError> {
        let key = match source {
            MasterKeySource::File(path) => Self::read_file_key(path)?,
            MasterKeySource::Keyring => Self::read_keyring_key()?,
        };
        SessionCipher::from_key(&key)
    }

    fn read_file_key(path: &Path) -> Result<String, AuthError> {
        std::fs::read_to_string(path).map_err(|err| {
            AuthError::KeyUnavailable(format!("cannot read key file {}: {err}", path.display()))
        })
    }

    fn read_keyring_key() -> Result<String, AuthError> {
        let entry = keyring::Entry::new(Self::KEYRING_SERVICE, Self::KEYRING_USER)
            .map_err(|err| AuthError::KeyUnavailable(err.to_string()))?;
        entry
            .get_password()
            .map_err(|err| AuthError::KeyUnavailable(err.to_string()))
    }
}
