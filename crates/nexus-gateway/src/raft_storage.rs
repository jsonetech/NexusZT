//! Prototype SQLite-backed implementation of raft-rs `Storage` for evidence-log
//! replication across gateway replicas (T4-raft).
//!
//! This is a *prototype*: it persists HardState and log entries as JSON in
//! SQLite tables, suitable for demonstrating the Storage trait wiring. It does
//! not yet handle snapshots, compaction, or multi-replica networking.
//!
//! `raft::eraftpb::{HardState, Entry}` do not implement `serde` and their
//! fields are private, so we serialize only the fields we need through small
//! wrapper structs and rebuild via setters.

use bytes::Bytes;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::path::Path;

use raft::eraftpb::{ConfState, Entry, EntryType, HardState, Snapshot};
use raft::RaftState;
use raft::Storage;

/// Serializable snapshot of a raft `HardState`.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct HardStateJson {
    term: u64,
    vote: u64, // node id voted for (0 = none)
    commit: u64,
}

/// Serializable snapshot of a raft `Entry`.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct EntryJson {
    index: u64,
    term: u64,
    r#type: i32,
    data: String, // hex-encoded
}

/// SQLite-backed Raft storage for a single replica.
///
/// Each replica gets its own SQLite file. HardState is stored as a single
/// JSON row; log entries are stored one-per-row ordered by index.
pub struct SqliteStorage {
    conn: Connection,
}

impl SqliteStorage {
    /// Opens or creates the raft SQLite database at `path`.
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
        }
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;\n\
             CREATE TABLE IF NOT EXISTS raft_hard_state (\n\
                 id   INTEGER PRIMARY KEY CHECK (id = 0),\n\
                 json TEXT NOT NULL\n\
             );\n\
             CREATE TABLE IF NOT EXISTS raft_entries (\n\
                 entry_index  INTEGER PRIMARY KEY,\n\
                 term   INTEGER NOT NULL,\n\
                 type   INTEGER NOT NULL,\n\
                 data   BLOB NOT NULL\n\
             );\n\
             CREATE INDEX IF NOT EXISTS idx_raft_entries_index ON raft_entries(entry_index);",
        )?;
        Ok(SqliteStorage { conn })
    }

    fn load_hard_state(&self) -> rusqlite::Result<Option<HardState>> {
        let row: Option<String> = self
            .conn
            .query_row("SELECT json FROM raft_hard_state WHERE id = 0", [], |r| {
                r.get(0)
            })
            .optional()?;
        match row {
            Some(json) => {
                let hs_json: HardStateJson = serde_json::from_str(&json)
                    .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
                let mut hs = HardState::default();
                hs.set_term(hs_json.term);
                hs.set_vote(hs_json.vote);
                hs.set_commit(hs_json.commit);
                Ok(Some(hs))
            }
            None => Ok(None),
        }
    }

    #[allow(dead_code)]
    fn save_hard_state(&self, hs: &HardState) -> rusqlite::Result<()> {
        let hs_json = HardStateJson {
            term: hs.get_term(),
            vote: hs.get_vote(),
            commit: hs.get_commit(),
        };
        let json = serde_json::to_string(&hs_json)
            .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
        self.conn.execute(
            "INSERT INTO raft_hard_state (id, json) VALUES (0, ?1)
             ON CONFLICT(id) DO UPDATE SET json = excluded.json",
            params![json],
        )?;
        Ok(())
    }

    fn load_entry(&self, index: u64) -> rusqlite::Result<Option<Entry>> {
        let row: Option<(u64, Vec<u8>)> = self
            .conn
            .query_row(
                "SELECT term, data FROM raft_entries WHERE entry_index = ?1",
                params![index],
                |r| Ok((r.get::<_, u64>(0)?, r.get::<_, Vec<u8>>(1)?)),
            )
            .optional()?;
        match row {
            Some((term, data)) => {
                let entry_json: EntryJson = serde_json::from_slice(&data)
                    .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
                let data = hex::decode(&entry_json.data).unwrap_or_default();
                let r#type = match entry_json.r#type {
                    1 => EntryType::EntryConfChange,
                    2 => EntryType::EntryConfChangeV2,
                    _ => EntryType::EntryNormal,
                };
                let mut entry = Entry::default();
                entry.set_index(entry_json.index);
                entry.set_term(term);
                entry.set_data(Bytes::from(data));
                entry.set_entry_type(r#type);
                Ok(Some(entry))
            }
            None => Ok(None),
        }
    }

    #[allow(dead_code)]
    fn save_entry(&self, entry: &Entry) -> rusqlite::Result<()> {
        let entry_json = EntryJson {
            index: entry.get_index(),
            term: entry.get_term(),
            r#type: entry.get_entry_type() as i32,
            data: hex::encode(entry.get_data()),
        };
        let data = serde_json::to_vec(&entry_json)
            .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
        self.conn.execute(
            "INSERT INTO raft_entries (entry_index, term, type, data) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(entry_index) DO UPDATE SET term = excluded.term, type = excluded.type, data = excluded.data",
            params![
                entry.get_index(),
                entry.get_term(),
                entry.get_entry_type() as i32,
                data
            ],
        )?;
        Ok(())
    }

    #[allow(dead_code)]
    fn delete_entries_from(&self, index: u64) -> rusqlite::Result<()> {
        self.conn.execute(
            "DELETE FROM raft_entries WHERE entry_index >= ?1",
            params![index],
        )?;
        Ok(())
    }
}

impl Storage for SqliteStorage {
    fn initial_state(&self) -> raft::Result<RaftState> {
        let hs = self
            .load_hard_state()
            .map_err(|e| raft::Error::Store(raft::StorageError::Other(Box::new(e))))?;
        match hs {
            Some(hs) => {
                let _first = self.first_index()?;
                let _last = self.last_index()?;
                Ok(RaftState {
                    hard_state: hs,
                    conf_state: ConfState::default(),
                })
            }
            None => Ok(RaftState {
                hard_state: HardState::default(),
                conf_state: ConfState::default(),
            }),
        }
    }

    fn entries(
        &self,
        low: u64,
        high: u64,
        _max_size: impl Into<Option<u64>>,
        _context: raft::GetEntriesContext,
    ) -> raft::Result<Vec<Entry>> {
        let mut entries = Vec::new();
        for i in low..high {
            match self
                .load_entry(i)
                .map_err(|e| raft::Error::Store(raft::StorageError::Other(Box::new(e))))?
            {
                Some(entry) => entries.push(entry),
                None => break,
            }
        }
        Ok(entries)
    }

    fn term(&self, idx: u64) -> raft::Result<u64> {
        if idx == 0 {
            return Ok(self
                .load_hard_state()
                .map_err(|e| raft::Error::Store(raft::StorageError::Other(Box::new(e))))?
                .map(|hs| hs.get_term())
                .unwrap_or(0));
        }
        match self
            .load_entry(idx)
            .map_err(|e| raft::Error::Store(raft::StorageError::Other(Box::new(e))))?
        {
            Some(entry) => Ok(entry.get_term()),
            None => Err(raft::Error::Store(raft::StorageError::Compacted)),
        }
    }

    fn first_index(&self) -> raft::Result<u64> {
        let row: Option<Option<u64>> = self
            .conn
            .query_row("SELECT MIN(entry_index) FROM raft_entries", [], |r| {
                r.get(0)
            })
            .optional()
            .map_err(|e| raft::Error::Store(raft::StorageError::Other(Box::new(e))))?;
        Ok(row.flatten().unwrap_or(1))
    }

    fn last_index(&self) -> raft::Result<u64> {
        let row: Option<Option<u64>> = self
            .conn
            .query_row("SELECT MAX(entry_index) FROM raft_entries", [], |r| {
                r.get(0)
            })
            .optional()
            .map_err(|e| raft::Error::Store(raft::StorageError::Other(Box::new(e))))?;
        Ok(row.flatten().unwrap_or(0))
    }

    fn snapshot(&self, _request_index: u64, _to: u64) -> raft::Result<Snapshot> {
        Err(raft::Error::Store(
            raft::StorageError::SnapshotTemporarilyUnavailable,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sqlite_storage_round_trip() {
        let dir = std::env::temp_dir().join("nexus-zt-raft-test");
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("raft.sqlite");
        let storage = SqliteStorage::open(&path).expect("open sqlite storage");

        // Initial state should be empty/default
        let state = storage.initial_state().expect("initial state");
        assert_eq!(state.hard_state.get_term(), 0);
        assert_eq!(storage.first_index().expect("first index"), 1);
        assert_eq!(storage.last_index().expect("last index"), 0);

        // Append entries
        let mut e1 = Entry::default();
        e1.set_index(1);
        e1.set_term(1);
        e1.set_data(Bytes::from(b"entry-1".to_vec()));
        storage.save_entry(&e1).expect("save entry 1");

        let mut e2 = Entry::default();
        e2.set_index(2);
        e2.set_term(1);
        e2.set_data(Bytes::from(b"entry-2".to_vec()));
        storage.save_entry(&e2).expect("save entry 2");

        // Read back
        let entries = storage
            .entries(1, 3, None, raft::GetEntriesContext::empty(false))
            .expect("entries");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].get_index(), 1);
        assert_eq!(entries[1].get_index(), 2);

        // Term lookup
        assert_eq!(storage.term(1).expect("term 1"), 1);
        assert_eq!(storage.term(2).expect("term 2"), 1);

        // Save hard state
        let mut hs = HardState::default();
        hs.set_term(2);
        hs.set_vote(1);
        hs.set_commit(2);
        storage.save_hard_state(&hs).expect("save hard state");

        let state = storage.initial_state().expect("initial state after hs");
        assert_eq!(state.hard_state.get_term(), 2);
        assert_eq!(state.hard_state.get_commit(), 2);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
