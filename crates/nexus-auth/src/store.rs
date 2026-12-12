//! Encrypted SQLite session store backed by bundled `rusqlite` and [`SessionCipher`].

use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use nexus_core::config::AuthConfig;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use zeroize::Zeroizing;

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
    /// The ciphertext is bound to the user, the provider and the expiry it is stored with: a
    /// ciphertext copied into another row, or kept after someone edited the row's `expires_at`
    /// in the database (which is not encrypted), fails [`get_session`](Self::get_session)
    /// instead of opening as somebody else's session or living on past its expiry.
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
        let plaintext = Zeroizing::new(serde_json::to_vec(payload)?);
        let now = now_unix();
        let expires_at =
            ttl.map(|d| now.saturating_add(i64::try_from(d.as_secs()).unwrap_or(i64::MAX)));
        let ciphertext = self.cipher.encrypt(
            &plaintext,
            &[user_id, provider, &expiry_context(expires_at)],
        )?;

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
    /// Returns [`AuthError`] on database, decryption, or JSON errors. A row whose ciphertext was
    /// stored for another user, provider or expiry, or by a version from before ciphertexts were
    /// bound to their row, is a decryption error.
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

        let plaintext = self.cipher.decrypt(
            &ciphertext,
            &[user_id, provider, &expiry_context(expires_at)],
        )?;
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

/// The expiry as the third part of a ciphertext's context (see [`SessionCipher::encrypt`]).
fn expiry_context(expires_at: Option<i64>) -> String {
    expires_at.map_or_else(|| "never".to_owned(), |at| at.to_string())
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

    fn store() -> SessionStore {
        SessionStore::open_in_memory(&SessionCipher::generate_key()).expect("in-memory store")
    }

    fn sql(store: &SessionStore, statement: &str, params: &[&dyn rusqlite::ToSql]) {
        store
            .conn
            .lock()
            .expect("the lock is not poisoned")
            .execute(statement, params)
            .expect("the statement runs");
    }

    #[test]
    fn a_session_copied_into_another_users_row_does_not_open() {
        let store = store();
        // Neither session expires: the two rows then differ in the user alone, so only the user
        // can be what makes the copied ciphertext fail.
        store
            .put_session(
                "alice",
                "deepseek-web",
                &json!({ "cookie": "alice-cookie" }),
                None,
            )
            .expect("put alice");
        store
            .put_session(
                "bob",
                "deepseek-web",
                &json!({ "cookie": "bob-cookie" }),
                None,
            )
            .expect("put bob");

        // Someone with write access to the file, but without the key, moves alice's ciphertext.
        sql(
            &store,
            "UPDATE sessions SET ciphertext = (SELECT ciphertext FROM sessions WHERE user_id = ?1) \
             WHERE user_id = ?2",
            &[&"alice", &"bob"],
        );

        let err = store
            .get_session("bob", "deepseek-web")
            .expect_err("bob must not get alice's session");
        assert!(matches!(err, AuthError::Decryption(_)), "{err}");
        // Alice's own row is untouched.
        let alice = store
            .get_session("alice", "deepseek-web")
            .expect("alice opens");
        assert_eq!(
            alice.expect("alice has one").payload,
            json!({ "cookie": "alice-cookie" })
        );
    }

    #[test]
    fn a_session_copied_to_another_provider_of_the_same_user_does_not_open() {
        // Same user, no expiry on either: the provider is the only difference between the rows.
        let store = store();
        store
            .put_session("alice", "deepseek-web", &json!({ "cookie": "a" }), None)
            .expect("put");
        store
            .put_session("alice", "kimi-web", &json!({ "cookie": "b" }), None)
            .expect("put");
        sql(
            &store,
            "UPDATE sessions SET ciphertext = (SELECT ciphertext FROM sessions WHERE provider = ?1) \
             WHERE provider = ?2",
            &[&"deepseek-web", &"kimi-web"],
        );
        assert!(store.get_session("alice", "kimi-web").is_err());
        assert!(store
            .get_session("alice", "deepseek-web")
            .expect("opens")
            .is_some());
    }

    #[test]
    fn an_expiry_edited_in_the_database_makes_the_session_fail_instead_of_living_on() {
        let store = store();
        store
            .put_session(
                "alice",
                "deepseek-web",
                &json!({ "cookie": "a" }),
                Some(Duration::from_secs(600)),
            )
            .expect("put");

        // Extending it, or making it endless.
        sql(
            &store,
            "UPDATE sessions SET expires_at = expires_at + 86400",
            &[],
        );
        assert!(matches!(
            store.get_session("alice", "deepseek-web"),
            Err(AuthError::Decryption(_))
        ));
        sql(&store, "UPDATE sessions SET expires_at = NULL", &[]);
        assert!(matches!(
            store.get_session("alice", "deepseek-web"),
            Err(AuthError::Decryption(_))
        ));
    }

    #[test]
    fn a_session_that_never_expires_still_round_trips_and_a_rewrite_replaces_it() {
        let store = store();
        store
            .put_session("alice", "deepseek-web", &json!({ "n": 1 }), None)
            .expect("put");
        let first = store
            .get_session("alice", "deepseek-web")
            .expect("opens")
            .expect("exists");
        assert_eq!(
            (first.payload, first.expires_at_unix),
            (json!({ "n": 1 }), None)
        );

        // An upsert changes the ciphertext and the expiry together, so it still opens.
        store
            .put_session(
                "alice",
                "deepseek-web",
                &json!({ "n": 2 }),
                Some(Duration::from_secs(600)),
            )
            .expect("rewrite");
        let second = store
            .get_session("alice", "deepseek-web")
            .expect("opens")
            .expect("exists");
        assert_eq!(second.payload, json!({ "n": 2 }));
        assert!(second.expires_at_unix.is_some());
    }

    #[test]
    fn a_row_from_before_ciphertexts_were_bound_is_refused_not_opened() {
        let store = store();
        // The old format: base64url(nonce || ciphertext), without the version marker.
        sql(
            &store,
            "INSERT INTO sessions (user_id, provider, ciphertext, expires_at, updated_at) \
             VALUES ('alice', 'deepseek-web', 'AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA', NULL, 0)",
            &[],
        );
        let err = store
            .get_session("alice", "deepseek-web")
            .expect_err("an unbound ciphertext is not opened");
        assert!(err.to_string().contains("no version marker"), "{err}");
    }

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
