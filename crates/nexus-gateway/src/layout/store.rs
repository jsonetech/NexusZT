//! Persistence of layout documents in the authentication database.
//!
//! `user_layouts` keeps one document per `(user, profile, breakpoint)`;
//! `role_layouts` keeps the tenant's governance document per role. Every query
//! is scoped by the key it is given, so a caller can only reach its own user
//! layouts and its own tenant's role layouts.

use rusqlite::{params, OptionalExtension};

use crate::authn::store::{AuthStore, AuthStoreError};

/// One stored layout document and when it was last written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredLayout {
    /// The serialized [`LayoutDocument`](super::LayoutDocument).
    pub layout_json: String,
    /// Canonical UTC RFC 3339 timestamp of the last write.
    pub updated_at: String,
}

impl AuthStore {
    /// The layout `user_id` saved for `profile_id` at `breakpoint`, if any.
    ///
    /// # Errors
    ///
    /// Returns [`AuthStoreError`] if the query fails.
    pub fn get_user_layout(
        &self,
        user_id: &str,
        profile_id: &str,
        breakpoint: &str,
    ) -> Result<Option<StoredLayout>, AuthStoreError> {
        let row = self
            .connection()
            .query_row(
                "SELECT layout_json, updated_at FROM user_layouts \
                 WHERE user_id = ?1 AND profile_id = ?2 AND breakpoint = ?3",
                [user_id, profile_id, breakpoint],
                |row| {
                    Ok(StoredLayout {
                        layout_json: row.get(0)?,
                        updated_at: row.get(1)?,
                    })
                },
            )
            .optional()?;
        Ok(row)
    }

    /// Every layout `user_id` saved for `profile_id`, ordered by breakpoint.
    ///
    /// # Errors
    ///
    /// Returns [`AuthStoreError`] if the query fails.
    pub fn list_user_layouts(
        &self,
        user_id: &str,
        profile_id: &str,
    ) -> Result<Vec<(String, StoredLayout)>, AuthStoreError> {
        let mut statement = self.connection().prepare(
            "SELECT breakpoint, layout_json, updated_at FROM user_layouts \
             WHERE user_id = ?1 AND profile_id = ?2 ORDER BY breakpoint",
        )?;
        let rows = statement.query_map([user_id, profile_id], |row| {
            Ok((
                row.get(0)?,
                StoredLayout {
                    layout_json: row.get(1)?,
                    updated_at: row.get(2)?,
                },
            ))
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Inserts or replaces the layout of `(user_id, profile_id, breakpoint)`.
    ///
    /// The document is validated by the caller before it reaches this point.
    ///
    /// # Errors
    ///
    /// Returns [`AuthStoreError`] if the write fails (for example an unknown
    /// user id).
    pub fn put_user_layout(
        &self,
        user_id: &str,
        profile_id: &str,
        breakpoint: &str,
        layout_json: &str,
        updated_at: &str,
    ) -> Result<(), AuthStoreError> {
        self.connection().execute(
            "INSERT INTO user_layouts (user_id, profile_id, breakpoint, layout_json, updated_at) \
             VALUES (?1, ?2, ?3, ?4, ?5) \
             ON CONFLICT(user_id, profile_id, breakpoint) DO UPDATE SET \
             layout_json = excluded.layout_json, updated_at = excluded.updated_at",
            params![user_id, profile_id, breakpoint, layout_json, updated_at],
        )?;
        Ok(())
    }

    /// Deletes the user layouts of `profile_id`: one breakpoint when
    /// `breakpoint` is given, every breakpoint otherwise. Returns how many
    /// rows were deleted.
    ///
    /// # Errors
    ///
    /// Returns [`AuthStoreError`] if the delete fails.
    pub fn delete_user_layouts(
        &self,
        user_id: &str,
        profile_id: &str,
        breakpoint: Option<&str>,
    ) -> Result<usize, AuthStoreError> {
        let deleted = match breakpoint {
            Some(breakpoint) => self.connection().execute(
                "DELETE FROM user_layouts \
                 WHERE user_id = ?1 AND profile_id = ?2 AND breakpoint = ?3",
                params![user_id, profile_id, breakpoint],
            )?,
            None => self.connection().execute(
                "DELETE FROM user_layouts WHERE user_id = ?1 AND profile_id = ?2",
                params![user_id, profile_id],
            )?,
        };
        Ok(deleted)
    }

    /// The role layout of `tenant_id` for `role`, if the Owner declared one.
    ///
    /// # Errors
    ///
    /// Returns [`AuthStoreError`] if the query fails.
    pub fn get_role_layout(
        &self,
        tenant_id: &str,
        role: &str,
    ) -> Result<Option<String>, AuthStoreError> {
        let row = self
            .connection()
            .query_row(
                "SELECT layout_json FROM role_layouts WHERE tenant_id = ?1 AND role = ?2",
                [tenant_id, role],
                |row| row.get(0),
            )
            .optional()?;
        Ok(row)
    }

    /// Inserts or replaces the role layout of `(tenant_id, role)`.
    ///
    /// # Errors
    ///
    /// Returns [`AuthStoreError`] if the write fails (for example an unknown
    /// tenant id).
    pub fn put_role_layout(
        &self,
        tenant_id: &str,
        role: &str,
        layout_json: &str,
    ) -> Result<(), AuthStoreError> {
        self.connection().execute(
            "INSERT INTO role_layouts (tenant_id, role, layout_json) VALUES (?1, ?2, ?3) \
             ON CONFLICT(tenant_id, role) DO UPDATE SET layout_json = excluded.layout_json",
            params![tenant_id, role, layout_json],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: &str = "2026-06-01T12:00:00Z";
    const LATER: &str = "2026-06-01T13:00:00Z";

    fn open_temp() -> (tempfile::TempDir, AuthStore) {
        let dir = tempfile::tempdir().expect("temp dir");
        let store = AuthStore::open(&dir.path().join("tenants.sqlite3")).expect("open store");
        (dir, store)
    }

    fn seed_user(store: &AuthStore, tenant: &str, user: &str) {
        let conn = store.connection();
        conn.execute(
            "INSERT INTO tenants (id, name, created_at) VALUES (?1, ?1, ?2) \
             ON CONFLICT(id) DO NOTHING",
            params![tenant, NOW],
        )
        .expect("tenant");
        conn.execute(
            "INSERT INTO users (id, tenant_id, email, password_hash, role, created_at) \
             VALUES (?1, ?2, ?1, 'hash', 'owner', ?3)",
            params![user, tenant, NOW],
        )
        .expect("user");
    }

    #[test]
    fn a_user_layout_round_trips_and_upserts_per_breakpoint() {
        let (_dir, store) = open_temp();
        seed_user(&store, "t1", "u1");

        assert_eq!(
            store
                .get_user_layout("u1", "haccp", "desktop")
                .expect("get"),
            None
        );
        store
            .put_user_layout("u1", "haccp", "desktop", r#"{"a":1}"#, NOW)
            .expect("put");
        store
            .put_user_layout("u1", "haccp", "desktop", r#"{"a":2}"#, LATER)
            .expect("replace");
        store
            .put_user_layout("u1", "haccp", "tablet", r#"{"b":1}"#, NOW)
            .expect("second breakpoint");
        store
            .put_user_layout("u1", "ai-act", "desktop", r#"{"c":1}"#, NOW)
            .expect("second profile");

        let desktop = store
            .get_user_layout("u1", "haccp", "desktop")
            .expect("get")
            .expect("stored");
        assert_eq!(desktop.layout_json, r#"{"a":2}"#);
        assert_eq!(desktop.updated_at, LATER);

        let all = store.list_user_layouts("u1", "haccp").expect("list");
        let breakpoints: Vec<&str> = all.iter().map(|(bp, _)| bp.as_str()).collect();
        assert_eq!(breakpoints, ["desktop", "tablet"]);
        assert_eq!(
            store
                .list_user_layouts("u1", "missing")
                .expect("list")
                .len(),
            0
        );
    }

    #[test]
    fn deleting_user_layouts_clears_one_or_every_breakpoint() {
        let (_dir, store) = open_temp();
        seed_user(&store, "t1", "u1");
        for breakpoint in ["desktop", "tablet", "mobile"] {
            store
                .put_user_layout("u1", "haccp", breakpoint, "{}", NOW)
                .expect("put");
        }

        assert_eq!(
            store
                .delete_user_layouts("u1", "haccp", Some("tablet"))
                .expect("delete one"),
            1
        );
        assert_eq!(
            store.list_user_layouts("u1", "haccp").expect("list").len(),
            2
        );
        assert_eq!(
            store
                .delete_user_layouts("u1", "haccp", None)
                .expect("delete all"),
            2
        );
        assert_eq!(
            store
                .delete_user_layouts("u1", "haccp", None)
                .expect("idempotent"),
            0
        );
    }

    #[test]
    fn a_user_layout_needs_an_existing_user() {
        let (_dir, store) = open_temp();
        assert!(store
            .put_user_layout("missing", "haccp", "desktop", "{}", NOW)
            .is_err());
    }

    #[test]
    fn role_layouts_round_trip_and_are_scoped_to_the_tenant() {
        let (_dir, store) = open_temp();
        seed_user(&store, "t1", "u1");
        seed_user(&store, "t2", "u2");

        assert_eq!(store.get_role_layout("t1", "operator").expect("get"), None);
        store
            .put_role_layout("t1", "operator", r#"{"allowedWidgets":["seal.form"]}"#)
            .expect("put");
        store
            .put_role_layout("t1", "operator", r#"{"allowedWidgets":[]}"#)
            .expect("replace");
        assert_eq!(
            store.get_role_layout("t1", "operator").expect("get"),
            Some(r#"{"allowedWidgets":[]}"#.to_owned())
        );
        assert_eq!(
            store.get_role_layout("t2", "operator").expect("get"),
            None,
            "another tenant never sees the layout"
        );
        assert!(store.put_role_layout("missing", "operator", "{}").is_err());
    }

    #[test]
    fn a_role_outside_the_check_list_is_refused() {
        let (_dir, store) = open_temp();
        seed_user(&store, "t1", "u1");
        assert!(store.put_role_layout("t1", "root", "{}").is_err());
        assert!(store
            .put_user_layout("u1", "haccp", "watch", "{}", NOW)
            .is_err());
    }
}
