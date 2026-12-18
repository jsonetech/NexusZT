//! SQLite-backed freelancer workspace repository.
//!
//! Implements [`FreelancerRepository`] over a single SQLite file: the CRM
//! clients, kanban tasks, habits, and calendar events each live in their own
//! table, with one JSON document per row in the order the caller supplied.
//!
//! The Angular service (`freelancer-service.ts`) kept the same four documents
//! in `localStorage` under the `kitkraft_*_v1` keys and rewrote the whole
//! collection on every change. This adapter keeps that replace-all semantics:
//! [`SqliteFreelancerRepository::save_clients`] and its siblings delete the
//! stored rows and insert the new list inside one transaction, so a reader
//! never observes a half-written collection.
//!
//! The single connection lives behind a [`Mutex`], so the adapter is
//! `Send + Sync` and serializes access from the server's worker threads. I/O
//! and parse failures are mapped to [`StoreError`] with fixed messages; the
//! database path and raw SQLite errors never reach the caller.

use std::path::Path;
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use atelier_core::model::freelancer::{CalendarEventItem, ClientContact, HabitItem, KanbanTask};
use atelier_core::ports::{FreelancerRepository, StoreError};
use rusqlite::{params, Connection};
use serde::de::DeserializeOwned;
use serde::Serialize;

const SCHEMA: &str = "\
CREATE TABLE IF NOT EXISTS freelancer_clients (
    position INTEGER PRIMARY KEY,
    json TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS freelancer_tasks (
    position INTEGER PRIMARY KEY,
    json TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS freelancer_habits (
    position INTEGER PRIMARY KEY,
    json TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS freelancer_calendar (
    position INTEGER PRIMARY KEY,
    json TEXT NOT NULL
);
";

const CLIENTS: &str = "freelancer_clients";
const TASKS: &str = "freelancer_tasks";
const HABITS: &str = "freelancer_habits";
const CALENDAR: &str = "freelancer_calendar";

const OPEN_FAILED: &str = "could not open the freelancer database";
const SCHEMA_FAILED: &str = "could not prepare the freelancer database";
const READ_FAILED: &str = "could not read the freelancer database";
const WRITE_FAILED: &str = "could not write the freelancer database";
const ENCODE_FAILED: &str = "could not encode the freelancer record";
const STORED_INVALID: &str = "stored freelancer record is not valid JSON";
const LOCK_POISONED: &str = "freelancer database lock is poisoned";

/// SQLite implementation of [`FreelancerRepository`].
///
/// One connection is shared behind a [`Mutex`]; every method holds the lock for
/// the duration of its statements, so concurrent callers serialize instead of
/// racing on the file.
pub struct SqliteFreelancerRepository {
    connection: Mutex<Connection>,
}

impl SqliteFreelancerRepository {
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

    fn load<T: DeserializeOwned>(&self, table: &str) -> Result<Vec<T>, StoreError> {
        let connection = self.lock()?;
        load_rows(&connection, table)
    }

    fn replace<T: Serialize>(&self, table: &str, items: &[T]) -> Result<(), StoreError> {
        // Encode before touching the database: an encoding failure must leave
        // the stored collection untouched.
        let mut encoded = Vec::with_capacity(items.len());
        for item in items {
            encoded.push(encode(item)?);
        }

        let mut connection = self.lock()?;
        let transaction = connection.transaction().map_err(|_| write_failed())?;
        transaction
            .execute(&format!("DELETE FROM {table}"), [])
            .map_err(|_| write_failed())?;
        {
            let mut statement = transaction
                .prepare(&format!(
                    "INSERT INTO {table} (position, json) VALUES (?1, ?2)"
                ))
                .map_err(|_| write_failed())?;
            for (position, json) in encoded.iter().enumerate() {
                statement
                    .execute(params![position as i64, json])
                    .map_err(|_| write_failed())?;
            }
        }
        transaction.commit().map_err(|_| write_failed())
    }
}

impl FreelancerRepository for SqliteFreelancerRepository {
    fn clients(&self) -> Result<Vec<ClientContact>, StoreError> {
        self.load(CLIENTS)
    }

    fn save_clients(&self, clients: Vec<ClientContact>) -> Result<(), StoreError> {
        self.replace(CLIENTS, &clients)
    }

    fn tasks(&self) -> Result<Vec<KanbanTask>, StoreError> {
        self.load(TASKS)
    }

    fn save_tasks(&self, tasks: Vec<KanbanTask>) -> Result<(), StoreError> {
        self.replace(TASKS, &tasks)
    }

    fn habits(&self) -> Result<Vec<HabitItem>, StoreError> {
        self.load(HABITS)
    }

    fn save_habits(&self, habits: Vec<HabitItem>) -> Result<(), StoreError> {
        self.replace(HABITS, &habits)
    }

    fn calendar(&self) -> Result<Vec<CalendarEventItem>, StoreError> {
        self.load(CALENDAR)
    }

    fn save_calendar(&self, events: Vec<CalendarEventItem>) -> Result<(), StoreError> {
        self.replace(CALENDAR, &events)
    }
}

// ── Row helpers ─────────────────────────────────────────────────────────

/// Reads one collection in insertion order.
///
/// `table` is always one of the module constants, never caller input.
fn load_rows<T: DeserializeOwned>(
    connection: &Connection,
    table: &str,
) -> Result<Vec<T>, StoreError> {
    let mut statement = connection
        .prepare(&format!("SELECT json FROM {table} ORDER BY position ASC"))
        .map_err(|_| read_failed())?;
    let rows = statement
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(|_| read_failed())?;

    let mut items = Vec::new();
    for row in rows {
        let json = row.map_err(|_| read_failed())?;
        let item = serde_json::from_str(&json)
            .map_err(|_| StoreError::ReadFailed(STORED_INVALID.into()))?;
        items.push(item);
    }
    Ok(items)
}

fn encode<T: Serialize>(value: &T) -> Result<String, StoreError> {
    serde_json::to_string(value).map_err(|_| StoreError::WriteFailed(ENCODE_FAILED.to_string()))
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
