// SPDX-License-Identifier: Apache-2.0
//! WAL-mode SQLite persistence for `SessionLog`, `GoalRecord`, and
//! `ScheduleRecord` inside `nexus-harness-core` (behind feature `sqlite`).
//!
//! Uses the workspace-pinned `rusqlite 0.31` dependency (`bundled`). Every
//! loaded `SessionLog` is verified via [`SessionLog::from_events`] so tampered
//! rows fail closed before reaching callers.

use std::path::Path;

use rusqlite::{params, Connection, OptionalExtension};
use thiserror::Error;
use uuid::Uuid;

use crate::goal::GoalRecord;
use crate::schedule::ScheduleRecord;
use crate::session::{SessionError, SessionEvent, SessionLog};

/// Errors returned by [`HarnessSqliteStore`] operations.
#[derive(Debug, Error)]
pub enum StoreError {
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("json codec error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid uuid in store: {0}")]
    InvalidUuid(String),
    #[error("session integrity check failed: {0}")]
    Integrity(#[from] SessionError),
}

/// Durable SQLite store backing `SessionLog`, `GoalRecord`, and `ScheduleRecord`.
pub struct HarnessSqliteStore {
    conn: Connection,
}

impl HarnessSqliteStore {
    /// Opens (or creates) a WAL-mode SQLite database at `path` and migrates schema.
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        let conn = Connection::open(path)?;
        let store = Self { conn };
        store.migrate()?;
        Ok(store)
    }

    /// Opens an isolated in-memory SQLite database (useful for tests).
    pub fn open_in_memory() -> Result<Self, StoreError> {
        let conn = Connection::open_in_memory()?;
        let store = Self { conn };
        store.migrate()?;
        Ok(store)
    }

    fn migrate(&self) -> Result<(), StoreError> {
        self.conn.execute_batch(
            r#"
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS harness_sessions (
                session_id TEXT PRIMARY KEY,
                updated_at_ms INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS harness_session_events (
                session_id TEXT NOT NULL,
                seq INTEGER NOT NULL,
                turn INTEGER NOT NULL,
                step INTEGER NOT NULL,
                correlation_id TEXT NOT NULL,
                kind_json TEXT NOT NULL,
                timestamp_ms INTEGER NOT NULL,
                payload_json TEXT NOT NULL,
                prev_hash TEXT NOT NULL,
                self_hash TEXT NOT NULL,
                PRIMARY KEY (session_id, seq),
                FOREIGN KEY (session_id) REFERENCES harness_sessions(session_id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS harness_goals (
                session_id TEXT PRIMARY KEY,
                goal_json TEXT NOT NULL,
                revision INTEGER NOT NULL,
                updated_seq INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS harness_schedules (
                id TEXT PRIMARY KEY,
                schedule_json TEXT NOT NULL,
                state TEXT NOT NULL,
                next_run_ms INTEGER
            );
            "#,
        )?;
        Ok(())
    }

    /// Atomically persists a full [`SessionLog`] (idempotent upsert per `(session_id, seq)`).
    pub fn save_session(&mut self, log: &SessionLog) -> Result<(), StoreError> {
        log.verify_chain()?;
        let sid = log.session_id.to_string();
        let last_ts = log.events().last().map_or(0, |e| e.timestamp_ms);
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO harness_sessions (session_id, updated_at_ms) VALUES (?1, ?2) \
             ON CONFLICT(session_id) DO UPDATE SET updated_at_ms = excluded.updated_at_ms",
            params![sid, last_ts as i64],
        )?;
        for ev in log.events() {
            let kind_json = serde_json::to_string(&ev.kind)?;
            let payload_json = serde_json::to_string(&ev.payload)?;
            tx.execute(
                "INSERT INTO harness_session_events \
                 (session_id, seq, turn, step, correlation_id, kind_json, timestamp_ms, payload_json, prev_hash, self_hash) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10) \
                 ON CONFLICT(session_id, seq) DO UPDATE SET \
                     self_hash = excluded.self_hash, \
                     payload_json = excluded.payload_json",
                params![
                    sid,
                    ev.seq as i64,
                    ev.turn as i64,
                    ev.step as i64,
                    ev.correlation_id,
                    kind_json,
                    ev.timestamp_ms as i64,
                    payload_json,
                    ev.prev_hash,
                    ev.self_hash,
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Loads and cryptographically verifies a [`SessionLog`] by `session_id`.
    pub fn load_session(&self, session_id: Uuid) -> Result<Option<SessionLog>, StoreError> {
        let sid = session_id.to_string();
        let exists: Option<String> = self
            .conn
            .query_row(
                "SELECT session_id FROM harness_sessions WHERE session_id = ?1",
                params![sid],
                |row| row.get(0),
            )
            .optional()?;
        if exists.is_none() {
            return Ok(None);
        }

        let mut stmt = self.conn.prepare(
            "SELECT seq, turn, step, correlation_id, kind_json, timestamp_ms, payload_json, prev_hash, self_hash \
             FROM harness_session_events WHERE session_id = ?1 ORDER BY seq ASC",
        )?;
        let rows = stmt.query_map(params![sid], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, i64>(5)?,
                row.get::<_, String>(6)?,
                row.get::<_, String>(7)?,
                row.get::<_, String>(8)?,
            ))
        })?;

        let mut events = Vec::new();
        for item in rows {
            let (seq, turn, step, correlation_id, kind_json, timestamp_ms, payload_json, prev_hash, self_hash) = item?;
            events.push(SessionEvent {
                seq: seq as u64,
                turn: turn as u64,
                step: step as u64,
                correlation_id,
                kind: serde_json::from_str(&kind_json)?,
                timestamp_ms: timestamp_ms as u64,
                payload: serde_json::from_str(&payload_json)?,
                prev_hash,
                self_hash,
            });
        }
        Ok(Some(SessionLog::from_events(session_id, events)?))
    }

    pub fn list_sessions(&self) -> Result<Vec<Uuid>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT session_id FROM harness_sessions ORDER BY updated_at_ms DESC, session_id ASC")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
        let mut out = Vec::new();
        for r in rows {
            let raw = r?;
            let id = Uuid::parse_str(&raw).map_err(|_| StoreError::InvalidUuid(raw))?;
            out.push(id);
        }
        Ok(out)
    }

    pub fn save_goal(&self, session_id: Uuid, goal: &GoalRecord) -> Result<(), StoreError> {
        let sid = session_id.to_string();
        let goal_json = serde_json::to_string(goal)?;
        self.conn.execute(
            "INSERT INTO harness_goals (session_id, goal_json, revision, updated_seq) \
             VALUES (?1, ?2, ?3, ?4) \
             ON CONFLICT(session_id) DO UPDATE SET \
                 goal_json = excluded.goal_json, \
                 revision = excluded.revision, \
                 updated_seq = excluded.updated_seq",
            params![sid, goal_json, goal.revision as i64, goal.updated_seq as i64],
        )?;
        Ok(())
    }

    pub fn load_goal(&self, session_id: Uuid) -> Result<Option<GoalRecord>, StoreError> {
        let sid = session_id.to_string();
        let raw: Option<String> = self
            .conn
            .query_row(
                "SELECT goal_json FROM harness_goals WHERE session_id = ?1",
                params![sid],
                |row| row.get(0),
            )
            .optional()?;
        match raw {
            Some(json) => Ok(Some(serde_json::from_str(&json)?)),
            None => Ok(None),
        }
    }

    pub fn save_schedule(&self, rec: &ScheduleRecord) -> Result<(), StoreError> {
        let schedule_json = serde_json::to_string(rec)?;
        let state = serde_json::to_string(&rec.state)?;
        let next_run = rec.next_run_ms.map(|v| v as i64);
        self.conn.execute(
            "INSERT INTO harness_schedules (id, schedule_json, state, next_run_ms) \
             VALUES (?1, ?2, ?3, ?4) \
             ON CONFLICT(id) DO UPDATE SET \
                 schedule_json = excluded.schedule_json, \
                 state = excluded.state, \
                 next_run_ms = excluded.next_run_ms",
            params![rec.id, schedule_json, state, next_run],
        )?;
        Ok(())
    }

    pub fn load_schedule(&self, id: &str) -> Result<Option<ScheduleRecord>, StoreError> {
        let raw: Option<String> = self
            .conn
            .query_row(
                "SELECT schedule_json FROM harness_schedules WHERE id = ?1",
                params![id],
                |row| row.get(0),
            )
            .optional()?;
        match raw {
            Some(json) => Ok(Some(serde_json::from_str(&json)?)),
            None => Ok(None),
        }
    }

    pub fn list_schedules(&self) -> Result<Vec<ScheduleRecord>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT schedule_json FROM harness_schedules ORDER BY id ASC")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(serde_json::from_str(&r?)?);
        }
        Ok(out)
    }

    pub fn delete_schedule(&self, id: &str) -> Result<bool, StoreError> {
        let count = self
            .conn
            .execute("DELETE FROM harness_schedules WHERE id = ?1", params![id])?;
        Ok(count > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::goal::GoalState;
    use crate::schedule::{ScheduleRule, ScheduleState, ScheduleTarget};
    use crate::session::SessionEventKind;
    use serde_json::json;

    #[test]
    fn sqlite_store_round_trips_session_goal_and_schedule() {
        let mut store = HarnessSqliteStore::open_in_memory().unwrap();
        let sid = Uuid::from_u128(42);
        let mut log = SessionLog::new(sid);
        log.append(0, 0, "t0", SessionEventKind::TurnStart, 100, json!({}));
        log.append(
            0,
            1,
            "m0",
            SessionEventKind::SystemMessage,
            101,
            json!({"text": "durable check"}),
        );
        store.save_session(&log).unwrap();

        let loaded = store.load_session(sid).unwrap().expect("session present");
        assert_eq!(loaded.events().len(), 2);
        assert_eq!(loaded.events()[1].self_hash, log.events()[1].self_hash);
        assert_eq!(store.list_sessions().unwrap(), vec![sid]);

        let goal = GoalRecord {
            id: "g-1".into(),
            objective: "Keep chain green".into(),
            criteria: vec!["verify".into()],
            state: GoalState::Active,
            note: None,
            revision: 1,
            updated_seq: 1,
        };
        store.save_goal(sid, &goal).unwrap();
        assert_eq!(store.load_goal(sid).unwrap(), Some(goal));

        let sched = ScheduleRecord {
            id: "s-1".into(),
            label: "Hourly Audit".into(),
            prompt: "audit".into(),
            target: ScheduleTarget::ExistingSession { session_id: sid },
            rule: ScheduleRule::EveryMs {
                interval_ms: 3_600_000,
            },
            state: ScheduleState::Active,
            next_run_ms: Some(3_600_000),
            last_run_ms: None,
            run_count: 0,
        };
        store.save_schedule(&sched).unwrap();
        assert_eq!(store.load_schedule("s-1").unwrap(), Some(sched));
        assert_eq!(store.list_schedules().unwrap().len(), 1);
        assert!(store.delete_schedule("s-1").unwrap());
        assert!(store.load_schedule("s-1").unwrap().is_none());
    }

    #[test]
    fn sqlite_store_rejects_tampered_event_payload_fail_closed() {
        let mut store = HarnessSqliteStore::open_in_memory().unwrap();
        let sid = Uuid::from_u128(99);
        let mut log = SessionLog::new(sid);
        log.append(0, 0, "t0", SessionEventKind::SystemMessage, 1, json!({"text": "ok"}));
        store.save_session(&log).unwrap();

        // Simulate out-of-band tampering in SQLite.
        store
            .conn
            .execute(
                "UPDATE harness_session_events SET payload_json = '{\"text\":\"tampered\"}' WHERE session_id = ?1",
                params![sid.to_string()],
            )
            .unwrap();

        let err = store.load_session(sid).unwrap_err();
        assert!(matches!(err, StoreError::Integrity(SessionError::ChainBroken { seq: 0 })));
    }
}
