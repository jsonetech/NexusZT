//! Durable SQLite store for gateway operational state that must survive restarts.
//!
//! Persists:
//! - the most recent `POST /v1/anchor` status snapshot,
//! - the cumulative `anchor_pending_total` failure counter,
//! - published MTC landmarks and scheduler status, and
//! - split-view `(origin, tree_size) -> root_hex` observations.

use std::path::{Path, PathBuf};

use nexus_acp::mtc_leaf::Landmark;
use rusqlite::{params, Connection, OptionalExtension};

use crate::landmark::LandmarkStatus;
use crate::state::AnchorStatusSnapshot;

/// File name of the gateway operational SQLite database inside `state_dir`.
pub const OPS_STORE_FILE: &str = "gateway-ops.sqlite3";

const ANCHOR_STATUS_KEY: &str = "global";
const ANCHOR_PENDING_KEY: &str = "anchor_pending_total";

/// Path to the operational SQLite database inside `state_dir`.
#[must_use]
pub fn ops_store_path(state_dir: &Path) -> PathBuf {
    state_dir.join(OPS_STORE_FILE)
}

/// Thin SQLite wrapper opened per read/write operation (WAL mode, low contention).
pub struct OpsStore {
    conn: Connection,
}

impl OpsStore {
    /// Opens or creates the operational database at `path`.
    pub fn open(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
        }
        let conn = Connection::open(path).map_err(|err| err.to_string())?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = FULL;
             CREATE TABLE IF NOT EXISTS anchor_status (
                 scope        TEXT PRIMARY KEY,
                 payload_json TEXT NOT NULL,
                 updated_at   INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS ops_counters (
                 name  TEXT PRIMARY KEY,
                 value INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS landmarks (
                 tree_size    INTEGER PRIMARY KEY,
                 payload_json TEXT NOT NULL,
                 stored_at    INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS landmark_status (
                 id           INTEGER PRIMARY KEY CHECK (id = 1),
                 payload_json TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS seen_roots (
                 origin    TEXT NOT NULL,
                 tree_size INTEGER NOT NULL,
                 root_hex  TEXT NOT NULL,
                 PRIMARY KEY (origin, tree_size)
             );",
        )
        .map_err(|err| err.to_string())?;
        Ok(Self { conn })
    }

    /// Persists the most recent anchor status snapshot.
    pub fn save_anchor_status(&self, snapshot: &AnchorStatusSnapshot) -> Result<(), String> {
        let json = serde_json::to_string(snapshot).map_err(|err| err.to_string())?;
        self.conn
            .execute(
                "INSERT INTO anchor_status (scope, payload_json, updated_at)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(scope) DO UPDATE SET
                     payload_json = excluded.payload_json,
                     updated_at   = excluded.updated_at",
                params![ANCHOR_STATUS_KEY, json, snapshot.anchored_at as i64],
            )
            .map_err(|err| err.to_string())?;
        Ok(())
    }

    /// Loads the most recent anchor status snapshot, if any.
    pub fn load_anchor_status(&self) -> Result<Option<AnchorStatusSnapshot>, String> {
        let row: Option<String> = self
            .conn
            .query_row(
                "SELECT payload_json FROM anchor_status WHERE scope = ?1",
                params![ANCHOR_STATUS_KEY],
                |r| r.get(0),
            )
            .optional()
            .map_err(|err| err.to_string())?;
        match row {
            Some(json) => serde_json::from_str(&json)
                .map(Some)
                .map_err(|err| err.to_string()),
            None => Ok(None),
        }
    }

    /// Atomically increments and returns the persisted `anchor_pending_total` counter.
    pub fn increment_anchor_pending(&self) -> Result<u64, String> {
        self.conn
            .execute(
                "INSERT INTO ops_counters (name, value) VALUES (?1, 1)
                 ON CONFLICT(name) DO UPDATE SET value = value + 1",
                params![ANCHOR_PENDING_KEY],
            )
            .map_err(|err| err.to_string())?;
        self.load_anchor_pending()
    }

    /// Reads the persisted `anchor_pending_total` counter (0 if unset).
    pub fn load_anchor_pending(&self) -> Result<u64, String> {
        let val: Option<i64> = self
            .conn
            .query_row(
                "SELECT value FROM ops_counters WHERE name = ?1",
                params![ANCHOR_PENDING_KEY],
                |r| r.get(0),
            )
            .optional()
            .map_err(|err| err.to_string())?;
        Ok(val.unwrap_or(0).max(0) as u64)
    }

    /// Persists a published MTC landmark.
    pub fn save_landmark(&self, landmark: &Landmark) -> Result<(), String> {
        let json = serde_json::to_string(landmark).map_err(|err| err.to_string())?;
        self.conn
            .execute(
                "INSERT INTO landmarks (tree_size, payload_json, stored_at)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(tree_size) DO UPDATE SET
                     payload_json = excluded.payload_json,
                     stored_at    = excluded.stored_at",
                params![landmark.tree_size as i64, json, landmark.fetched_at as i64],
            )
            .map_err(|err| err.to_string())?;
        Ok(())
    }

    /// Loads all persisted landmarks ordered by `tree_size` ascending.
    pub fn load_landmarks(&self) -> Result<Vec<Landmark>, String> {
        let mut stmt = self
            .conn
            .prepare("SELECT payload_json FROM landmarks ORDER BY tree_size ASC")
            .map_err(|err| err.to_string())?;
        let rows = stmt
            .query_map([], |r| r.get::<_, String>(0))
            .map_err(|err| err.to_string())?;
        let mut out = Vec::new();
        for row in rows {
            let json = row.map_err(|err| err.to_string())?;
            let lm: Landmark = serde_json::from_str(&json).map_err(|err| err.to_string())?;
            out.push(lm);
        }
        Ok(out)
    }

    /// Persists the latest landmark scheduler status snapshot.
    pub fn save_landmark_status(&self, status: &LandmarkStatus) -> Result<(), String> {
        let json = serde_json::to_string(status).map_err(|err| err.to_string())?;
        self.conn
            .execute(
                "INSERT INTO landmark_status (id, payload_json) VALUES (1, ?1)
                 ON CONFLICT(id) DO UPDATE SET payload_json = excluded.payload_json",
                params![json],
            )
            .map_err(|err| err.to_string())?;
        Ok(())
    }

    /// Loads the persisted landmark scheduler status snapshot.
    pub fn load_landmark_status(&self) -> Result<Option<LandmarkStatus>, String> {
        let row: Option<String> = self
            .conn
            .query_row(
                "SELECT payload_json FROM landmark_status WHERE id = 1",
                [],
                |r| r.get(0),
            )
            .optional()
            .map_err(|err| err.to_string())?;
        match row {
            Some(json) => serde_json::from_str(&json)
                .map(Some)
                .map_err(|err| err.to_string()),
            None => Ok(None),
        }
    }

    /// Records `(origin, tree_size) -> root_hex` and fails closed on split-view.
    pub fn record_seen_root(
        &self,
        origin: &str,
        tree_size: u64,
        root_hex: &str,
    ) -> Result<(), String> {
        let existing: Option<String> = self
            .conn
            .query_row(
                "SELECT root_hex FROM seen_roots WHERE origin = ?1 AND tree_size = ?2",
                params![origin, tree_size as i64],
                |r| r.get(0),
            )
            .optional()
            .map_err(|err| err.to_string())?;
        if let Some(prev) = existing {
            if prev != root_hex {
                return Err(format!(
                    "split view detected for {origin} at tree_size {tree_size}: previous {prev}, new {root_hex}"
                ));
            }
            return Ok(());
        }
        self.conn
            .execute(
                "INSERT INTO seen_roots (origin, tree_size, root_hex) VALUES (?1, ?2, ?3)",
                params![origin, tree_size as i64, root_hex],
            )
            .map_err(|err| err.to_string())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_acp::verify_policy::{AlgorithmId, SignatureSlot};

    fn temp_db(name: &str) -> PathBuf {
        std::env::temp_dir()
            .join(format!("nexus-ops-store-{name}-{}", std::process::id()))
            .join(OPS_STORE_FILE)
    }

    #[test]
    fn persists_anchor_status_counters_and_landmarks_across_reopen() {
        let path = temp_db("roundtrip");
        let _ = std::fs::remove_file(&path);
        let store = OpsStore::open(&path).expect("open");

        let snap = AnchorStatusSnapshot {
            ok: true,
            anchored_at: 1_735_140_000,
            tree_size: Some(42),
            root_hex: Some("aa".repeat(32)),
            tsa_token_hex: Some("3080".to_owned()),
            error: None,
        };
        store.save_anchor_status(&snap).expect("save snap");
        assert_eq!(store.increment_anchor_pending().expect("inc 1"), 1);
        assert_eq!(store.increment_anchor_pending().expect("inc 2"), 2);

        let lm = Landmark {
            tree_size: 42,
            root: [0xAA; 32],
            fetched_at: 1_735_140_000,
            signatures: vec![SignatureSlot {
                alg: AlgorithmId::Ed25519.code(),
                key_id: [1u8; 32],
                signed_at: 1_735_140_000,
                bytes: vec![2u8; 64],
            }],
        };
        store.save_landmark(&lm).expect("save lm");
        store
            .record_seen_root("nexus-zt.log/abcd", 42, &"aa".repeat(32))
            .expect("record root");
        drop(store);

        let reopened = OpsStore::open(&path).expect("reopen");
        let loaded_snap = reopened
            .load_anchor_status()
            .expect("load snap")
            .expect("present");
        assert_eq!(loaded_snap.tree_size, Some(42));
        assert_eq!(reopened.load_anchor_pending().expect("counter"), 2);
        let loaded_lms = reopened.load_landmarks().expect("load lms");
        assert_eq!(loaded_lms, vec![lm]);
        assert!(reopened
            .record_seen_root("nexus-zt.log/abcd", 42, &"bb".repeat(32))
            .is_err());

        let _ = std::fs::remove_dir_all(path.parent().expect("parent"));
    }
}
