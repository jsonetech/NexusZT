//! Forward-only migrations for the authentication database.
//!
//! `PRAGMA user_version` records the schema version applied so far. Each
//! migration runs inside a transaction together with its version bump, so a
//! failure leaves the database at the last applied version. A released
//! migration is never edited: fix it with a new migration instead.

use rusqlite::{params, Connection};

use super::slug;

/// Schema version this build migrates the database to.
pub const SCHEMA_VERSION: u32 = 6;

struct Migration {
    version: u32,
    sql: &'static str,
    /// Rust code that completes a migration SQL cannot express (a data
    /// backfill that depends on the existing rows). Runs in the same
    /// transaction, after `sql`, before the version bump.
    complete: Option<fn(&Connection) -> rusqlite::Result<()>>,
}

/// Every migration, in ascending version order.
const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        sql: r#"
CREATE TABLE tenants (
    id         TEXT PRIMARY KEY NOT NULL,
    name       TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE users (
    id            TEXT PRIMARY KEY NOT NULL,
    tenant_id     TEXT NOT NULL REFERENCES tenants(id),
    email         TEXT NOT NULL,
    password_hash TEXT NOT NULL,
    role          TEXT NOT NULL CHECK (role IN ('owner', 'operator', 'verifier', 'auditor')),
    disabled      INTEGER NOT NULL DEFAULT 0 CHECK (disabled IN (0, 1)),
    created_at    TEXT NOT NULL
);
CREATE UNIQUE INDEX users_tenant_email ON users(tenant_id, email);

CREATE TABLE sessions (
    id           TEXT PRIMARY KEY NOT NULL,
    user_id      TEXT NOT NULL REFERENCES users(id),
    token_hash   TEXT NOT NULL UNIQUE,
    created_at   TEXT NOT NULL,
    last_seen_at TEXT NOT NULL,
    expires_at   TEXT NOT NULL,
    revoked_at   TEXT
);
CREATE INDEX sessions_user ON sessions(user_id);

CREATE TABLE login_attempts (
    ip           TEXT NOT NULL,
    email        TEXT NOT NULL,
    window_start TEXT NOT NULL,
    count        INTEGER NOT NULL,
    PRIMARY KEY (ip, email)
);
"#,
        complete: None,
    },
    // F1-V1: the active industry profile of a tenant. NULL means the legacy
    // home with no profile; the id is validated against the profile catalog
    // by the gateway, not by a foreign key (the catalog is not a table).
    Migration {
        version: 2,
        sql: "ALTER TABLE tenants ADD COLUMN profile_id TEXT;",
        complete: None,
    },
    // F1-V3: server-side layout engine (blueprint UI §2.2 and §9). A user
    // layout is keyed by user, profile and breakpoint class; a role layout is
    // the tenant's governance document for one role (the Owner declares
    // allowed widgets, locks and required entries inside its JSON).
    Migration {
        version: 3,
        sql: r#"
CREATE TABLE user_layouts (
    user_id     TEXT NOT NULL REFERENCES users(id),
    profile_id  TEXT NOT NULL,
    breakpoint  TEXT NOT NULL CHECK (breakpoint IN ('desktop', 'tablet', 'mobile')),
    layout_json TEXT NOT NULL,
    updated_at  TEXT NOT NULL,
    PRIMARY KEY (user_id, profile_id, breakpoint)
);

CREATE TABLE role_layouts (
    tenant_id   TEXT NOT NULL REFERENCES tenants(id),
    role        TEXT NOT NULL CHECK (role IN ('owner', 'operator', 'verifier', 'auditor')),
    layout_json TEXT NOT NULL,
    PRIMARY KEY (tenant_id, role)
);
"#,
        complete: None,
    },
    // R0.3: invitations. Registration is closed by default; an Owner admits a
    // user by invitation (one email, one role, one expiry). The token is
    // stored only as a SHA-256 digest, like a session token.
    Migration {
        version: 4,
        sql: r#"
CREATE TABLE invitations (
    id          TEXT PRIMARY KEY NOT NULL,
    tenant_id   TEXT NOT NULL REFERENCES tenants(id),
    email       TEXT NOT NULL,
    role        TEXT NOT NULL CHECK (role IN ('owner', 'operator', 'verifier', 'auditor')),
    token_hash  TEXT NOT NULL UNIQUE,
    created_at  TEXT NOT NULL,
    expires_at  TEXT NOT NULL,
    consumed_at TEXT
);
CREATE INDEX invitations_tenant ON invitations(tenant_id);
"#,
        complete: None,
    },
    // R0.7: a unique tenant slug. The backfill below derives it from the
    // existing name on purpose: existing tenants keep one deterministic
    // handle each, collisions get a numeric suffix, and login can address a
    // tenant that shares its display name with another.
    Migration {
        version: 5,
        sql: "ALTER TABLE tenants ADD COLUMN slug TEXT;",
        complete: Some(backfill_tenant_slugs),
    },
    // F2b: tenant API keys (machine credentials). The token is stored only as
    // a SHA-256 digest, like a session; a key has no expiry and is live until
    // `revoked_at` is set. The tenant foreign key scopes every key to one log.
    Migration {
        version: 6,
        sql: r#"
CREATE TABLE api_keys (
    id         TEXT PRIMARY KEY NOT NULL,
    tenant_id  TEXT NOT NULL REFERENCES tenants(id),
    name       TEXT NOT NULL,
    token_hash TEXT NOT NULL UNIQUE,
    created_at TEXT NOT NULL,
    revoked_at TEXT
);
CREATE INDEX api_keys_tenant ON api_keys(tenant_id);
"#,
        complete: None,
    },
];

/// Gives every pre-slug tenant a unique slug (oldest row keeps the base) and
/// then adds the unique index that enforces it from now on.
fn backfill_tenant_slugs(conn: &Connection) -> rusqlite::Result<()> {
    let rows: Vec<(String, String)> = {
        let mut statement = conn.prepare("SELECT id, name FROM tenants ORDER BY created_at, id")?;
        let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
        rows.collect::<rusqlite::Result<_>>()?
    };
    for (id, name) in rows {
        let slug = slug::unique_slug(conn, &name)?;
        conn.execute(
            "UPDATE tenants SET slug = ?2 WHERE id = ?1",
            params![id, slug],
        )?;
    }
    conn.execute_batch("CREATE UNIQUE INDEX tenants_slug ON tenants(slug);")
}

/// Applies every migration newer than the database's current `user_version`.
///
/// # Errors
///
/// Returns the [`rusqlite::Error`] from reading the version, running a
/// migration, or committing its transaction.
pub fn migrate(conn: &mut Connection) -> rusqlite::Result<()> {
    let current: u32 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    for migration in MIGRATIONS.iter().filter(|m| m.version > current) {
        let tx = conn.transaction()?;
        tx.execute_batch(migration.sql)?;
        if let Some(complete) = migration.complete {
            complete(&tx)?;
        }
        tx.pragma_update(None, "user_version", migration.version)?;
        tx.commit()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A database at schema version 1, as the previous release left it.
    fn version_one_database() -> Connection {
        let conn = Connection::open_in_memory().expect("in-memory database");
        conn.execute_batch(MIGRATIONS[0].sql).expect("migration 1");
        conn.pragma_update(None, "user_version", 1)
            .expect("version bump");
        conn.execute(
            "INSERT INTO tenants (id, name, created_at) \
             VALUES ('t1', 'Tenant', '2026-01-01T00:00:00Z')",
            [],
        )
        .expect("seed tenant");
        conn
    }

    #[test]
    fn every_version_is_listed_once_in_ascending_order() {
        let versions: Vec<u32> = MIGRATIONS.iter().map(|m| m.version).collect();
        assert_eq!(versions, [1, 2, 3, 4, 5, 6]);
        assert_eq!(
            MIGRATIONS.last().map(|m| m.version),
            Some(SCHEMA_VERSION),
            "the list reaches SCHEMA_VERSION"
        );
    }

    #[test]
    fn migrating_from_version_one_keeps_the_data_and_adds_the_profile_column() {
        let mut conn = version_one_database();

        migrate(&mut conn).expect("migrate");

        let version: u32 = conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .expect("user_version");
        assert_eq!(version, SCHEMA_VERSION);
        let (name, profile_id): (String, Option<String>) = conn
            .query_row(
                "SELECT name, profile_id FROM tenants WHERE id = 't1'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("the seeded tenant survives");
        assert_eq!(name, "Tenant");
        assert_eq!(
            profile_id, None,
            "existing tenants start on the legacy home"
        );
    }

    #[test]
    fn migrating_twice_is_idempotent() {
        let mut conn = version_one_database();
        migrate(&mut conn).expect("first migrate");
        migrate(&mut conn).expect("second migrate");
        let version: u32 = conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .expect("user_version");
        assert_eq!(version, SCHEMA_VERSION);
    }

    /// A database at schema version 2, with a tenant that has a profile.
    fn version_two_database() -> Connection {
        let conn = Connection::open_in_memory().expect("in-memory database");
        for migration in &MIGRATIONS[..2] {
            conn.execute_batch(migration.sql).expect("migration");
        }
        conn.pragma_update(None, "user_version", 2)
            .expect("version bump");
        conn.execute(
            "INSERT INTO tenants (id, name, created_at, profile_id) \
             VALUES ('t1', 'Tenant', '2026-01-01T00:00:00Z', 'haccp')",
            [],
        )
        .expect("seed tenant");
        conn
    }

    #[test]
    fn migrating_from_version_two_keeps_the_profile_and_adds_the_layout_tables() {
        let mut conn = version_two_database();
        conn.execute_batch("PRAGMA foreign_keys = ON;")
            .expect("foreign keys");

        migrate(&mut conn).expect("migrate");

        let version: u32 = conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .expect("user_version");
        assert_eq!(version, SCHEMA_VERSION);
        let profile_id: Option<String> = conn
            .query_row(
                "SELECT profile_id FROM tenants WHERE id = 't1'",
                [],
                |row| row.get(0),
            )
            .expect("the seeded tenant survives");
        assert_eq!(profile_id.as_deref(), Some("haccp"));

        let mut stmt = conn
            .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
            .expect("prepare");
        let names: Vec<String> = stmt
            .query_map([], |row| row.get(0))
            .expect("query")
            .collect::<rusqlite::Result<_>>()
            .expect("collect");
        for expected in ["user_layouts", "role_layouts"] {
            assert!(
                names.iter().any(|name| name == expected),
                "missing {expected}"
            );
        }

        // The layout rows need their owner rows: a layout of an unknown user
        // or tenant is refused, like every other table with a foreign key.
        let orphan_user = conn.execute(
            "INSERT INTO user_layouts (user_id, profile_id, breakpoint, layout_json, updated_at) \
             VALUES ('missing', 'haccp', 'desktop', '{}', '2026-01-01T00:00:00Z')",
            [],
        );
        assert!(orphan_user.is_err(), "a layout needs an existing user");
        let orphan_tenant = conn.execute(
            "INSERT INTO role_layouts (tenant_id, role, layout_json) \
             VALUES ('missing', 'operator', '{}')",
            [],
        );
        assert!(
            orphan_tenant.is_err(),
            "a role layout needs an existing tenant"
        );
    }

    /// A database at schema version 3 (before invitations and slugs), with
    /// tenants whose names collide once slugified.
    fn version_three_database() -> Connection {
        let conn = Connection::open_in_memory().expect("in-memory database");
        for migration in &MIGRATIONS[..3] {
            conn.execute_batch(migration.sql).expect("migration");
        }
        conn.pragma_update(None, "user_version", 3)
            .expect("version bump");
        for (id, name, created) in [
            ("t-old", "Acme", "2026-01-01T00:00:00Z"),
            ("t-mid", "Acme", "2026-01-02T00:00:00Z"),
            ("t-new", "Acme!", "2026-01-03T00:00:00Z"),
        ] {
            conn.execute(
                "INSERT INTO tenants (id, name, created_at) VALUES (?1, ?2, ?3)",
                params![id, name, created],
            )
            .expect("seed tenant");
        }
        conn
    }

    #[test]
    fn migrating_from_version_three_adds_invitations_and_backfills_unique_slugs() {
        let mut conn = version_three_database();
        migrate(&mut conn).expect("migrate");

        // The oldest row keeps the base slug; the collisions get suffixes in
        // (created_at, id) order.
        let slugs: Vec<(String, String)> = {
            let mut statement = conn
                .prepare("SELECT id, slug FROM tenants ORDER BY created_at, id")
                .expect("prepare");
            let rows = statement
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
                .expect("query");
            rows.collect::<rusqlite::Result<_>>().expect("collect")
        };
        assert_eq!(
            slugs,
            [
                ("t-old".to_owned(), "acme".to_owned()),
                ("t-mid".to_owned(), "acme-2".to_owned()),
                ("t-new".to_owned(), "acme-3".to_owned()),
            ]
        );

        // The unique index refuses a second "acme".
        assert!(
            conn.execute("UPDATE tenants SET slug = 'acme' WHERE id = 't-mid'", [])
                .is_err(),
            "two tenants cannot share a slug"
        );

        // The invitations table exists and needs its tenant.
        let invitations: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'invitations'",
                [],
                |row| row.get(0),
            )
            .expect("count");
        assert_eq!(invitations, 1);
        let orphan = conn.execute(
            "INSERT INTO invitations (id, tenant_id, email, role, token_hash, created_at, expires_at) \
             VALUES ('i1', 'missing', 'a@example.com', 'owner', 'hash', \
                     '2026-01-01T00:00:00Z', '2026-02-01T00:00:00Z')",
            [],
        );
        assert!(orphan.is_err(), "an invitation needs an existing tenant");
    }

    /// A database at schema version 5, before API keys.
    fn version_five_database() -> Connection {
        let conn = Connection::open_in_memory().expect("in-memory database");
        for migration in &MIGRATIONS[..5] {
            conn.execute_batch(migration.sql).expect("migration");
            if let Some(complete) = migration.complete {
                complete(&conn).expect("completion");
            }
        }
        conn.pragma_update(None, "user_version", 5)
            .expect("version bump");
        conn.execute(
            "INSERT INTO tenants (id, name, created_at) VALUES ('t1', 'Tenant', '2026-01-01T00:00:00Z')",
            [],
        )
        .expect("seed tenant");
        conn
    }

    #[test]
    fn migrating_from_version_five_adds_the_api_keys_table() {
        let mut conn = version_five_database();
        conn.execute_batch("PRAGMA foreign_keys = ON;")
            .expect("foreign keys");
        migrate(&mut conn).expect("migrate");

        let version: u32 = conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .expect("user_version");
        assert_eq!(version, SCHEMA_VERSION);
        conn.execute(
            "INSERT INTO api_keys (id, tenant_id, name, token_hash, created_at) \
             VALUES ('k1', 't1', 'ingest', 'hash', '2026-01-01T00:00:00Z')",
            [],
        )
        .expect("the table exists");
        let orphan = conn.execute(
            "INSERT INTO api_keys (id, tenant_id, name, token_hash, created_at) \
             VALUES ('k2', 'missing', 'ingest', 'other', '2026-01-01T00:00:00Z')",
            [],
        );
        assert!(orphan.is_err(), "an API key needs an existing tenant");
    }
}
