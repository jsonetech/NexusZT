//! SQLite-backed growth analytics store.
//!
//! Implements [`GrowthRepository`] over a single SQLite file. The adapter owns
//! the schema (one `growth_events` table holding the site id and the stored
//! event as JSON), keeps at most [`DEFAULT_MAX_EVENTS_PER_SITE`] events per
//! site (the oldest are evicted on insert, like the 2500-event cap of the
//! TypeScript server), and delegates every domain decision to `atelier-core`:
//! sanitization and classification to [`sanitize_event`], aggregation to
//! [`aggregate_report`], and the tracker to [`tracker_script`].
//!
//! The single connection lives behind a [`Mutex`], so the adapter is
//! `Send + Sync` and serializes access from the server's worker threads. I/O
//! failures are mapped to [`GrowthError`] with fixed messages; the database
//! path and raw SQLite errors never reach the caller.

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use atelier_core::growth::{aggregate_report, sanitize_event, tracker_script};
use atelier_core::model::growth::{
    GrowthEventRecord, GrowthRange, GrowthReportSummary, GrowthTrafficQuality,
};
use atelier_core::ports::{CollectedEvent, GrowthError, GrowthEventInput, GrowthRepository};
use rusqlite::{params, Connection};

use crate::projects::now_iso8601;

/// Events kept per site, matching `MAX_GROWTH_EVENTS` of the TypeScript server.
pub const DEFAULT_MAX_EVENTS_PER_SITE: usize = 2500;

const SCHEMA: &str = "\
CREATE TABLE IF NOT EXISTS growth_events (
    seq INTEGER PRIMARY KEY AUTOINCREMENT,
    site_id TEXT NOT NULL,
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

    /// Opens (or creates) the database at `path`.
    ///
    /// `max_events_per_site` bounds each site's history; `tracker_origin` is
    /// the public origin the tracker script points at (`scheme://host`, no
    /// trailing slash) and may be empty for a relative endpoint.
    ///
    /// The migration is idempotent (`CREATE TABLE IF NOT EXISTS`), so opening
    /// an existing database only validates the schema.
    pub fn open_with_options(
        path: impl AsRef<Path>,
        max_events_per_site: usize,
        tracker_origin: impl Into<String>,
    ) -> Result<Self, GrowthError> {
        let connection = Connection::open(path).map_err(|_| open_failed())?;
        connection
            .busy_timeout(Duration::from_secs(5))
            .map_err(|_| open_failed())?;
        connection
            .execute_batch(SCHEMA)
            .map_err(|_| GrowthError::StorageFailed(SCHEMA_FAILED.to_string()))?;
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

    fn report(
        &self,
        site_id: &str,
        range: GrowthRange,
        quality: GrowthTrafficQuality,
    ) -> Result<GrowthReportSummary, GrowthError> {
        let events = {
            let connection = self.lock()?;
            read_events(&connection, site_id)?
        };
        Ok(aggregate_report(&events, site_id, range, quality))
    }

    fn clear(&self, site_id: &str) -> Result<(), GrowthError> {
        let connection = self.lock()?;
        connection
            .execute("DELETE FROM growth_events WHERE site_id = ?1", [site_id])
            .map_err(|_| write_failed())?;
        Ok(())
    }

    fn tracker_script(&self, site_id: &str) -> Result<String, GrowthError> {
        Ok(tracker_script(site_id, &self.tracker_origin))
    }
}

// ── Row helpers ────────────────────────────────────────────────────────

/// Reads one site's events in insertion order (oldest first).
fn read_events(
    connection: &Connection,
    site_id: &str,
) -> Result<Vec<GrowthEventRecord>, GrowthError> {
    let mut statement = connection
        .prepare("SELECT json FROM growth_events WHERE site_id = ?1 ORDER BY seq ASC")
        .map_err(|_| read_failed())?;
    let rows = statement
        .query_map([site_id], |row| row.get::<_, String>(0))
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

fn read_failed() -> GrowthError {
    GrowthError::StorageFailed(READ_FAILED.to_string())
}

fn write_failed() -> GrowthError {
    GrowthError::StorageFailed(WRITE_FAILED.to_string())
}
