//! SQLite-backed project library repository.
//!
//! Implements [`ProjectRepository`] over a single SQLite file. The adapter owns
//! the schema (projects, brand DNA, favorites), stores each record as its JSON
//! document, and produces the same backup document as the Atelier browser
//! service (`studio-state.ts`):
//!
//! ```json
//! {
//!   "exportedAt": "2026-12-17T00:00:00.000Z",
//!   "brandKitDna": { "...": "..." },
//!   "projects": [],
//!   "favoriteProductIds": [],
//!   "favoriteStyleIds": []
//! }
//! ```
//!
//! The single connection lives behind a [`Mutex`], so the adapter is
//! `Send + Sync` and serializes access from the server's worker threads. I/O
//! and parse failures are mapped to [`StoreError`] with fixed messages; the
//! database path and raw SQLite errors never reach the caller.

use std::path::Path;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use atelier_core::model::studio::{BrandKitDna, SavedStudioProject};
use atelier_core::ports::{Favorites, ProjectRepository, StoreError};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

const SCHEMA: &str = "\
CREATE TABLE IF NOT EXISTS projects (
    id TEXT PRIMARY KEY,
    json TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS brand_dna (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    json TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS favorites (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    json TEXT NOT NULL
);
";

const OPEN_FAILED: &str = "could not open the project database";
const SCHEMA_FAILED: &str = "could not prepare the project database";
const READ_FAILED: &str = "could not read the project database";
const WRITE_FAILED: &str = "could not write the project database";
const ENCODE_FAILED: &str = "could not encode the project record";
const STORED_INVALID: &str = "stored record is not valid JSON";
const BACKUP_INVALID: &str = "backup document is not valid JSON";
const LOCK_POISONED: &str = "project database lock is poisoned";

/// SQLite implementation of [`ProjectRepository`].
///
/// One connection is shared behind a [`Mutex`]; every method holds the lock for
/// the duration of its statements, so concurrent callers serialize instead of
/// racing on the file.
pub struct SqliteProjectRepository {
    connection: Mutex<Connection>,
}

impl SqliteProjectRepository {
    /// Opens (or creates) the SQLite database at `path` and applies the schema.
    ///
    /// The migration is idempotent (`CREATE TABLE IF NOT EXISTS`), so opening
    /// an existing database only validates the schema.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StoreError> {
        let connection = Connection::open(path).map_err(|_| open_failed())?;
        connection
            .busy_timeout(Duration::from_secs(5))
            .map_err(|_| open_failed())?;
        connection
            .execute_batch(SCHEMA)
            .map_err(|_| StoreError::WriteFailed(SCHEMA_FAILED.to_string()))?;
        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    fn lock(&self) -> Result<MutexGuard<'_, Connection>, StoreError> {
        self.connection
            .lock()
            .map_err(|_| StoreError::ReadFailed(LOCK_POISONED.to_string()))
    }
}

impl ProjectRepository for SqliteProjectRepository {
    fn list(&self) -> Result<Vec<SavedStudioProject>, StoreError> {
        let connection = self.lock()?;
        list_projects(&connection)
    }

    fn save(&self, project: SavedStudioProject) -> Result<(), StoreError> {
        let json = encode(&project)?;
        let connection = self.lock()?;
        connection
            .execute(
                "INSERT INTO projects (id, json, updated_at) VALUES (?1, ?2, ?3)
                 ON CONFLICT(id) DO UPDATE SET json = excluded.json, updated_at = excluded.updated_at",
                params![project.id, json, project.updated_at],
            )
            .map_err(|_| write_failed())?;
        Ok(())
    }

    fn delete(&self, project_id: &str) -> Result<(), StoreError> {
        let connection = self.lock()?;
        let deleted = connection
            .execute("DELETE FROM projects WHERE id = ?1", [project_id])
            .map_err(|_| write_failed())?;
        if deleted == 0 {
            return Err(StoreError::NotFound(project_id.to_string()));
        }
        Ok(())
    }

    fn brand_dna(&self) -> Result<BrandKitDna, StoreError> {
        let connection = self.lock()?;
        read_brand_dna(&connection)
    }

    fn save_brand_dna(&self, brand_dna: BrandKitDna) -> Result<(), StoreError> {
        let json = encode(&brand_dna)?;
        let connection = self.lock()?;
        connection
            .execute(
                "INSERT INTO brand_dna (id, json) VALUES (1, ?1)
                 ON CONFLICT(id) DO UPDATE SET json = excluded.json",
                [json],
            )
            .map_err(|_| write_failed())?;
        Ok(())
    }

    fn favorites(&self) -> Result<Favorites, StoreError> {
        let connection = self.lock()?;
        read_favorites(&connection)
    }

    fn save_favorites(&self, favorites: Favorites) -> Result<(), StoreError> {
        let json = encode(&favorites)?;
        let connection = self.lock()?;
        connection
            .execute(
                "INSERT INTO favorites (id, json) VALUES (1, ?1)
                 ON CONFLICT(id) DO UPDATE SET json = excluded.json",
                [json],
            )
            .map_err(|_| write_failed())?;
        Ok(())
    }

    fn export_backup(&self) -> Result<String, StoreError> {
        let connection = self.lock()?;
        let favorites = read_favorites(&connection)?;
        let document = BackupDocument {
            exported_at: now_iso8601(),
            brand_kit_dna: read_brand_dna(&connection)?,
            projects: list_projects(&connection)?,
            favorite_product_ids: favorites.product_ids,
            favorite_style_ids: favorites.style_ids,
        };
        serde_json::to_string_pretty(&document).map_err(|_| write_failed())
    }

    fn import_backup(&self, raw_json: &str) -> Result<(), StoreError> {
        // serde also accepts a JSON array for a struct, so the object shape is
        // enforced before the typed parse: a backup is always an object.
        let value: serde_json::Value = serde_json::from_str(raw_json)
            .map_err(|_| StoreError::InvalidPayload(BACKUP_INVALID.to_string()))?;
        if !value.is_object() {
            return Err(StoreError::InvalidPayload(BACKUP_INVALID.to_string()));
        }
        let document: BackupImport = serde_json::from_value(value)
            .map_err(|_| StoreError::InvalidPayload(BACKUP_INVALID.to_string()))?;

        let mut connection = self.lock()?;
        let transaction = connection.transaction().map_err(|_| write_failed())?;

        // Every section is optional: an absent key keeps the stored value,
        // exactly like the browser service.
        if let Some(brand_dna) = document.brand_kit_dna {
            let json = encode(&brand_dna)?;
            transaction
                .execute(
                    "INSERT INTO brand_dna (id, json) VALUES (1, ?1)
                     ON CONFLICT(id) DO UPDATE SET json = excluded.json",
                    [json],
                )
                .map_err(|_| write_failed())?;
        }

        if let Some(projects) = document.projects {
            // The backup replaces the whole project list.
            transaction
                .execute("DELETE FROM projects", [])
                .map_err(|_| write_failed())?;
            for project in projects {
                let json = encode(&project)?;
                transaction
                    .execute(
                        "INSERT INTO projects (id, json, updated_at) VALUES (?1, ?2, ?3)
                         ON CONFLICT(id) DO UPDATE SET json = excluded.json, updated_at = excluded.updated_at",
                        params![project.id, json, project.updated_at],
                    )
                    .map_err(|_| write_failed())?;
            }
        }

        if document.favorite_product_ids.is_some() || document.favorite_style_ids.is_some() {
            let mut favorites = read_favorites(&transaction)?;
            if let Some(product_ids) = document.favorite_product_ids {
                favorites.product_ids = product_ids;
            }
            if let Some(style_ids) = document.favorite_style_ids {
                favorites.style_ids = style_ids;
            }
            let json = encode(&favorites)?;
            transaction
                .execute(
                    "INSERT INTO favorites (id, json) VALUES (1, ?1)
                     ON CONFLICT(id) DO UPDATE SET json = excluded.json",
                    [json],
                )
                .map_err(|_| write_failed())?;
        }

        transaction.commit().map_err(|_| write_failed())
    }
}

// ── Backup document ─────────────────────────────────────────────────────

/// Backup document produced by [`SqliteProjectRepository::export_backup`].
///
/// Field order matches the TypeScript `JSON.stringify` output so the exported
/// document keeps the same layout.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct BackupDocument {
    exported_at: String,
    brand_kit_dna: BrandKitDna,
    projects: Vec<SavedStudioProject>,
    favorite_product_ids: Vec<String>,
    favorite_style_ids: Vec<String>,
}

/// Backup document accepted by [`SqliteProjectRepository::import_backup`].
///
/// `exportedAt` is ignored; every other section is optional.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BackupImport {
    #[serde(default)]
    brand_kit_dna: Option<BrandKitDna>,
    #[serde(default)]
    projects: Option<Vec<SavedStudioProject>>,
    #[serde(default)]
    favorite_product_ids: Option<Vec<String>>,
    #[serde(default)]
    favorite_style_ids: Option<Vec<String>>,
}

// ── Record helpers ──────────────────────────────────────────────────────

/// Newest project first, like the browser service prepending saved projects.
fn list_projects(connection: &Connection) -> Result<Vec<SavedStudioProject>, StoreError> {
    let mut statement = connection
        .prepare("SELECT json FROM projects ORDER BY updated_at DESC, id ASC")
        .map_err(|_| read_failed())?;
    let rows = statement
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(|_| read_failed())?;

    let mut projects = Vec::new();
    for row in rows {
        let json = row.map_err(|_| read_failed())?;
        let project = serde_json::from_str(&json)
            .map_err(|_| StoreError::ReadFailed(STORED_INVALID.into()))?;
        projects.push(project);
    }
    Ok(projects)
}

/// Reads the singleton brand DNA, falling back to the browser default.
fn read_brand_dna(connection: &Connection) -> Result<BrandKitDna, StoreError> {
    match read_singleton(connection, "SELECT json FROM brand_dna WHERE id = 1")? {
        Some(json) => {
            serde_json::from_str(&json).map_err(|_| StoreError::ReadFailed(STORED_INVALID.into()))
        }
        None => Ok(default_brand_dna()),
    }
}

/// Reads the singleton favorites, falling back to an empty selection.
fn read_favorites(connection: &Connection) -> Result<Favorites, StoreError> {
    match read_singleton(connection, "SELECT json FROM favorites WHERE id = 1")? {
        Some(json) => {
            serde_json::from_str(&json).map_err(|_| StoreError::ReadFailed(STORED_INVALID.into()))
        }
        None => Ok(Favorites::default()),
    }
}

fn read_singleton(connection: &Connection, sql: &str) -> Result<Option<String>, StoreError> {
    connection
        .query_row(sql, [], |row| row.get::<_, String>(0))
        .optional()
        .map_err(|_| read_failed())
}

fn encode<T: Serialize>(value: &T) -> Result<String, StoreError> {
    serde_json::to_string(value).map_err(|_| StoreError::WriteFailed(ENCODE_FAILED.to_string()))
}

/// Brand identity used until the user saves one.
///
/// Mirrors `DEFAULT_BRAND_DNA` of the browser service so a fresh database
/// exports and serves the same document as a fresh browser session.
fn default_brand_dna() -> BrandKitDna {
    BrandKitDna {
        brand_name: "Atelier Kinetix".to_string(),
        tagline: "Sistemas visuales de alto impacto para creadores y consultores".to_string(),
        website_url: String::new(),
        primary_color: "#5E6AD2".to_string(),
        secondary_color: "#22D3EE".to_string(),
        font_collection_id: "swiss-grotesk".to_string(),
        vector_asset_id: "vec-atelier-crest".to_string(),
        voice_notes: "Autoridad sobria, arquitectónica y orientada a resultados medibles."
            .to_string(),
    }
}

fn open_failed() -> StoreError {
    StoreError::ReadFailed(OPEN_FAILED.to_string())
}

fn read_failed() -> StoreError {
    StoreError::ReadFailed(READ_FAILED.to_string())
}

fn write_failed() -> StoreError {
    StoreError::WriteFailed(WRITE_FAILED.to_string())
}

// ── Timestamp ───────────────────────────────────────────────────────────

/// Current UTC time as an ISO-8601 string with milliseconds, matching
/// `new Date().toISOString()`.
///
/// Shared with the growth adapter so both stores timestamp records the same
/// way.
pub(crate) fn now_iso8601() -> String {
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let seconds = elapsed.as_secs();
    let millis = elapsed.subsec_millis();
    let days = (seconds / 86_400) as i64;
    let remainder = seconds % 86_400;
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{millis:03}Z",
        remainder / 3600,
        (remainder % 3600) / 60,
        remainder % 60
    )
}

/// Converts days since 1970-01-01 into a proleptic Gregorian date.
///
/// Howard Hinnant's `civil_from_days` algorithm (public domain).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let year = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32; // [1, 31]
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32; // [1, 12]
    (if month <= 2 { year + 1 } else { year }, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_dates_match_known_epochs() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(-1), (1969, 12, 31));
        // 2000 is a leap year: day 11_016 is February 29.
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
        assert_eq!(civil_from_days(11_017), (2000, 3, 1));
    }

    #[test]
    fn now_is_iso8601_utc_with_milliseconds() {
        let now = now_iso8601();
        assert_eq!(now.len(), 24, "{now}");
        assert!(now.ends_with('Z'), "{now}");
        assert_eq!(&now[4..5], "-");
        assert_eq!(&now[7..8], "-");
        assert_eq!(&now[10..11], "T");
        assert_eq!(&now[13..14], ":");
        assert_eq!(&now[16..17], ":");
        assert_eq!(&now[19..20], ".");
        assert!(now[..4].parse::<u32>().unwrap() >= 2024);
    }
}
