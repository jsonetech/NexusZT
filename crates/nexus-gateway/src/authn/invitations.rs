//! Invitation tokens: how an Owner admits a user while registration is
//! closed.
//!
//! An invitation names one email, one role and one expiry; its token is shown
//! once and stored only as a SHA-256 digest, exactly like a session token. The
//! register route consumes it in the same transaction that creates the user,
//! so a token can be used once.

use rusqlite::{params, Connection, OptionalExtension};

use super::sessions;

/// Prefix of every invitation token, so it never looks like a session token.
pub const TOKEN_PREFIX: &str = "nxi_";

/// Default lifetime of an invitation, in seconds (7 days).
pub const DEFAULT_TTL_SECS: u64 = 7 * 24 * 60 * 60;

/// Shortest and longest accepted lifetime, in seconds (1 minute to 30 days).
pub const MIN_TTL_SECS: u64 = 60;
/// Longest accepted lifetime, in seconds.
pub const MAX_TTL_SECS: u64 = 30 * 24 * 60 * 60;

/// One invitation as register needs it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvitationRow {
    /// Invitation id (opaque hex).
    pub id: String,
    /// Tenant the invited user joins.
    pub tenant_id: String,
    /// Email the invitation is for.
    pub email: String,
    /// Role the invited user gets (one of the `users.role` CHECK values).
    pub role: String,
    /// Expiry timestamp (canonical UTC RFC 3339).
    pub expires_at: String,
}

/// Creates one invitation and returns `(id, plaintext token)`.
///
/// Only the token digest is stored; the caller shows the token once.
pub fn create(
    conn: &Connection,
    tenant_id: &str,
    email: &str,
    role: &str,
    created_at: &str,
    expires_at: &str,
) -> rusqlite::Result<(String, String)> {
    let id = sessions::generate_id();
    let token = sessions::generate_prefixed_token(TOKEN_PREFIX);
    conn.execute(
        "INSERT INTO invitations (id, tenant_id, email, role, token_hash, created_at, expires_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            id,
            tenant_id,
            email,
            role,
            sessions::hash_token(&token),
            created_at,
            expires_at
        ],
    )?;
    Ok((id, token))
}

/// The live invitation behind `token_hash`: not consumed and not expired at
/// `now` (canonical UTC RFC 3339, compared lexically).
pub fn find_valid(
    conn: &Connection,
    token_hash: &str,
    now: &str,
) -> rusqlite::Result<Option<InvitationRow>> {
    conn.query_row(
        "SELECT id, tenant_id, email, role, expires_at FROM invitations \
         WHERE token_hash = ?1 AND consumed_at IS NULL AND expires_at > ?2",
        [token_hash, now],
        |row| {
            Ok(InvitationRow {
                id: row.get(0)?,
                tenant_id: row.get(1)?,
                email: row.get(2)?,
                role: row.get(3)?,
                expires_at: row.get(4)?,
            })
        },
    )
    .optional()
}

/// Whether the invitation is still live at `now` (re-checked inside the
/// registration transaction).
pub fn is_live(conn: &Connection, id: &str, now: &str) -> rusqlite::Result<bool> {
    conn.query_row(
        "SELECT 1 FROM invitations \
         WHERE id = ?1 AND consumed_at IS NULL AND expires_at > ?2",
        [id, now],
        |_row| Ok(()),
    )
    .optional()
    .map(|found| found.is_some())
}

/// Marks the invitation consumed; `Ok(false)` means it was already consumed.
pub fn consume(conn: &Connection, id: &str, now: &str) -> rusqlite::Result<bool> {
    let changed = conn.execute(
        "UPDATE invitations SET consumed_at = ?2 WHERE id = ?1 AND consumed_at IS NULL",
        [id, now],
    )?;
    Ok(changed == 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::authn::store::AuthStore;

    const NOW: &str = "2026-06-01T12:00:00Z";
    const EXPIRES: &str = "2026-06-08T12:00:00Z";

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
    fn a_created_invitation_is_found_by_its_token_hash() {
        let (_dir, store) = temp_store();
        let conn = store.connection();
        insert_tenant(conn, "t1");
        let (id, token) =
            create(conn, "t1", "invited@example.com", "operator", NOW, EXPIRES).expect("create");
        assert!(token.starts_with(TOKEN_PREFIX), "{token}");
        assert_ne!(
            token,
            sessions::hash_token(&token),
            "the token is not the hash"
        );

        let row = find_valid(conn, &sessions::hash_token(&token), NOW)
            .expect("query")
            .expect("the invitation is live");
        assert_eq!(row.id, id);
        assert_eq!(row.tenant_id, "t1");
        assert_eq!(row.email, "invited@example.com");
        assert_eq!(row.role, "operator");
        assert_eq!(row.expires_at, EXPIRES);
        assert_eq!(
            find_valid(conn, &token, NOW).expect("query"),
            None,
            "the plaintext token is not stored"
        );
    }

    #[test]
    fn an_expired_or_consumed_invitation_is_not_found() {
        let (_dir, store) = temp_store();
        let conn = store.connection();
        insert_tenant(conn, "t1");
        let (id, token) =
            create(conn, "t1", "invited@example.com", "operator", NOW, EXPIRES).expect("create");
        let hash = sessions::hash_token(&token);

        assert!(
            find_valid(conn, &hash, EXPIRES).expect("query").is_none(),
            "expiry is exclusive"
        );
        assert!(is_live(conn, &id, NOW).expect("live"));
        assert!(!is_live(conn, &id, EXPIRES).expect("expired"));

        assert!(consume(conn, &id, NOW).expect("consume"));
        assert!(!consume(conn, &id, NOW).expect("consuming twice changes nothing"));
        assert!(find_valid(conn, &hash, NOW).expect("query").is_none());
        assert!(!is_live(conn, &id, NOW).expect("consumed"));
    }

    #[test]
    fn the_token_hash_is_unique() {
        let (_dir, store) = temp_store();
        let conn = store.connection();
        insert_tenant(conn, "t1");
        conn.execute(
            "INSERT INTO invitations (id, tenant_id, email, role, token_hash, created_at, expires_at) \
             VALUES ('i1', 't1', 'a@example.com', 'owner', 'same', ?1, ?2)",
            params![NOW, EXPIRES],
        )
        .expect("first invitation");
        let duplicate = conn.execute(
            "INSERT INTO invitations (id, tenant_id, email, role, token_hash, created_at, expires_at) \
             VALUES ('i2', 't1', 'b@example.com', 'owner', 'same', ?1, ?2)",
            params![NOW, EXPIRES],
        );
        assert!(
            duplicate.is_err(),
            "two invitations cannot share a token hash"
        );
    }

    #[test]
    fn an_invitation_needs_its_tenant() {
        let (_dir, store) = temp_store();
        let orphan = store.connection().execute(
            "INSERT INTO invitations (id, tenant_id, email, role, token_hash, created_at, expires_at) \
             VALUES ('i1', 'missing', 'a@example.com', 'owner', 'hash', ?1, ?2)",
            params![NOW, EXPIRES],
        );
        assert!(orphan.is_err());
    }
}
