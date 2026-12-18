//! SQLite-backed growth analytics store.
//!
//! Implements [`GrowthRepository`] over a single SQLite file. The adapter owns
//! the schema: `growth_sites` records who owns each site, and `growth_events`
//! stores the events of a site with a foreign key and `ON DELETE CASCADE`, so
//! deleting a site also deletes its history. At most
//! [`DEFAULT_MAX_EVENTS_PER_SITE`] events are kept per site (the oldest are
//! evicted on insert, like the 2500-event cap of the TypeScript server), and
//! every domain decision is delegated to `atelier-core`: sanitization and
//! classification to [`sanitize_event`], aggregation to [`aggregate_report`],
//! and the tracker to [`tracker_script`].
//!
//! # Ownership
//!
//! Sites are registered per owner before events can be collected. Reports,
//! clears, and deletes filter by both site and owner, and a site owned by
//! somebody else returns [`GrowthError::SiteNotFound`], exactly like a missing
//! one, so a caller cannot probe for other owners' sites.
//!
//! # Migration
//!
//! Databases created before ownership existed only have `growth_events`. On
//! open, every distinct stored site is backfilled as owned by
//! [`LEGACY_OWNER_ID`] (`operator`) with the site id as its label: a documented
//! single-tenant assumption, since the old schema had no principal at all. The
//! events table is then rebuilt in a transaction with its foreign key and
//! cascade, preserving every row and its sequence order. The migration is
//! idempotent: the backfill only inserts missing sites and the rebuild only
//! runs when the foreign key is absent.
//!
//! The single connection lives behind a [`Mutex`], so the adapter is
//! `Send + Sync` and serializes access from the server's worker threads. I/O
//! failures are mapped to [`GrowthError`] with fixed messages; the database
//! path and raw SQLite errors never reach the caller.

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use atelier_core::growth::{
    aggregate_report, clean_growth_str, sanitize_event, tracker_script, validate_site_id,
};
use atelier_core::model::growth::{
    GrowthEventRecord, GrowthRange, GrowthReportSummary, GrowthTrafficQuality,
};
use atelier_core::ports::{
    CollectedEvent, GrowthError, GrowthEventInput, GrowthOwnerId, GrowthRepository, GrowthSite,
};
use rusqlite::{params, Connection, OptionalExtension};

use crate::projects::now_iso8601;

/// Events kept per site, matching `MAX_GROWTH_EVENTS` of the TypeScript server.
pub const DEFAULT_MAX_EVENTS_PER_SITE: usize = 2500;

/// Owner assigned to sites found in a database that predates ownership.
///
/// The legacy schema had no principal, so the migration assumes a single
/// tenant and groups every existing site under this synthetic owner.
pub const LEGACY_OWNER_ID: &str = "operator";

/// Longest stored site label, in characters.
const MAX_LABEL_LEN: usize = 120;

const SCHEMA: &str = "\
CREATE TABLE IF NOT EXISTS growth_sites (
    site_id TEXT PRIMARY KEY,
    owner_id TEXT NOT NULL,
    label TEXT NOT NULL,
    created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS growth_sites_owner ON growth_sites(owner_id, created_at);
CREATE TABLE IF NOT EXISTS growth_events (
    seq INTEGER PRIMARY KEY AUTOINCREMENT,
    site_id TEXT NOT NULL REFERENCES growth_sites(site_id) ON DELETE CASCADE,
    json TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS growth_events_site_seq ON growth_events(site_id, seq);
";

const OPEN_FAILED: &str = "could not open the growth database";
const SCHEMA_FAILED: &str = "could not prepare the growth database";
const READ_FAILED: &str = "could not read the growth database";
const WRITE_FAILED: &str = "could not write the growth database";
const ENCODE_FAILED: &str = "could not encode the growth event";
const STORED_INVALID: &str = "stored growth event is not valid JSON";
const STORED_OWNER_INVALID: &str = "stored growth owner is not valid";
const LOCK_POISONED: &str = "growth database lock is poisoned";

/// SQLite implementation of [`GrowthRepository`].
pub struct SqliteGrowthRepository {
    connection: Mutex<Connection>,
    max_events_per_site: usize,
    tracker_origin: String,
}

impl SqliteGrowthRepository {
    /// Opens (or creates) the database at `path` with the default cap and a
    /// relative tracker endpoint.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, GrowthError> {
        Self::open_with_options(path, DEFAULT_MAX_EVENTS_PER_SITE, "")
    }

    /// Opens (or creates) the database at `path` and migrates it.
    ///
    /// `max_events_per_site` bounds each site's history; `tracker_origin` is
    /// the public origin the tracker script points at (`scheme://host`, no
    /// trailing slash) and may be empty for a relative endpoint.
    ///
    /// The migration is idempotent, so opening an existing database only
    /// validates the schema, backfills missing site rows, and rebuilds the
    /// events table only when it still lacks the ownership foreign key.
    pub fn open_with_options(
        path: impl AsRef<Path>,
        max_events_per_site: usize,
        tracker_origin: impl Into<String>,
    ) -> Result<Self, GrowthError> {
        let mut connection = Connection::open(path).map_err(|_| open_failed())?;
        connection
            .busy_timeout(Duration::from_secs(5))
            .map_err(|_| open_failed())?;
        migrate(&mut connection)?;
        Ok(Self {
            connection: Mutex::new(connection),
            max_events_per_site,
            tracker_origin: tracker_origin.into(),
        })
    }

    fn lock(&self) -> Result<MutexGuard<'_, Connection>, GrowthError> {
        self.connection
            .lock()
            .map_err(|_| GrowthError::StorageFailed(LOCK_POISONED.to_string()))
    }
}

impl GrowthRepository for SqliteGrowthRepository {
    fn collect(&self, event: GrowthEventInput) -> Result<CollectedEvent, GrowthError> {
        let sanitized = sanitize_event(&event);
        let id = new_event_id();
        let record = sanitized.into_record(id.clone(), now_iso8601());
        let json = serde_json::to_string(&record)
            .map_err(|_| GrowthError::StorageFailed(ENCODE_FAILED.to_string()))?;

        let mut connection = self.lock()?;
        // Collection never registers a site implicitly: an unknown site is a
        // not-found, not a new tenant.
        if !site_exists(&connection, &record.site_id)? {
            return Err(GrowthError::SiteNotFound(record.site_id));
        }

        let transaction = connection.transaction().map_err(|_| write_failed())?;
        transaction
            .execute(
                "INSERT INTO growth_events (site_id, json) VALUES (?1, ?2)",
                params![record.site_id, json],
            )
            .map_err(|_| write_failed())?;
        // Per-site cap: keep the newest N rows of the site and drop the rest.
        transaction
            .execute(
                "DELETE FROM growth_events
                 WHERE site_id = ?1 AND seq NOT IN (
                     SELECT seq FROM growth_events
                     WHERE site_id = ?1 ORDER BY seq DESC LIMIT ?2
                 )",
                params![record.site_id, self.max_events_per_site as i64],
            )
            .map_err(|_| write_failed())?;
        transaction.commit().map_err(|_| write_failed())?;

        Ok(CollectedEvent {
            id,
            quality: record.traffic_quality,
        })
    }

    fn register_site(
        &self,
        owner: &GrowthOwnerId,
        site_id: &str,
        label: &str,
    ) -> Result<GrowthSite, GrowthError> {
        let site_id = validate_site_id(site_id)?;
        let label = clean_growth_str(label, MAX_LABEL_LEN);
        let created_at = now_iso8601();

        let connection = self.lock()?;
        // The connection is serialized by the mutex, so this check-then-insert
        // is not racy within the adapter.
        if site_exists(&connection, site_id)? {
            return Err(GrowthError::SiteAlreadyExists(site_id.to_string()));
        }
        connection
            .execute(
                "INSERT INTO growth_sites (site_id, owner_id, label, created_at)
                 VALUES (?1, ?2, ?3, ?4)",
                params![site_id, owner.as_str(), label, created_at],
            )
            .map_err(|_| write_failed())?;
        Ok(GrowthSite {
            site_id: site_id.to_string(),
            owner_id: owner.clone(),
            label,
            created_at,
        })
    }

    fn list_sites(&self, owner: &GrowthOwnerId) -> Result<Vec<GrowthSite>, GrowthError> {
        let connection = self.lock()?;
        let mut statement = connection
            .prepare(
                "SELECT site_id, owner_id, label, created_at
                 FROM growth_sites
                 WHERE owner_id = ?1
                 ORDER BY created_at DESC, site_id ASC",
            )
            .map_err(|_| read_failed())?;
        let rows = statement
            .query_map([owner.as_str()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                ))
            })
            .map_err(|_| read_failed())?;

        let mut sites = Vec::new();
        for row in rows {
            let (site_id, owner_id, label, created_at) = row.map_err(|_| read_failed())?;
            sites.push(GrowthSite {
                site_id,
                owner_id: stored_owner(&owner_id)?,
                label,
                created_at,
            });
        }
        Ok(sites)
    }

    fn owner_of(&self, site_id: &str) -> Result<Option<GrowthOwnerId>, GrowthError> {
        let connection = self.lock()?;
        let raw = connection
            .query_row(
                "SELECT owner_id FROM growth_sites WHERE site_id = ?1",
                [site_id],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .map_err(|_| read_failed())?;
        raw.as_deref().map(stored_owner).transpose()
    }

    fn delete_site(&self, owner: &GrowthOwnerId, site_id: &str) -> Result<(), GrowthError> {
        let connection = self.lock()?;
        let deleted = connection
            .execute(
                "DELETE FROM growth_sites WHERE site_id = ?1 AND owner_id = ?2",
                params![site_id, owner.as_str()],
            )
            .map_err(|_| write_failed())?;
        if deleted == 0 {
            return Err(GrowthError::SiteNotFound(site_id.to_string()));
        }
        Ok(())
    }

    fn report(
        &self,
        owner: &GrowthOwnerId,
        site_id: &str,
        range: GrowthRange,
        quality: GrowthTrafficQuality,
    ) -> Result<GrowthReportSummary, GrowthError> {
        let events = {
            let connection = self.lock()?;
            if !owns_site(&connection, owner, site_id)? {
                return Err(GrowthError::SiteNotFound(site_id.to_string()));
            }
            read_events(&connection, owner, site_id)?
        };
        Ok(aggregate_report(&events, site_id, range, quality))
    }

    fn clear(&self, owner: &GrowthOwnerId, site_id: &str) -> Result<(), GrowthError> {
        let connection = self.lock()?;
        if !owns_site(&connection, owner, site_id)? {
            return Err(GrowthError::SiteNotFound(site_id.to_string()));
        }
        connection
            .execute(
                "DELETE FROM growth_events
                 WHERE site_id = ?1 AND site_id IN (
                     SELECT site_id FROM growth_sites WHERE owner_id = ?2
                 )",
                params![site_id, owner.as_str()],
            )
            .map_err(|_| write_failed())?;
        Ok(())
    }

    fn tracker_script(&self, site_id: &str) -> Result<Option<String>, GrowthError> {
        let connection = self.lock()?;
        if !site_exists(&connection, site_id)? {
            return Ok(None);
        }
        Ok(Some(tracker_script(site_id, &self.tracker_origin)))
    }
}

// ── Migration ──────────────────────────────────────────────────────────

/// Applies the schema and the ownership migration.
fn migrate(connection: &mut Connection) -> Result<(), GrowthError> {
    // SQLite defaults the pragma to OFF and it is per connection.
    connection
        .execute_batch("PRAGMA foreign_keys = ON;")
        .map_err(|_| schema_failed())?;
    connection
        .execute_batch(SCHEMA)
        .map_err(|_| schema_failed())?;
    backfill_legacy_sites(connection)?;
    if !events_have_foreign_key(connection)? {
        rebuild_events_with_foreign_key(connection)?;
    }
    Ok(())
}

/// Registers every stored site that predates ownership under
/// [`LEGACY_OWNER_ID`].
fn backfill_legacy_sites(connection: &Connection) -> Result<(), GrowthError> {
    connection
        .execute(
            "INSERT INTO growth_sites (site_id, owner_id, label, created_at)
             SELECT DISTINCT site_id, ?1, site_id, ?2
             FROM growth_events
             WHERE site_id NOT IN (SELECT site_id FROM growth_sites)",
            params![LEGACY_OWNER_ID, now_iso8601()],
        )
        .map_err(|_| schema_failed())?;
    Ok(())
}

/// Whether `growth_events` already carries the ownership foreign key.
fn events_have_foreign_key(connection: &Connection) -> Result<bool, GrowthError> {
    let mut statement = connection
        .prepare("PRAGMA foreign_key_list(growth_events)")
        .map_err(|_| read_failed())?;
    let mut rows = statement.query([]).map_err(|_| read_failed())?;
    rows.next()
        .map(|row| row.is_some())
        .map_err(|_| read_failed())
}

/// Rebuilds `growth_events` with the foreign key and cascade, preserving every
/// row, its sequence order, and the autoincrement high-water mark.
fn rebuild_events_with_foreign_key(connection: &mut Connection) -> Result<(), GrowthError> {
    let transaction = connection.transaction().map_err(|_| write_failed())?;
    transaction
        .execute_batch(
            "CREATE TABLE growth_events_migrated (
                 seq INTEGER PRIMARY KEY AUTOINCREMENT,
                 site_id TEXT NOT NULL REFERENCES growth_sites(site_id) ON DELETE CASCADE,
                 json TEXT NOT NULL
             );
             INSERT INTO growth_events_migrated (seq, site_id, json)
                 SELECT seq, site_id, json FROM growth_events;
             DROP TABLE growth_events;
             ALTER TABLE growth_events_migrated RENAME TO growth_events;
             CREATE INDEX IF NOT EXISTS growth_events_site_seq
                 ON growth_events(site_id, seq);",
        )
        .map_err(|_| write_failed())?;
    transaction.commit().map_err(|_| write_failed())
}

// ── Row helpers ────────────────────────────────────────────────────────

/// Whether a site is registered, regardless of its owner.
fn site_exists(connection: &Connection, site_id: &str) -> Result<bool, GrowthError> {
    connection
        .query_row(
            "SELECT 1 FROM growth_sites WHERE site_id = ?1",
            [site_id],
            |_| Ok(()),
        )
        .optional()
        .map(|row| row.is_some())
        .map_err(|_| read_failed())
}

/// Whether `owner` owns `site_id`.
fn owns_site(
    connection: &Connection,
    owner: &GrowthOwnerId,
    site_id: &str,
) -> Result<bool, GrowthError> {
    connection
        .query_row(
            "SELECT 1 FROM growth_sites WHERE site_id = ?1 AND owner_id = ?2",
            params![site_id, owner.as_str()],
            |_| Ok(()),
        )
        .optional()
        .map(|row| row.is_some())
        .map_err(|_| read_failed())
}

/// Validates an owner identifier read back from the database.
fn stored_owner(raw: &str) -> Result<GrowthOwnerId, GrowthError> {
    GrowthOwnerId::new(raw)
        .map_err(|_| GrowthError::StorageFailed(STORED_OWNER_INVALID.to_string()))
}

/// Reads one owner's events of one site in insertion order (oldest first).
fn read_events(
    connection: &Connection,
    owner: &GrowthOwnerId,
    site_id: &str,
) -> Result<Vec<GrowthEventRecord>, GrowthError> {
    let mut statement = connection
        .prepare(
            "SELECT e.json FROM growth_events e
             JOIN growth_sites s ON s.site_id = e.site_id
             WHERE e.site_id = ?1 AND s.owner_id = ?2
             ORDER BY e.seq ASC",
        )
        .map_err(|_| read_failed())?;
    let rows = statement
        .query_map(params![site_id, owner.as_str()], |row| {
            row.get::<_, String>(0)
        })
        .map_err(|_| read_failed())?;

    let mut events = Vec::new();
    for row in rows {
        let json = row.map_err(|_| read_failed())?;
        let event = serde_json::from_str(&json)
            .map_err(|_| GrowthError::ReportFailed(STORED_INVALID.to_string()))?;
        events.push(event);
    }
    Ok(events)
}

/// Identifier of a new event: 12 hexadecimal characters, the same length as
/// `randomUUID().slice(0, 12)` of the TypeScript server.
fn new_event_id() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos() as u64)
        .unwrap_or_default();
    let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
    let mixed = nanos ^ counter.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    format!("{mixed:016x}")[..12].to_string()
}

fn open_failed() -> GrowthError {
    GrowthError::StorageFailed(OPEN_FAILED.to_string())
}

fn schema_failed() -> GrowthError {
    GrowthError::StorageFailed(SCHEMA_FAILED.to_string())
}

fn read_failed() -> GrowthError {
    GrowthError::StorageFailed(READ_FAILED.to_string())
}

fn write_failed() -> GrowthError {
    GrowthError::StorageFailed(WRITE_FAILED.to_string())
}
