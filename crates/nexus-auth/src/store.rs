//! Encrypted SQLite session store backed by bundled `rusqlite` and [`SessionCipher`].

use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use nexus_core::config::AuthConfig;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::crypto::{MasterKeyResolver, SessionCipher};
use crate::AuthError;

const CREATE_TABLE_SQL: &str = "
CREATE TABLE IF NOT EXISTS sessions (
    user_id TEXT NOT NULL,
    provider TEXT NOT NULL,
    ciphertext TEXT NOT NULL,
    expires_at INTEGER,
    updated_at INTEGER NOT NULL,
    PRIMARY KEY (user_id, provider)
);
";

/// Decrypted session record retrieved from [`SessionStore`].
///
/// `Debug` leaves the payload out: it holds the session's cookies and tokens, and a record that
/// ends up in a log line or a failed assertion must not carry them along.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionRecord {
    /// End-user identifier.
    pub user_id: String,
    /// Provider identifier (e.g. `"deepseek-web"`).
    pub provider: String,
    /// Decrypted JSON session payload (cookies, tokens, metadata).
    pub payload: Value,
    /// Optional Unix timestamp (seconds) when the session expires.
    pub expires_at_unix: Option<i64>,
}

impl std::fmt::Debug for SessionRecord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Destructured, so that a field added later has to be considered here.
        let Self {
            user_id,
            provider,
            payload: _,
            expires_at_unix,
        } = self;
        f.debug_struct("SessionRecord")
            .field("user_id", user_id)
            .field("provider", provider)
            .field("payload", &format_args!("<redacted>"))
            .field("expires_at_unix", expires_at_unix)
            .finish()
    }
}

/// Encrypted SQLite-backed session/credential store.
#[derive(Clone)]
pub struct SessionStore {
    conn: Arc<Mutex<Connection>>,
    cipher: SessionCipher,
}

impl std::fmt::Debug for SessionStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SessionStore").finish_non_exhaustive()
    }
}

impl SessionStore {
    /// Open (or create) the SQLite database at `config.db_path` and resolve the
    /// master key from `config.master_key_source`.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError`] if key resolution, directory creation, or SQLite
    /// initialization fails.
    pub fn open(config: &AuthConfig) -> Result<Self, AuthError> {
        let cipher = MasterKeyResolver::resolve(&config.master_key_source)?;
        if let Some(parent) = config.db_path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let conn = Connection::open(&config.db_path)
            .map_err(|err| AuthError::Database(err.to_string()))?;
        conn.execute_batch(CREATE_TABLE_SQL)
            .map_err(|err| AuthError::Database(err.to_string()))?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
            cipher,
        })
    }

    /// Open an in-memory SQLite store with an explicit base64 key (for tests).
    ///
    /// # Errors
    ///
    /// Returns [`AuthError`] if `key` is invalid or SQLite initialization fails.
    pub fn open_in_memory(key: &str) -> Result<Self, AuthError> {
        let cipher = SessionCipher::from_key(key)?;
        let conn =
            Connection::open_in_memory().map_err(|err| AuthError::Database(err.to_string()))?;
        conn.execute_batch(CREATE_TABLE_SQL)
            .map_err(|err| AuthError::Database(err.to_string()))?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
            cipher,
        })
    }

    /// Encrypt and upsert a session payload for `(user_id, provider)`.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError`] if serialization, encryption, or the database write fails.
    pub fn put_session(
        &self,
        user_id: &str,
        provider: &str,
        payload: &Value,
        ttl: Option<Duration>,
    ) -> Result<(), AuthError> {
        let plaintext = serde_json::to_vec(payload)?;
        let ciphertext = self.cipher.encrypt(&plaintext)?;
        let now = now_unix();
        let expires_at =
            ttl.map(|d| now.saturating_add(i64::try_from(d.as_secs()).unwrap_or(i64::MAX)));

        let guard = self
            .conn
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        guard
            .execute(
                "INSERT INTO sessions (user_id, provider, ciphertext, expires_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(user_id, provider) DO UPDATE SET
                   ciphertext = excluded.ciphertext,
                   expires_at = excluded.expires_at,
                   updated_at = excluded.updated_at",
                params![user_id, provider, ciphertext, expires_at, now],
            )
            .map_err(|err| AuthError::Database(err.to_string()))?;
        Ok(())
    }

    /// Fetch and decrypt the session for `(user_id, provider)`.
    ///
    /// Expired sessions are lazily deleted and return `Ok(None)`.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError`] on database, decryption, or JSON errors.
    pub fn get_session(
        &self,
        user_id: &str,
        provider: &str,
    ) -> Result<Option<SessionRecord>, AuthError> {
        let row: Option<(String, Option<i64>)> = {
            let guard = self
                .conn
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            guard
                .query_row(
                    "SELECT ciphertext, expires_at FROM sessions WHERE user_id = ?1 AND provider = ?2",
                    params![user_id, provider],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()
                .map_err(|err| AuthError::Database(err.to_string()))?
        };

        let Some((ciphertext, expires_at)) = row else {
            return Ok(None);
        };

        if let Some(exp) = expires_at {
            if now_unix() >= exp {
                let _ = self.delete_session(user_id, provider)?;
                return Ok(None);
            }
        }

        let plaintext = self.cipher.decrypt(&ciphertext)?;
        let payload: Value = serde_json::from_slice(&plaintext)?;
        Ok(Some(SessionRecord {
            user_id: user_id.to_owned(),
            provider: provider.to_owned(),
            payload,
            expires_at_unix: expires_at,
        }))
    }

    /// Delete a session for `(user_id, provider)`. Returns `true` if a row was
    /// removed.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError::Database`] if the query fails.
    pub fn delete_session(&self, user_id: &str, provider: &str) -> Result<bool, AuthError> {
        let guard = self
            .conn
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let affected = guard
            .execute(
                "DELETE FROM sessions WHERE user_id = ?1 AND provider = ?2",
                params![user_id, provider],
            )
            .map_err(|err| AuthError::Database(err.to_string()))?;
        Ok(affected > 0)
    }

    /// Remove all expired sessions from SQLite.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError::Database`] if the cleanup fails.
    pub fn purge_expired(&self) -> Result<u64, AuthError> {
        let guard = self
            .conn
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let affected = guard
            .execute(
                "DELETE FROM sessions WHERE expires_at IS NOT NULL AND expires_at <= ?1",
                params![now_unix()],
            )
            .map_err(|err| AuthError::Database(err.to_string()))?;
        Ok(u64::try_from(affected).unwrap_or(0))
    }
}

fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn debug_shows_whose_session_it_is_but_never_what_is_in_it() {
        let record = SessionRecord {
            user_id: "alice".to_owned(),
            provider: "deepseek-web".to_owned(),
            payload: json!({ "cookie": "canary-session-cookie", "tokens": ["canary-token"] }),
            expires_at_unix: Some(1_900_000_000),
        };
        for rendering in [format!("{record:?}"), format!("{record:#?}")] {
            assert!(!rendering.contains("canary"), "{rendering}");
            assert!(rendering.contains("payload: <redacted>"), "{rendering}");
            for shown in ["alice", "deepseek-web", "1900000000"] {
                assert!(rendering.contains(shown), "{shown} is missing: {rendering}");
            }
        }
    }
}
