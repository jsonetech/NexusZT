//! Tenant API keys: machine credentials scoped to one tenant.
//!
//! A key token is [`TOKEN_PREFIX`] (`nxa_`) followed by 64 lowercase hex
//! characters (32 random bytes), generated like a session token and stored
//! only as its SHA-256 digest - the database never holds a usable token, so
//! presenting one is checked by hashing it and looking up the digest.
//!
//! A key carries no expiry: it is live until it is revoked. It acts with
//! [`KEY_ROLE`] (`operator`) inside its tenant - it can seal records and read
//! that tenant's own log, and it cannot administer users, keys or layouts
//! (see `crate::policy::ROUTE_POLICIES`, where only the machine routes admit
//! it). Keys are created, listed and revoked by an Owner over a user session.

use rusqlite::{params, Connection, OptionalExtension};

use super::{roles::Role, sessions};

/// Prefix of every API key token, so it never looks like a session (`nxs_`)
/// or an invitation (`nxi_`).
pub const TOKEN_PREFIX: &str = "nxa_";

/// The role an API key acts with: seal records and read the tenant's own log,
/// nothing administrative.
pub const KEY_ROLE: Role = Role::Operator;

/// Longest accepted key name, in characters.
pub const MAX_NAME_CHARS: usize = 64;

/// One stored API key (never its token or digest).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiKeyRow {
    /// Key id (opaque hex).
    pub id: String,
    /// Tenant the key belongs to.
    pub tenant_id: String,
    /// Operator-facing label.
    pub name: String,
    /// Creation timestamp (canonical UTC RFC 3339).
    pub created_at: String,
    /// Revocation timestamp; `None` while the key is live.
    pub revoked_at: Option<String>,
}

/// Trims and validates a key name: non-empty, at most [`MAX_NAME_CHARS`]
/// characters and no control characters.
///
/// # Errors
///
/// Returns a human-readable reason when the name is refused.
pub fn normalize_name(name: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("name must not be empty".to_owned());
    }
    let length = name.chars().count();
    if length > MAX_NAME_CHARS {
        return Err(format!(
            "name is at most {MAX_NAME_CHARS} characters, got {length}"
        ));
    }
    if name.chars().any(char::is_control) {
        return Err("name must not contain control characters".to_owned());
    }
    Ok(name.to_owned())
}

/// Creates one key for `tenant_id` and returns it with its plaintext token.
///
/// Only the token digest is stored; the caller shows the token once.
///
/// # Errors
///
/// Returns the [`rusqlite::Error`] if the insert fails (an unknown tenant is
/// refused by the foreign key).
pub fn create(
    conn: &Connection,
    tenant_id: &str,
    name: &str,
    created_at: &str,
) -> rusqlite::Result<(ApiKeyRow, String)> {
    let id = sessions::generate_id();
    let token = sessions::generate_prefixed_token(TOKEN_PREFIX);
    conn.execute(
        "INSERT INTO api_keys (id, tenant_id, name, token_hash, created_at) \
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            id,
            tenant_id,
            name,
            sessions::hash_token(&token),
            created_at
        ],
    )?;
    Ok((
        ApiKeyRow {
            id,
            tenant_id: tenant_id.to_owned(),
            name: name.to_owned(),
            created_at: created_at.to_owned(),
            revoked_at: None,
        },
        token,
    ))
}

/// The live key behind `token_hash`, if any.
///
/// # Errors
///
/// Returns the [`rusqlite::Error`] if the query fails.
pub fn find_active(conn: &Connection, token_hash: &str) -> rusqlite::Result<Option<ApiKeyRow>> {
    conn.query_row(
        "SELECT id, tenant_id, name, created_at, revoked_at FROM api_keys \
         WHERE token_hash = ?1 AND revoked_at IS NULL",
        [token_hash],
        |row| {
            Ok(ApiKeyRow {
                id: row.get(0)?,
                tenant_id: row.get(1)?,
                name: row.get(2)?,
                created_at: row.get(3)?,
                revoked_at: row.get(4)?,
            })
        },
    )
    .optional()
}

/// The keys of `tenant_id`, oldest first (ties by id), revoked ones included
/// so the list is the tenant's history.
///
/// # Errors
///
/// Returns the [`rusqlite::Error`] if the query fails.
pub fn list(conn: &Connection, tenant_id: &str) -> rusqlite::Result<Vec<ApiKeyRow>> {
    let mut statement = conn.prepare(
        "SELECT id, tenant_id, name, created_at, revoked_at FROM api_keys \
         WHERE tenant_id = ?1 ORDER BY created_at, id",
    )?;
    let rows = statement.query_map([tenant_id], |row| {
        Ok(ApiKeyRow {
            id: row.get(0)?,
            tenant_id: row.get(1)?,
            name: row.get(2)?,
            created_at: row.get(3)?,
            revoked_at: row.get(4)?,
        })
    })?;
    rows.collect()
}

/// Revokes one key of `tenant_id` and returns the stored row.
///
/// A key of another tenant is indistinguishable from an unknown one (`None`).
/// Revoking an already revoked key is idempotent: the row comes back with its
/// original `revoked_at`.
///
/// # Errors
///
/// Returns the [`rusqlite::Error`] if the query or update fails.
pub fn revoke(
    conn: &Connection,
    tenant_id: &str,
    id: &str,
    now: &str,
) -> rusqlite::Result<Option<ApiKeyRow>> {
    let stored = conn
        .query_row(
            "SELECT id, tenant_id, name, created_at, revoked_at FROM api_keys \
             WHERE id = ?1 AND tenant_id = ?2",
            [id, tenant_id],
            |row| {
                Ok(ApiKeyRow {
                    id: row.get(0)?,
                    tenant_id: row.get(1)?,
                    name: row.get(2)?,
                    created_at: row.get(3)?,
                    revoked_at: row.get(4)?,
                })
            },
        )
        .optional()?;
    let Some(mut key) = stored else {
        return Ok(None);
    };
    if key.revoked_at.is_none() {
        conn.execute(
            "UPDATE api_keys SET revoked_at = ?3 WHERE id = ?1 AND tenant_id = ?2 \
             AND revoked_at IS NULL",
            params![id, tenant_id, now],
        )?;
        key.revoked_at = Some(now.to_owned());
    }
    Ok(Some(key))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::authn::store::AuthStore;

    const NOW: &str = "2026-06-01T12:00:00Z";
    const LATER: &str = "2026-06-02T12:00:00Z";

    fn temp_store() -> (tempfile::TempDir, AuthStore) {
        let dir = tempfile::tempdir().expect("temp dir");
        let store = AuthStore::open(&dir.path().join("tenants.sqlite3")).expect("open store");
        (dir, store)
    }

    fn insert_tenant(conn: &Connection, id: &str) {
        conn.execute(
            "INSERT INTO tenants (id, name, created_at) VALUES (?1, ?1, ?2)",
            params![id, NOW],
        )
        .expect("insert tenant");
    }

    #[test]
    fn a_created_key_is_found_by_its_token_hash_and_never_stored_in_clear() {
        let (_dir, store) = temp_store();
        let conn = store.connection();
        insert_tenant(conn, "t1");

        let (key, token) = create(conn, "t1", "ingest", NOW).expect("create");
        assert!(token.starts_with(TOKEN_PREFIX), "{token}");
        assert_eq!(token.len(), TOKEN_PREFIX.len() + 64);
        let found = find_active(conn, &sessions::hash_token(&token))
            .expect("query")
            .expect("the key is live");
        assert_eq!(found, key);
        assert_eq!(found.revoked_at, None);
        assert_eq!(
            find_active(conn, &token).expect("query"),
            None,
            "the plaintext token is not stored"
        );
    }

    #[test]
    fn a_revoked_key_is_not_found_and_revoking_twice_keeps_the_first_time() {
        let (_dir, store) = temp_store();
        let conn = store.connection();
        insert_tenant(conn, "t1");
        let (key, token) = create(conn, "t1", "ingest", NOW).expect("create");
        let hash = sessions::hash_token(&token);

        let revoked = revoke(conn, "t1", &key.id, LATER)
            .expect("revoke")
            .expect("the key exists");
        assert_eq!(revoked.revoked_at.as_deref(), Some(LATER));
        assert_eq!(find_active(conn, &hash).expect("query"), None);

        let again = revoke(conn, "t1", &key.id, "2026-07-01T00:00:00Z")
            .expect("revoke again")
            .expect("the row is kept");
        assert_eq!(again.revoked_at.as_deref(), Some(LATER));
        assert_eq!(revoke(conn, "t1", "missing", LATER).expect("revoke"), None);
    }

    #[test]
    fn a_key_is_scoped_to_its_tenant() {
        let (_dir, store) = temp_store();
        let conn = store.connection();
        insert_tenant(conn, "t1");
        insert_tenant(conn, "t2");
        let (key, _) = create(conn, "t1", "ingest", NOW).expect("create");
        create(conn, "t2", "other", NOW).expect("create");

        assert_eq!(list(conn, "t1").expect("list").len(), 1);
        assert_eq!(list(conn, "t2").expect("list").len(), 1);
        assert_eq!(
            revoke(conn, "t2", &key.id, LATER).expect("revoke"),
            None,
            "another tenant's key is indistinguishable from an unknown one"
        );
        assert_eq!(
            list(conn, "t1").expect("list")[0].revoked_at,
            None,
            "the foreign revoke changed nothing"
        );
    }

    #[test]
    fn a_key_needs_its_tenant() {
        let (_dir, store) = temp_store();
        let orphan = create(store.connection(), "missing", "ingest", NOW);
        assert!(orphan.is_err(), "the foreign key refuses an unknown tenant");
    }

    #[test]
    fn a_token_hash_is_unique() {
        let (_dir, store) = temp_store();
        let conn = store.connection();
        insert_tenant(conn, "t1");
        conn.execute(
            "INSERT INTO api_keys (id, tenant_id, name, token_hash, created_at) \
             VALUES ('k1', 't1', 'a', 'same', ?1)",
            [NOW],
        )
        .expect("first key");
        let duplicate = conn.execute(
            "INSERT INTO api_keys (id, tenant_id, name, token_hash, created_at) \
             VALUES ('k2', 't1', 'b', 'same', ?1)",
            [NOW],
        );
        assert!(duplicate.is_err(), "two keys cannot share a token hash");
    }

    #[test]
    fn names_are_trimmed_bounded_and_printable() {
        assert_eq!(normalize_name("  ingest  ").expect("valid"), "ingest");
        assert_eq!(
            normalize_name(&"x".repeat(MAX_NAME_CHARS)).expect("valid"),
            "x".repeat(MAX_NAME_CHARS)
        );
        for bad in ["", "   ", &"x".repeat(MAX_NAME_CHARS + 1), "line\nbreak"] {
            assert!(normalize_name(bad).is_err(), "{bad:?}");
        }
    }
}
