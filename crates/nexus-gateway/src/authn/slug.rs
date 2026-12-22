//! Tenant slugs: the unique, URL-safe handle of a tenant.
//!
//! A tenant is resolved at login by id, slug or name (in that order), so the
//! slug is what makes two tenants with the same display name addressable: the
//! names stay free text, the slugs are unique (`tenants_slug` index).

use rusqlite::{Connection, OptionalExtension};

/// Longest suffix tried before giving up on a free slug.
const MAX_SUFFIX: u32 = 1000;

/// Deterministic slug of `name`: ASCII letters and digits are kept
/// (lowercased), every other run of characters becomes one `-`, and an empty
/// result is `"tenant"`.
///
/// It is deliberately locale-free: `Café` and `café` both become `caf`, so the
/// backfill of an existing database never depends on Unicode tables.
#[must_use]
pub fn slugify(name: &str) -> String {
    let mut slug = String::with_capacity(name.len());
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    if slug.is_empty() {
        "tenant".to_owned()
    } else {
        slug
    }
}

/// Whether `slug` is already taken by a tenant.
fn taken(conn: &Connection, slug: &str) -> rusqlite::Result<bool> {
    conn.query_row("SELECT 1 FROM tenants WHERE slug = ?1", [slug], |_row| {
        Ok(())
    })
    .optional()
    .map(|found| found.is_some())
}

/// The first free slug for `name`: `slugify(name)`, then `-2`, `-3`, ... in
/// order. Deterministic, so a backfill and a live registration agree.
pub fn unique_slug(conn: &Connection, name: &str) -> rusqlite::Result<String> {
    let base = slugify(name);
    let mut candidate = base.clone();
    let mut suffix = 2;
    while taken(conn, &candidate)? {
        if suffix > MAX_SUFFIX {
            // Practically unreachable; returning the last candidate lets the
            // unique index refuse it instead of looping forever.
            return Ok(candidate);
        }
        candidate = format!("{base}-{suffix}");
        suffix += 1;
    }
    Ok(candidate)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::authn::store::AuthStore;

    #[test]
    fn names_become_lowercase_dash_separated_slugs() {
        for (name, expected) in [
            ("Acme", "acme"),
            ("  Acme Corp.  ", "acme-corp"),
            ("ACME  --  GmbH", "acme-gmbh"),
            ("Café Ñandú", "caf-and"),
            ("123", "123"),
            ("", "tenant"),
            ("---", "tenant"),
        ] {
            assert_eq!(slugify(name), expected, "{name:?}");
        }
    }

    #[test]
    fn collisions_get_increasing_suffixes() {
        let dir = tempfile::tempdir().expect("temp dir");
        let store = AuthStore::open(&dir.path().join("tenants.sqlite3")).expect("open store");
        let conn = store.connection();
        conn.execute(
            "INSERT INTO tenants (id, name, slug, created_at) \
             VALUES ('t1', 'Acme', 'acme', '2026-01-01T00:00:00Z')",
            [],
        )
        .expect("tenant");
        assert_eq!(unique_slug(conn, "Acme").expect("slug"), "acme-2");
        assert_eq!(unique_slug(conn, "acme").expect("slug"), "acme-2");
        conn.execute(
            "INSERT INTO tenants (id, name, slug, created_at) \
             VALUES ('t2', 'Acme 2', 'acme-2', '2026-01-02T00:00:00Z')",
            [],
        )
        .expect("tenant");
        assert_eq!(unique_slug(conn, "Acme").expect("slug"), "acme-3");
        assert_eq!(unique_slug(conn, "Other").expect("slug"), "other");
    }

    #[test]
    fn the_unique_index_refuses_a_duplicate_slug() {
        let dir = tempfile::tempdir().expect("temp dir");
        let store = AuthStore::open(&dir.path().join("tenants.sqlite3")).expect("open store");
        let conn = store.connection();
        conn.execute(
            "INSERT INTO tenants (id, name, slug, created_at) \
             VALUES ('t1', 'Acme', 'acme', '2026-01-01T00:00:00Z')",
            [],
        )
        .expect("tenant");
        let duplicate = conn.execute(
            "INSERT INTO tenants (id, name, slug, created_at) \
             VALUES ('t2', 'Acme too', 'acme', '2026-01-02T00:00:00Z')",
            [],
        );
        assert!(duplicate.is_err(), "two tenants cannot share a slug");
    }
}
