//! Encrypted credential store for NEXUS-ZT sessions.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod crypto;
pub mod store;

pub use crypto::{MasterKeyResolver, SessionCipher};
pub use store::{SessionRecord, SessionStore};

/// Errors produced by the encrypted session store.
#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    /// Master key could not be loaded from keyring or file.
    #[error("master key unavailable: {0}")]
    KeyUnavailable(String),

    /// Master key string is not a valid 32-byte base64 key.
    #[error("invalid master key")]
    InvalidKey,

    /// AEAD encryption/decryption or integrity check failed.
    #[error("encryption/decryption failed: {0}")]
    Decryption(String),

    /// SQLite operation failed.
    #[error("database error: {0}")]
    Database(String),

    /// JSON serialization or deserialization failed.
    #[error("serialization error: {0}")]
    Json(#[from] serde_json::Error),

    /// Filesystem I/O error.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn put_get_delete_and_expiry_round_trip() {
        let key = SessionCipher::generate_key();
        let store = SessionStore::open_in_memory(&key).expect("in-memory store should open");

        let payload = serde_json::json!({ "cookie": "secret_session_123" });
        store
            .put_session(
                "u1",
                "deepseek-web",
                &payload,
                Some(Duration::from_secs(60)),
            )
            .expect("put_session should succeed");

        let loaded = store
            .get_session("u1", "deepseek-web")
            .expect("get_session should succeed")
            .expect("session should exist");
        assert_eq!(loaded.payload, payload);

        // Expired session is lazily evicted.
        store
            .put_session("u2", "kimi-web", &payload, Some(Duration::from_secs(0)))
            .expect("put expired should succeed");
        assert!(store
            .get_session("u2", "kimi-web")
            .expect("get expired should not error")
            .is_none());

        assert!(store
            .delete_session("u1", "deepseek-web")
            .expect("delete should succeed"));
    }
}
