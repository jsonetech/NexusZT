//! PostgreSQL implementation of [`crate::ops_store::OpsStore`] (`--features postgres`).
//!
//! Persists anchor status, `anchor_pending_total`, published MTC landmarks,
//! landmark scheduler status, and split-view `seen_roots` in the tables from
//! `src/ha/migrations/0001_auth_and_ops.sql`.

use deadpool_postgres::Pool;
use nexus_acp::mtc_leaf::Landmark;

use crate::ha::pg_sync::run_sync;
use crate::landmark::LandmarkStatus;
use crate::state::AnchorStatusSnapshot;

const ANCHOR_STATUS_KEY: &str = "global";
const ANCHOR_PENDING_KEY: &str = "anchor_pending_total";

/// Pool-backed PostgreSQL operational store matching `OpsStore` semantics.
#[derive(Clone)]
pub struct PostgresOpsStore {
    pool: Pool,
}

impl PostgresOpsStore {
    /// Creates a store handle over `pool`.
    #[must_use]
    pub fn new(pool: Pool) -> Self {
        Self { pool }
    }

    /// Persists the most recent anchor status snapshot.
    pub fn save_anchor_status(&self, snapshot: &AnchorStatusSnapshot) -> Result<(), String> {
        let json = serde_json::to_string(snapshot).map_err(|e| e.to_string())?;
        let updated_at = snapshot.anchored_at as i64;
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            client
                .execute(
                    "INSERT INTO anchor_status (scope, payload_json, updated_at)
                     VALUES ($1, $2::text::jsonb, $3)
                     ON CONFLICT (scope) DO UPDATE SET
                         payload_json = EXCLUDED.payload_json,
                         updated_at   = EXCLUDED.updated_at",
                    &[&ANCHOR_STATUS_KEY, &json, &updated_at],
                )
                .await
                .map_err(|e| e.to_string())?;
            Ok(())
        })
    }

    /// Loads the most recent anchor status snapshot, if any.
    pub fn load_anchor_status(&self) -> Result<Option<AnchorStatusSnapshot>, String> {
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            let row = client
                .query_opt(
                    "SELECT payload_json FROM anchor_status WHERE scope = $1",
                    &[&ANCHOR_STATUS_KEY],
                )
                .await
                .map_err(|e| e.to_string())?;
            match row {
                Some(r) => {
                    let val: serde_json::Value = r.get(0);
                    serde_json::from_value(val)
                        .map(Some)
                        .map_err(|e| e.to_string())
                }
                None => Ok(None),
            }
        })
    }

    /// Atomically increments and returns the persisted `anchor_pending_total` counter.
    pub fn increment_anchor_pending(&self) -> Result<u64, String> {
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            let row = client
                .query_one(
                    "INSERT INTO ops_counters (name, value) VALUES ($1, 1)
                     ON CONFLICT (name) DO UPDATE SET value = ops_counters.value + 1
                     RETURNING value",
                    &[&ANCHOR_PENDING_KEY],
                )
                .await
                .map_err(|e| e.to_string())?;
            let val: i64 = row.get(0);
            Ok(val.max(0) as u64)
        })
    }

    /// Reads the persisted `anchor_pending_total` counter (0 if unset).
    pub fn load_anchor_pending(&self) -> Result<u64, String> {
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            let row = client
                .query_opt(
                    "SELECT value FROM ops_counters WHERE name = $1",
                    &[&ANCHOR_PENDING_KEY],
                )
                .await
                .map_err(|e| e.to_string())?;
            let val: i64 = row.map_or(0, |r| r.get(0));
            Ok(val.max(0) as u64)
        })
    }

    /// Persists a published MTC landmark.
    pub fn save_landmark(&self, landmark: &Landmark) -> Result<(), String> {
        let json = serde_json::to_string(landmark).map_err(|e| e.to_string())?;
        let tree_size = landmark.tree_size as i64;
        let stored_at = landmark.fetched_at as i64;
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            client
                .execute(
                    "INSERT INTO landmarks (tree_size, payload_json, stored_at)
                     VALUES ($1, $2::text::jsonb, $3)
                     ON CONFLICT (tree_size) DO UPDATE SET
                         payload_json = EXCLUDED.payload_json,
                         stored_at    = EXCLUDED.stored_at",
                    &[&tree_size, &json, &stored_at],
                )
                .await
                .map_err(|e| e.to_string())?;
            Ok(())
        })
    }

    /// Loads all persisted landmarks ordered by `tree_size` ascending.
    pub fn load_landmarks(&self) -> Result<Vec<Landmark>, String> {
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            let rows = client
                .query(
                    "SELECT payload_json FROM landmarks ORDER BY tree_size ASC",
                    &[],
                )
                .await
                .map_err(|e| e.to_string())?;
            let mut out = Vec::with_capacity(rows.len());
            for row in rows {
                let val: serde_json::Value = row.get(0);
                out.push(serde_json::from_value(val).map_err(|e| e.to_string())?);
            }
            Ok(out)
        })
    }

    /// Persists the latest landmark scheduler status snapshot.
    pub fn save_landmark_status(&self, status: &LandmarkStatus) -> Result<(), String> {
        let json = serde_json::to_string(status).map_err(|e| e.to_string())?;
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            client
                .execute(
                    "INSERT INTO landmark_status (id, payload_json) VALUES (1, $1::text::jsonb)
                     ON CONFLICT (id) DO UPDATE SET payload_json = EXCLUDED.payload_json",
                    &[&json],
                )
                .await
                .map_err(|e| e.to_string())?;
            Ok(())
        })
    }

    /// Loads the persisted landmark scheduler status snapshot.
    pub fn load_landmark_status(&self) -> Result<Option<LandmarkStatus>, String> {
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            let row = client
                .query_opt("SELECT payload_json FROM landmark_status WHERE id = 1", &[])
                .await
                .map_err(|e| e.to_string())?;
            match row {
                Some(r) => {
                    let val: serde_json::Value = r.get(0);
                    serde_json::from_value(val)
                        .map(Some)
                        .map_err(|e| e.to_string())
                }
                None => Ok(None),
            }
        })
    }

    /// Records `(origin, tree_size) -> root_hex` and fails closed on split-view.
    pub fn record_seen_root(
        &self,
        origin: &str,
        tree_size: u64,
        root_hex: &str,
    ) -> Result<(), String> {
        let origin = origin.to_owned();
        let root_hex = root_hex.to_owned();
        let ts = tree_size as i64;
        run_sync(&self.pool, move |pool| async move {
            let mut client = pool.get().await.map_err(|e| e.to_string())?;
            let tx = client.transaction().await.map_err(|e| e.to_string())?;
            let existing = tx
                .query_opt(
                    "SELECT root_hex FROM seen_roots WHERE origin = $1 AND tree_size = $2 FOR UPDATE",
                    &[&origin, &ts],
                )
                .await
                .map_err(|e| e.to_string())?;
            if let Some(row) = existing {
                let prev: String = row.get(0);
                if prev != root_hex {
                    return Err(format!(
                        "split view detected for {origin} at tree_size {ts}: previous {prev}, new {root_hex}"
                    ));
                }
                return Ok(());
            }
            tx.execute(
                "INSERT INTO seen_roots (origin, tree_size, root_hex) VALUES ($1, $2, $3)",
                &[&origin, &ts, &root_hex],
            )
            .await
            .map_err(|e| e.to_string())?;
            tx.commit().await.map_err(|e| e.to_string())?;
            Ok(())
        })
    }
}
