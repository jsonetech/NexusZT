//! SQLite fundamental document corpus with SHA-256 deduplication (`R-16`).

use std::fmt::Write;
use std::path::Path;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// One fundamental news/macro document in [`CorpusStore`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CorpusDoc {
    /// SHA-256 content hash.
    pub doc_hash: String,
    /// Source identifier (must be whitelisted when strict mode is enabled).
    pub source: String,
    /// Headline / title.
    pub title: String,
    /// Full or normalized body.
    pub body: String,
    /// Source URL (`R-16`).
    pub url: String,
    /// Publication or ingestion timestamp (Unix seconds).
    pub published_at: i64,
}

/// Result of attempting to ingest a document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IngestOutcome {
    /// Content SHA-256 hash.
    pub doc_hash: String,
    /// `true` if newly inserted; `false` if deduplicated.
    pub inserted: bool,
}

/// Thread-safe SQLite store for fundamental documents.
#[derive(Debug)]
pub struct CorpusStore {
    conn: Mutex<Connection>,
}

fn sha256_hex(text: &str) -> String {
    let mut h = Sha256::new();
    h.update(text.trim().to_ascii_lowercase().as_bytes());
    let digest = h.finalize();
    let mut out = String::with_capacity(digest.len() * 2);
    for b in digest {
        let _ = write!(out, "{b:02x}");
    }
    out
}

fn now_secs() -> i64 {
    i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs()),
    )
    .unwrap_or(0)
}

impl CorpusStore {
    /// Open (or create) a file-backed corpus store.
    ///
    /// # Errors
    ///
    /// Returns [`rusqlite::Error`] if SQLite fails to open or migrate.
    pub fn open(path: &Path) -> Result<Self, rusqlite::Error> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                let _ = std::fs::create_dir_all(parent);
            }
        }
        Self::init(Connection::open(path)?)
    }

    /// Open an in-memory corpus store for tests.
    ///
    /// # Errors
    ///
    /// Returns [`rusqlite::Error`] on SQLite failure.
    pub fn open_in_memory() -> Result<Self, rusqlite::Error> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> Result<Self, rusqlite::Error> {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS corpus_docs (
                doc_hash TEXT PRIMARY KEY,
                source TEXT NOT NULL,
                title TEXT NOT NULL,
                body TEXT NOT NULL,
                url TEXT NOT NULL,
                published_at INTEGER NOT NULL
            );",
        )?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    /// Ingest a document, deduplicating by normalized `(title + body)` SHA-256.
    ///
    /// # Errors
    ///
    /// Returns [`rusqlite::Error`] on SQLite failure.
    pub fn ingest(
        &self,
        source: &str,
        title: &str,
        body: &str,
        url: &str,
    ) -> Result<IngestOutcome, rusqlite::Error> {
        let doc_hash = sha256_hex(&format!("{}\n{}", title.trim(), body.trim()));
        let guard = self
            .conn
            .lock()
            .map_err(|_| rusqlite::Error::InvalidQuery)?;
        let changed = guard.execute(
            "INSERT OR IGNORE INTO corpus_docs (doc_hash, source, title, body, url, published_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![doc_hash, source, title, body, url, now_secs()],
        )?;
        Ok(IngestOutcome {
            doc_hash,
            inserted: changed > 0,
        })
    }

    /// Search stored documents by case-insensitive keyword substring.
    #[must_use]
    pub fn search(&self, query: &str, limit: usize) -> Vec<CorpusDoc> {
        let Ok(guard) = self.conn.lock() else {
            return Vec::new();
        };
        let pattern = format!("%{}%", query.trim());
        let Ok(mut stmt) = guard.prepare(
            "SELECT doc_hash, source, title, body, url, published_at
             FROM corpus_docs
             WHERE title LIKE ?1 OR body LIKE ?1
             ORDER BY published_at DESC
             LIMIT ?2",
        ) else {
            return Vec::new();
        };
        let rows = stmt
            .query_map(params![pattern, i64::try_from(limit).unwrap_or(20)], |r| {
                Ok(CorpusDoc {
                    doc_hash: r.get(0)?,
                    source: r.get(1)?,
                    title: r.get(2)?,
                    body: r.get(3)?,
                    url: r.get(4)?,
                    published_at: r.get(5)?,
                })
            })
            .ok();
        rows.map(|iter| iter.flatten().collect())
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deduplicates_identical_fundamental_documents() {
        let store = CorpusStore::open_in_memory().expect("open");
        let first = store
            .ingest(
                "fed",
                "FOMC Statement",
                "Rates held steady",
                "https://federalreserve.gov",
            )
            .expect("ingest 1");
        let dup = store
            .ingest(
                "fed",
                "FOMC Statement",
                "  rates held steady ",
                "https://federalreserve.gov",
            )
            .expect("ingest 2");
        assert!(first.inserted);
        assert!(!dup.inserted);
        assert_eq!(store.search("FOMC", 10).len(), 1);
    }
}
