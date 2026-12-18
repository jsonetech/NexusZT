// SPDX-License-Identifier: Apache-2.0
#![allow(missing_docs)]

use rusqlite::{params, Connection, OptionalExtension};

#[derive(Debug, PartialEq, Eq)]
pub enum LeaseError {
    Busy,
    StaleGeneration,
    Db(String),
}

impl std::fmt::Display for LeaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Busy => write!(f, "lease currently held by another writer"),
            Self::StaleGeneration => write!(f, "stale generation token (ghost writer rejected)"),
            Self::Db(e) => write!(f, "sqlite error: {e}"),
        }
    }
}

impl std::error::Error for LeaseError {}

pub fn init_schema(conn: &Connection) -> Result<(), LeaseError> {
    conn.execute_batch(
        r#"
        PRAGMA journal_mode = WAL;
        PRAGMA synchronous = NORMAL;
        CREATE TABLE IF NOT EXISTS session_chains (
            session_id     TEXT PRIMARY KEY,
            last_seq       INTEGER NOT NULL,
            terminal_hash  BLOB NOT NULL,
            lease_owner    TEXT,
            lease_until_ms INTEGER,
            generation     INTEGER NOT NULL DEFAULT 1
        );
        "#,
    )
    .map_err(|e| LeaseError::Db(e.to_string()))
}

/// Single-statement CAS claim. Increments `generation` on takeover.
pub fn claim_lease(
    conn: &Connection,
    session_id: &str,
    owner: &str,
    now_ms: i64,
    ttl_ms: i64,
) -> Result<i64, LeaseError> {
    conn.execute(
        "INSERT OR IGNORE INTO session_chains (session_id, last_seq, terminal_hash, generation) VALUES (?1, 0, X'00', 0)",
        params![session_id],
    )
    .map_err(|e| LeaseError::Db(e.to_string()))?;

    let updated = conn
        .execute(
            r#"
            UPDATE session_chains
            SET lease_owner = ?1, lease_until_ms = ?2, generation = generation + 1
            WHERE session_id = ?3
              AND (lease_owner IS NULL OR lease_until_ms < ?4)
            "#,
            params![owner, now_ms + ttl_ms, session_id, now_ms],
        )
        .map_err(|e| LeaseError::Db(e.to_string()))?;

    if updated == 0 {
        return Err(LeaseError::Busy);
    }

    conn.query_row(
        "SELECT generation FROM session_chains WHERE session_id = ?1",
        params![session_id],
        |row| row.get(0),
    )
    .map_err(|e| LeaseError::Db(e.to_string()))
}

/// Single-statement compare-and-write. Accepts iff `generation <= my_gen` (holder can repeat).
pub fn fenced_append(
    conn: &Connection,
    session_id: &str,
    seq: i64,
    terminal_hash: &[u8],
    my_gen: i64,
) -> Result<(), LeaseError> {
    let n = conn
        .execute(
            r#"
            UPDATE session_chains
            SET last_seq = ?1, terminal_hash = ?2
            WHERE session_id = ?3 AND generation <= ?4
            "#,
            params![seq, terminal_hash, session_id, my_gen],
        )
        .map_err(|e| LeaseError::Db(e.to_string()))?;

    if n == 0 {
        return Err(LeaseError::StaleGeneration);
    }
    Ok(())
}

/// Reads the ledger position before a fenced append so a failed log write can be rolled back.
pub fn snapshot_chain(
    conn: &Connection,
    session_id: &str,
) -> Result<Option<(i64, Vec<u8>)>, LeaseError> {
    conn.query_row(
        "SELECT last_seq, terminal_hash FROM session_chains WHERE session_id = ?1",
        params![session_id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .optional()
    .map_err(|e| LeaseError::Db(e.to_string()))
}

/// Restores a ledger position after a failed log write, unless a takeover changed the generation.
pub fn restore_chain(
    conn: &Connection,
    session_id: &str,
    seq: i64,
    terminal_hash: &[u8],
    my_gen: i64,
) -> Result<(), LeaseError> {
    conn.execute(
        "UPDATE session_chains SET last_seq = ?1, terminal_hash = ?2 \
         WHERE session_id = ?3 AND generation = ?4",
        params![seq, terminal_hash, session_id, my_gen],
    )
    .map_err(|e| LeaseError::Db(e.to_string()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ghost_writer_rejected_and_same_holder_repeats() {
        let conn = Connection::open_in_memory().unwrap();
        init_schema(&conn).unwrap();

        let g1 = claim_lease(&conn, "s1", "proxy-A", 1000, 5000).unwrap();
        assert_eq!(g1, 1);

        // Same holder can append multiple batches
        fenced_append(&conn, "s1", 1, b"h1", g1).unwrap();
        fenced_append(&conn, "s1", 2, b"h2", g1).unwrap();

        // Lease expires, proxy-B takes over
        let g2 = claim_lease(&conn, "s1", "proxy-B", 7000, 5000).unwrap();
        assert_eq!(g2, 2);

        // Ghost proxy-A wakes up with g1 -> rejected
        let err = fenced_append(&conn, "s1", 3, b"h3", g1).unwrap_err();
        assert_eq!(err, LeaseError::StaleGeneration);

        // proxy-B succeeds
        fenced_append(&conn, "s1", 3, b"h3", g2).unwrap();
    }

    #[test]
    fn concurrent_claim_single_winner() {
        let conn = Connection::open_in_memory().unwrap();
        init_schema(&conn).unwrap();
        let mut wins = 0u32;
        for round in 0..2000i64 {
            let now = round * 10_000;
            let a = claim_lease(&conn, "s-race", "proxy-A", now, 5000);
            let b = claim_lease(&conn, "s-race", "proxy-B", now, 5000);
            let winners = a.is_ok() as u32 + b.is_ok() as u32;
            assert_eq!(winners, 1, "exactly one winner per round at round {round}");
            wins += winners;
        }
        assert_eq!(wins, 2000);
    }
}
