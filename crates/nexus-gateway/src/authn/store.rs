//! SQLite-backed handle to the multi-tenant authentication database.

use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::Connection;
use rusqlite::OptionalExtension;

use super::{migrations, sessions};

/// Errors from opening or migrating the authentication database.
#[derive(Debug, thiserror::Error)]
pub enum AuthStoreError {
    /// SQLite failed to open, migrate or configure the database.
    #[error("authentication database: {0}")]
    Sqlite(#[from] rusqlite::Error),
    /// The directory that holds the database file could not be created.
    #[error("authentication database directory: {0}")]
    Io(#[from] std::io::Error),
}

/// Handle to the authentication database.
pub struct AuthStore {
    conn: Connection,
}

/// A live session resolved from a token hash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionRow {
    /// Session id (opaque hex).
    pub id: String,
    /// Id of the authenticated user.
    pub user_id: String,
    /// Expiry timestamp (canonical UTC RFC 3339).
    pub expires_at: String,
}

/// A user row as the tenant administration routes expose it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserRecord {
    /// User id (opaque hex).
    pub id: String,
    /// Tenant the user belongs to.
    pub tenant_id: String,
    /// Login email, unique per tenant.
    pub email: String,
    /// Stored role label (one of the `users.role` CHECK values).
    pub role: String,
    /// Whether the user is disabled; a disabled user's sessions never
    /// validate.
    pub disabled: bool,
    /// Creation timestamp (canonical UTC RFC 3339).
    pub created_at: String,
}

/// Why a tenant user write was refused.
#[derive(Debug, thiserror::Error)]
pub enum UserWriteError {
    /// The `(tenant_id, email)` pair already exists.
    #[error("a user with this email already exists in the tenant")]
    Conflict,
    /// The user does not exist in this tenant.
    #[error("user not found in the tenant")]
    NotFound,
    /// The change would leave the tenant without an enabled owner.
    #[error("the tenant would lose its last enabled owner")]
    LastOwner,
    /// SQLite failed.
    #[error("authentication database: {0}")]
    Sqlite(#[from] rusqlite::Error),
}

/// Maps one `users` row (id, tenant_id, email, role, disabled, created_at).
fn user_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<UserRecord> {
    Ok(UserRecord {
        id: row.get(0)?,
        tenant_id: row.get(1)?,
        email: row.get(2)?,
        role: row.get(3)?,
        disabled: row.get::<_, i64>(4)? != 0,
        created_at: row.get(5)?,
    })
}

/// Loads one user of `tenant_id`; a user of another tenant is simply absent.
fn select_user(
    conn: &Connection,
    tenant_id: &str,
    user_id: &str,
) -> rusqlite::Result<Option<UserRecord>> {
    conn.query_row(
        "SELECT id, tenant_id, email, role, disabled, created_at FROM users \
         WHERE id = ?1 AND tenant_id = ?2",
        [user_id, tenant_id],
        user_from_row,
    )
    .optional()
}

/// Counts the enabled owners of `tenant_id` (role `owner`, not disabled).
fn count_enabled_owners_conn(conn: &Connection, tenant_id: &str) -> rusqlite::Result<i64> {
    conn.query_row(
        "SELECT COUNT(*) FROM users WHERE tenant_id = ?1 AND role = 'owner' AND disabled = 0",
        [tenant_id],
        |row| row.get(0),
    )
}

impl AuthStore {
    /// Opens the database at `path` (creating the file and its parent
    /// directory when missing) and migrates it to the current schema.
    ///
    /// The connection runs in WAL mode with `synchronous = NORMAL`, foreign
    /// keys enforced, and a five-second busy timeout for concurrent writers.
    ///
    /// # Errors
    ///
    /// Returns [`AuthStoreError`] if the parent directory cannot be created,
    /// the database cannot be opened, or a migration fails.
    pub fn open(path: &Path) -> Result<Self, AuthStoreError> {
        if let Some(dir) = path.parent() {
            if !dir.as_os_str().is_empty() {
                std::fs::create_dir_all(dir)?;
            }
        }

        let mut conn = Connection::open(path)?;
        conn.busy_timeout(Duration::from_secs(5))?;
        // `execute_batch` (rather than `pragma_update`) because
        // `PRAGMA journal_mode` returns a row.
        conn.execute_batch(
            r#"
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA foreign_keys = ON;
            "#,
        )?;
        migrations::migrate(&mut conn)?;

        Ok(Self { conn })
    }

    /// Default database location: `tenants.sqlite3` in the ACP state directory.
    ///
    /// # Panics
    ///
    /// Panics if the ACP state directory cannot be located; entry points check
    /// [`nexus_acp::hub::try_default_state_dir`] first and report the error.
    #[must_use]
    pub fn default_path() -> PathBuf {
        nexus_acp::hub::default_state_dir().join("tenants.sqlite3")
    }

    /// Borrows the underlying connection.
    #[must_use]
    pub fn connection(&self) -> &Connection {
        &self.conn
    }

    /// Creates a session for `user_id` and returns its generated id.
    ///
    /// `created_at` and `expires_at` are canonical UTC RFC 3339 strings
    /// ("YYYY-MM-DDTHH:MM:SSZ"); `last_seen_at` starts at `created_at`.
    /// Timestamps are compared lexically in SQL, which is chronological
    /// exactly because every write uses that canonical form.
    ///
    /// # Errors
    ///
    /// Returns [`AuthStoreError`] if the insert fails (for example an unknown
    /// `user_id` or a duplicate `token_hash`).
    pub fn create_session(
        &self,
        user_id: &str,
        token_hash: &str,
        created_at: &str,
        expires_at: &str,
    ) -> Result<String, AuthStoreError> {
        let id = sessions::generate_id();
        self.conn.execute(
            "INSERT INTO sessions (id, user_id, token_hash, created_at, last_seen_at, expires_at) \
             VALUES (?1, ?2, ?3, ?4, ?4, ?5)",
            rusqlite::params![id.as_str(), user_id, token_hash, created_at, expires_at],
        )?;
        Ok(id)
    }

    /// Returns the live session for `token_hash`, if any.
    ///
    /// A session is live when it has not been revoked and `expires_at` is
    /// strictly after `now` (canonical UTC RFC 3339, compared lexically).
    ///
    /// # Errors
    ///
    /// Returns [`AuthStoreError`] if the query fails.
    pub fn valid_session(
        &self,
        token_hash: &str,
        now: &str,
    ) -> Result<Option<SessionRow>, AuthStoreError> {
        let row = self
            .conn
            .query_row(
                "SELECT id, user_id, expires_at FROM sessions \
                 WHERE token_hash = ?1 AND revoked_at IS NULL AND expires_at > ?2",
                [token_hash, now],
                |row| {
                    Ok(SessionRow {
                        id: row.get(0)?,
                        user_id: row.get(1)?,
                        expires_at: row.get(2)?,
                    })
                },
            )
            .optional()?;
        Ok(row)
    }

    /// Records activity on a session and pushes its expiry forward.
    ///
    /// # Errors
    ///
    /// Returns [`AuthStoreError`] if the update fails.
    pub fn touch_session(
        &self,
        id: &str,
        last_seen_at: &str,
        expires_at: &str,
    ) -> Result<(), AuthStoreError> {
        self.conn.execute(
            "UPDATE sessions SET last_seen_at = ?2, expires_at = ?3 WHERE id = ?1",
            [id, last_seen_at, expires_at],
        )?;
        Ok(())
    }

    /// Revokes a session; a revoked session never validates again.
    ///
    /// # Errors
    ///
    /// Returns [`AuthStoreError`] if the update fails.
    pub fn revoke_session(&self, id: &str, revoked_at: &str) -> Result<(), AuthStoreError> {
        self.conn.execute(
            "UPDATE sessions SET revoked_at = ?2 WHERE id = ?1",
            [id, revoked_at],
        )?;
        Ok(())
    }

    /// Lists the users of `tenant_id`, oldest first (ties by email).
    ///
    /// # Errors
    ///
    /// Returns [`AuthStoreError`] if the query fails.
    pub fn list_users(&self, tenant_id: &str) -> Result<Vec<UserRecord>, AuthStoreError> {
        let mut statement = self.conn.prepare(
            "SELECT id, tenant_id, email, role, disabled, created_at FROM users \
             WHERE tenant_id = ?1 ORDER BY created_at, email",
        )?;
        let rows = statement.query_map([tenant_id], user_from_row)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Counts the enabled owners of `tenant_id` (role `owner`, not disabled).
    ///
    /// # Errors
    ///
    /// Returns [`AuthStoreError`] if the query fails.
    pub fn count_enabled_owners(&self, tenant_id: &str) -> Result<i64, AuthStoreError> {
        Ok(count_enabled_owners_conn(&self.conn, tenant_id)?)
    }

    /// Inserts one user into `tenant_id` and returns the stored row.
    ///
    /// A constraint violation (the unique index on `(tenant_id, email)`, an
    /// unknown tenant, a role outside the CHECK list) is reported as
    /// [`UserWriteError::Conflict`]; every other failure keeps its SQLite
    /// error.
    ///
    /// # Errors
    ///
    /// Returns [`UserWriteError`] if the insert fails.
    pub fn create_user(
        &self,
        tenant_id: &str,
        email: &str,
        password_hash: &str,
        role: &str,
        created_at: &str,
    ) -> Result<UserRecord, UserWriteError> {
        let id = sessions::generate_id();
        match self.conn.execute(
            "INSERT INTO users (id, tenant_id, email, password_hash, role, created_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![id, tenant_id, email, password_hash, role, created_at],
        ) {
            Ok(_) => Ok(UserRecord {
                id,
                tenant_id: tenant_id.to_owned(),
                email: email.to_owned(),
                role: role.to_owned(),
                disabled: false,
                created_at: created_at.to_owned(),
            }),
            Err(rusqlite::Error::SqliteFailure(failure, _))
                if failure.code == rusqlite::ErrorCode::ConstraintViolation =>
            {
                Err(UserWriteError::Conflict)
            }
            Err(error) => Err(UserWriteError::Sqlite(error)),
        }
    }

    /// Updates the role and/or disabled flag of one user of `tenant_id`.
    ///
    /// The lookup is tenant-scoped: a user of another tenant is
    /// [`UserWriteError::NotFound`], never updated. The change is refused with
    /// [`UserWriteError::LastOwner`] when it would demote or disable the last
    /// enabled owner of the tenant, and disabling a user revokes every live
    /// session of that user in the same transaction.
    ///
    /// # Errors
    ///
    /// Returns [`UserWriteError`] if the user is missing, the last-owner rule
    /// applies, or SQLite fails.
    pub fn update_user(
        &self,
        tenant_id: &str,
        user_id: &str,
        role: Option<&str>,
        disabled: Option<bool>,
        now: &str,
    ) -> Result<UserRecord, UserWriteError> {
        let transaction = self.conn.unchecked_transaction()?;
        let Some(current) = select_user(&transaction, tenant_id, user_id)? else {
            return Err(UserWriteError::NotFound);
        };
        let new_role = role.unwrap_or(&current.role);
        let new_disabled = disabled.unwrap_or(current.disabled);
        let loses_enabled_owner =
            current.role == "owner" && !current.disabled && (new_role != "owner" || new_disabled);
        if loses_enabled_owner && count_enabled_owners_conn(&transaction, tenant_id)? <= 1 {
            return Err(UserWriteError::LastOwner);
        }
        transaction.execute(
            "UPDATE users SET role = ?3, disabled = ?4 WHERE id = ?1 AND tenant_id = ?2",
            rusqlite::params![user_id, tenant_id, new_role, new_disabled as i64],
        )?;
        if new_disabled {
            transaction.execute(
                "UPDATE sessions SET revoked_at = ?2 \
                 WHERE user_id = ?1 AND revoked_at IS NULL",
                [user_id, now],
            )?;
        }
        let updated =
            select_user(&transaction, tenant_id, user_id)?.ok_or(UserWriteError::NotFound)?;
        transaction.commit()?;
        Ok(updated)
    }

    /// Revokes every live session of one user of `tenant_id` and returns how
    /// many rows were revoked.
    ///
    /// # Errors
    ///
    /// Returns [`UserWriteError::NotFound`] for a user of another tenant (the
    /// lookup is tenant-scoped, so its existence never leaks) and
    /// [`UserWriteError::Sqlite`] if SQLite fails.
    pub fn revoke_user_sessions(
        &self,
        tenant_id: &str,
        user_id: &str,
        revoked_at: &str,
    ) -> Result<usize, UserWriteError> {
        let transaction = self.conn.unchecked_transaction()?;
        if select_user(&transaction, tenant_id, user_id)?.is_none() {
            return Err(UserWriteError::NotFound);
        }
        let revoked = transaction.execute(
            "UPDATE sessions SET revoked_at = ?2 WHERE user_id = ?1 AND revoked_at IS NULL",
            [user_id, revoked_at],
        )?;
        transaction.commit()?;
        Ok(revoked)
    }

    /// Returns the active industry profile id of `tenant_id`.
    ///
    /// `None` means no profile: the tenant keeps the legacy home. An unknown
    /// tenant is also `None`; callers reach this with the id of an
    /// authenticated tenant.
    ///
    /// # Errors
    ///
    /// Returns [`AuthStoreError`] if the query fails.
    pub fn get_profile(&self, tenant_id: &str) -> Result<Option<String>, AuthStoreError> {
        let profile_id = self
            .conn
            .query_row(
                "SELECT profile_id FROM tenants WHERE id = ?1",
                [tenant_id],
                |row| row.get::<_, Option<String>>(0),
            )
            .optional()?
            .flatten();
        Ok(profile_id)
    }

    /// Sets (or with `None` clears) the active industry profile of `tenant_id`.
    ///
    /// The id is not checked here: the gateway validates it against the
    /// profile catalog before calling this. An unknown tenant changes nothing.
    ///
    /// # Errors
    ///
    /// Returns [`AuthStoreError`] if the update fails.
    pub fn set_profile(
        &self,
        tenant_id: &str,
        profile_id: Option<&str>,
    ) -> Result<(), AuthStoreError> {
        self.conn.execute(
            "UPDATE tenants SET profile_id = ?2 WHERE id = ?1",
            rusqlite::params![tenant_id, profile_id],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open_temp() -> (tempfile::TempDir, AuthStore) {
        let dir = tempfile::tempdir().expect("temp dir");
        let store = AuthStore::open(&dir.path().join("tenants.sqlite3")).expect("open store");
        (dir, store)
    }

    fn insert_tenant(conn: &Connection, id: &str) {
        conn.execute(
            "INSERT INTO tenants (id, name, created_at) VALUES (?1, ?1, '2026-01-01T00:00:00Z')",
            [id],
        )
        .expect("insert tenant");
    }

    #[test]
    fn a_fresh_database_gets_the_full_schema() {
        let (_dir, store) = open_temp();
        let conn = store.connection();

        let mut stmt = conn
            .prepare("SELECT name FROM sqlite_master")
            .expect("prepare");
        let names: Vec<String> = stmt
            .query_map([], |row| row.get(0))
            .expect("query")
            .collect::<rusqlite::Result<_>>()
            .expect("collect");
        for expected in [
            "tenants",
            "users",
            "sessions",
            "login_attempts",
            "invitations",
            "api_keys",
            "users_tenant_email",
            "sessions_user",
            "tenants_slug",
        ] {
            assert!(
                names.iter().any(|name| name == expected),
                "missing {expected}"
            );
        }

        let version: u32 = conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .expect("user_version");
        assert_eq!(version, migrations::SCHEMA_VERSION);
    }

    #[test]
    fn reopening_an_existing_database_is_idempotent() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("tenants.sqlite3");
        AuthStore::open(&path).expect("first open");
        let reopened = AuthStore::open(&path).expect("second open");

        let version: u32 = reopened
            .connection()
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .expect("user_version");
        assert_eq!(version, migrations::SCHEMA_VERSION);
    }

    #[test]
    fn foreign_keys_are_enforced() {
        let (_dir, store) = open_temp();
        let result = store.connection().execute(
            "INSERT INTO users (id, tenant_id, email, password_hash, role, created_at) \
             VALUES ('u1', 'missing', 'a@example.com', 'hash', 'owner', '2026-01-01T00:00:00Z')",
            [],
        );
        assert!(result.is_err(), "a user needs an existing tenant");
    }

    #[test]
    fn an_email_is_unique_per_tenant() {
        let (_dir, store) = open_temp();
        let conn = store.connection();
        insert_tenant(conn, "t1");
        insert_tenant(conn, "t2");

        let insert_user = |id: &str, tenant: &str| {
            conn.execute(
                "INSERT INTO users (id, tenant_id, email, password_hash, role, created_at) \
                 VALUES (?1, ?2, 'shared@example.com', 'hash', 'operator', '2026-01-01T00:00:00Z')",
                [id, tenant],
            )
        };

        insert_user("u1", "t1").expect("first user");
        assert!(
            insert_user("u2", "t1").is_err(),
            "duplicate (tenant, email) must fail"
        );
        insert_user("u3", "t2").expect("same email under another tenant");
    }

    #[test]
    fn an_unknown_role_is_refused() {
        let (_dir, store) = open_temp();
        let conn = store.connection();
        insert_tenant(conn, "t1");

        let result = conn.execute(
            "INSERT INTO users (id, tenant_id, email, password_hash, role, created_at) \
             VALUES ('u1', 't1', 'a@example.com', 'hash', 'root', '2026-01-01T00:00:00Z')",
            [],
        );
        assert!(result.is_err(), "role 'root' is outside the CHECK list");
    }

    #[test]
    fn journal_mode_is_wal() {
        let (_dir, store) = open_temp();
        let mode: String = store
            .connection()
            .pragma_query_value(None, "journal_mode", |row| row.get(0))
            .expect("journal_mode");
        assert_eq!(mode, "wal");
    }

    const NOW: &str = "2026-06-01T12:00:00Z";
    const LATER: &str = "2026-06-01T13:00:00Z";
    const EXPIRES: &str = "2026-06-02T12:00:00Z";

    fn insert_user(conn: &Connection, id: &str) {
        insert_tenant(conn, "t1");
        conn.execute(
            "INSERT INTO users (id, tenant_id, email, password_hash, role, created_at) \
             VALUES (?1, 't1', ?1, 'hash', 'owner', '2026-01-01T00:00:00Z')",
            [id],
        )
        .expect("insert user");
    }

    /// Seeds one user and creates a session for it, returning
    /// `(session id, token hash)`.
    fn create_session(store: &AuthStore) -> (String, String) {
        insert_user(store.connection(), "u1");
        let token_hash = sessions::hash_token(&sessions::generate_token());
        let id = store
            .create_session("u1", &token_hash, NOW, EXPIRES)
            .expect("create session");
        (id, token_hash)
    }

    #[test]
    fn a_created_session_is_found_before_expiry() {
        let (_dir, store) = open_temp();
        let (id, token_hash) = create_session(&store);

        let row = store
            .valid_session(&token_hash, NOW)
            .expect("query")
            .expect("session must be live");
        assert_eq!(row.id, id);
        assert_eq!(row.user_id, "u1");
        assert_eq!(row.expires_at, EXPIRES);
    }

    #[test]
    fn an_expired_session_is_not_found() {
        let (_dir, store) = open_temp();
        let (_, token_hash) = create_session(&store);

        assert!(
            store
                .valid_session(&token_hash, EXPIRES)
                .expect("query")
                .is_none(),
            "expiry is exclusive: at expires_at the session is already dead"
        );
        assert!(store
            .valid_session(&token_hash, "2026-06-02T12:00:01Z")
            .expect("query")
            .is_none());
    }

    #[test]
    fn a_revoked_session_is_not_found() {
        let (_dir, store) = open_temp();
        let (id, token_hash) = create_session(&store);

        store.revoke_session(&id, LATER).expect("revoke");

        assert!(
            store
                .valid_session(&token_hash, NOW)
                .expect("query")
                .is_none(),
            "a revoked session must not validate even before expiry"
        );
    }

    #[test]
    fn touch_extends_expiry() {
        let (_dir, store) = open_temp();
        let (id, token_hash) = create_session(&store);
        let extended = "2026-06-03T12:00:00Z";

        store.touch_session(&id, LATER, extended).expect("touch");

        let after_original_expiry = "2026-06-02T13:00:00Z";
        let row = store
            .valid_session(&token_hash, after_original_expiry)
            .expect("query")
            .expect("touched session must outlive the original expiry");
        assert_eq!(row.expires_at, extended);
    }

    #[test]
    fn revoke_hides_the_session_but_keeps_the_row() {
        let (_dir, store) = open_temp();
        let (id, token_hash) = create_session(&store);

        assert!(store
            .valid_session(&token_hash, NOW)
            .expect("query")
            .is_some());
        store.revoke_session(&id, LATER).expect("revoke");
        assert!(store
            .valid_session(&token_hash, NOW)
            .expect("query")
            .is_none());

        let kept: i64 = store
            .connection()
            .query_row("SELECT COUNT(*) FROM sessions", [], |row| row.get(0))
            .expect("count");
        assert_eq!(kept, 1, "revocation marks the row, it does not delete it");
    }

    /// Inserts a tenant (once) and one user with `role`.
    fn seed_user(conn: &Connection, tenant: &str, id: &str, email: &str, role: &str) {
        conn.execute(
            "INSERT INTO tenants (id, name, created_at) VALUES (?1, ?1, '2026-01-01T00:00:00Z') \
             ON CONFLICT(id) DO NOTHING",
            [tenant],
        )
        .expect("insert tenant");
        conn.execute(
            "INSERT INTO users (id, tenant_id, email, password_hash, role, created_at) \
             VALUES (?1, ?2, ?3, 'hash', ?4, '2026-01-01T00:00:00Z')",
            rusqlite::params![id, tenant, email, role],
        )
        .expect("insert user");
    }

    #[test]
    fn list_users_is_scoped_to_the_tenant() {
        let (_dir, store) = open_temp();
        let conn = store.connection();
        seed_user(conn, "t1", "u1", "b@example.com", "owner");
        seed_user(conn, "t1", "u2", "a@example.com", "operator");
        seed_user(conn, "t2", "u3", "c@example.com", "owner");

        let users = store.list_users("t1").expect("list");
        let ids: Vec<&str> = users.iter().map(|user| user.id.as_str()).collect();
        assert_eq!(ids, ["u2", "u1"], "same created_at: ordered by email");
        assert!(users.iter().all(|user| user.tenant_id == "t1"));

        let other = store.list_users("t2").expect("list");
        assert_eq!(other.len(), 1);
        assert_eq!(other[0].id, "u3");
        assert!(store.list_users("missing").expect("list").is_empty());
    }

    #[test]
    fn create_user_keeps_the_email_unique_per_tenant() {
        let (_dir, store) = open_temp();
        let conn = store.connection();
        insert_tenant(conn, "t1");
        insert_tenant(conn, "t2");

        let created = store
            .create_user("t1", "shared@example.com", "hash", "operator", NOW)
            .expect("create");
        assert_eq!(created.tenant_id, "t1");
        assert!(!created.disabled);

        let err = store
            .create_user("t1", "shared@example.com", "hash", "operator", NOW)
            .expect_err("duplicate must fail");
        assert!(matches!(err, UserWriteError::Conflict));
        store
            .create_user("t2", "shared@example.com", "hash", "operator", NOW)
            .expect("the same email under another tenant is a different user");
    }

    #[test]
    fn update_user_is_scoped_to_the_tenant() {
        let (_dir, store) = open_temp();
        let conn = store.connection();
        seed_user(conn, "t1", "u1", "owner@example.com", "owner");
        seed_user(conn, "t2", "u2", "target@example.com", "operator");

        let err = store
            .update_user("t1", "u2", Some("auditor"), None, LATER)
            .expect_err("cross-tenant update must fail");
        assert!(matches!(err, UserWriteError::NotFound));

        let mut users = store.list_users("t2").expect("list");
        assert_eq!(
            users.remove(0).role,
            "operator",
            "the other tenant's user is untouched"
        );
    }

    #[test]
    fn the_last_enabled_owner_cannot_be_demoted_or_disabled() {
        let (_dir, store) = open_temp();
        seed_user(store.connection(), "t1", "u1", "owner@example.com", "owner");

        for (role, disabled) in [(Some("operator"), None), (None, Some(true))] {
            let err = store
                .update_user("t1", "u1", role, disabled, LATER)
                .expect_err("the last owner must be protected");
            assert!(
                matches!(err, UserWriteError::LastOwner),
                "{role:?} {disabled:?}"
            );
        }
        assert_eq!(store.count_enabled_owners("t1").expect("count"), 1);

        // A second owner lifts the rule for the first one...
        seed_user(
            store.connection(),
            "t1",
            "u2",
            "second@example.com",
            "owner",
        );
        let demoted = store
            .update_user("t1", "u1", Some("operator"), None, LATER)
            .expect("demote");
        assert_eq!(demoted.role, "operator");
        assert_eq!(store.count_enabled_owners("t1").expect("count"), 1);

        // ...but not for the last one that remains.
        let err = store
            .update_user("t1", "u2", None, Some(true), LATER)
            .expect_err("still the last owner");
        assert!(matches!(err, UserWriteError::LastOwner));

        // With another enabled owner, disabling is allowed.
        seed_user(store.connection(), "t1", "u3", "third@example.com", "owner");
        let disabled = store
            .update_user("t1", "u2", None, Some(true), LATER)
            .expect("disable");
        assert!(disabled.disabled);
    }

    #[test]
    fn disabling_a_user_revokes_every_session() {
        let (_dir, store) = open_temp();
        seed_user(
            store.connection(),
            "t1",
            "u1",
            "user@example.com",
            "operator",
        );
        let first = sessions::hash_token(&sessions::generate_token());
        let second = sessions::hash_token(&sessions::generate_token());
        store
            .create_session("u1", &first, NOW, EXPIRES)
            .expect("first session");
        store
            .create_session("u1", &second, NOW, EXPIRES)
            .expect("second session");

        let updated = store
            .update_user("t1", "u1", None, Some(true), LATER)
            .expect("disable");
        assert!(updated.disabled);
        for token_hash in [&first, &second] {
            assert!(
                store
                    .valid_session(token_hash, NOW)
                    .expect("query")
                    .is_none(),
                "a disabled user's session must not validate"
            );
        }
    }

    #[test]
    fn revoke_user_sessions_counts_live_rows_and_is_tenant_scoped() {
        let (_dir, store) = open_temp();
        seed_user(
            store.connection(),
            "t1",
            "u1",
            "user@example.com",
            "operator",
        );
        seed_user(
            store.connection(),
            "t2",
            "u2",
            "other@example.com",
            "operator",
        );
        let live = sessions::hash_token(&sessions::generate_token());
        let second = sessions::hash_token(&sessions::generate_token());
        let already = sessions::hash_token(&sessions::generate_token());
        store
            .create_session("u1", &live, NOW, EXPIRES)
            .expect("live session");
        store
            .create_session("u1", &second, NOW, EXPIRES)
            .expect("second session");
        let revoked_id = store
            .create_session("u1", &already, NOW, EXPIRES)
            .expect("third session");
        store
            .revoke_session(&revoked_id, LATER)
            .expect("revoke one");

        let err = store
            .revoke_user_sessions("t2", "u1", LATER)
            .expect_err("cross-tenant revoke must fail");
        assert!(matches!(err, UserWriteError::NotFound));

        assert_eq!(
            store
                .revoke_user_sessions("t1", "u1", LATER)
                .expect("revoke all"),
            2,
            "only the two live rows are revoked"
        );
        assert!(store.valid_session(&live, NOW).expect("query").is_none());
        assert!(store.valid_session(&second, NOW).expect("query").is_none());
        assert_eq!(
            store
                .revoke_user_sessions("t1", "u1", LATER)
                .expect("again"),
            0,
            "revocation is idempotent"
        );
    }

    #[test]
    fn the_profile_round_trips_and_clears() {
        let (_dir, store) = open_temp();
        insert_tenant(store.connection(), "t1");

        assert_eq!(
            store.get_profile("t1").expect("get"),
            None,
            "NULL is the legacy home with no profile"
        );
        store.set_profile("t1", Some("haccp")).expect("set");
        assert_eq!(
            store.get_profile("t1").expect("get"),
            Some("haccp".to_owned())
        );
        store.set_profile("t1", Some("ai-act")).expect("replace");
        assert_eq!(
            store.get_profile("t1").expect("get"),
            Some("ai-act".to_owned())
        );
        store.set_profile("t1", None).expect("clear");
        assert_eq!(store.get_profile("t1").expect("get"), None);
    }

    #[test]
    fn the_profile_is_scoped_to_the_tenant() {
        let (_dir, store) = open_temp();
        insert_tenant(store.connection(), "t1");
        insert_tenant(store.connection(), "t2");

        store.set_profile("t1", Some("haccp")).expect("set");
        assert_eq!(
            store.get_profile("t2").expect("get"),
            None,
            "another tenant never sees the profile"
        );
        assert_eq!(
            store.get_profile("missing").expect("get"),
            None,
            "an unknown tenant has no profile"
        );
    }

    #[test]
    fn setting_the_profile_of_an_unknown_tenant_changes_nothing() {
        let (_dir, store) = open_temp();
        insert_tenant(store.connection(), "t1");
        store.set_profile("t1", Some("haccp")).expect("set");
        store
            .set_profile("missing", Some("ai-act"))
            .expect("an unknown tenant is a no-op");
        assert_eq!(
            store.get_profile("t1").expect("get"),
            Some("haccp".to_owned())
        );
    }
}
