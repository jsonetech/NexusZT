//! SQLite-backed Exact (SHA-256) + Semantic (3-gram cosine) Response Cache.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use nexus_core::config::ResponseCacheConfig;
use rusqlite::{params, Connection};
use sha2::{Digest, Sha256};

/// Kind of cache hit returned by [`ResponseCache::lookup`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CacheHitKind {
    /// Exact SHA-256 match on `(model, normalized_prompt)`.
    Exact,
    /// Semantic trigram similarity match above threshold.
    Semantic,
}

impl CacheHitKind {
    /// Header label (`HIT-EXACT` or `HIT-SEMANTIC`).
    #[must_use]
    pub const fn as_header(&self) -> &'static str {
        match self {
            Self::Exact => "HIT-EXACT",
            Self::Semantic => "HIT-SEMANTIC",
        }
    }
}

/// Cached completion entry returned on hit.
#[derive(Debug, Clone)]
pub struct CacheHit {
    /// Whether this was an exact or semantic hit.
    pub kind: CacheHitKind,
    /// Cached assistant reply.
    pub reply: String,
    /// Model that produced the cached reply.
    pub model: String,
}

/// Thread-safe SQLite response cache.
#[derive(Debug)]
pub struct ResponseCache {
    conn: Mutex<Connection>,
    ttl_secs: u64,
    semantic_threshold: f64,
    max_entries: usize,
}

fn now_unix_secs() -> i64 {
    i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs()),
    )
    .unwrap_or(0)
}

fn normalize_prompt(prompt: &str) -> String {
    prompt
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase()
}

fn sha256_key(model: &str, norm_prompt: &str) -> String {
    use std::fmt::Write;
    let mut hasher = Sha256::new();
    hasher.update(model.as_bytes());
    hasher.update(b"\0");
    hasher.update(norm_prompt.as_bytes());
    let digest = hasher.finalize();
    let mut out = String::with_capacity(digest.len() * 2);
    for b in digest {
        let _ = write!(out, "{b:02x}");
    }
    out
}

fn trigram_counts(text: &str) -> HashMap<[u8; 3], f64> {
    let bytes = text.as_bytes();
    let mut map = HashMap::new();
    if bytes.len() < 3 {
        return map;
    }
    for win in bytes.windows(3) {
        let key = [win[0], win[1], win[2]];
        *map.entry(key).or_insert(0.0) += 1.0;
    }
    map
}

fn trigram_cosine(a: &str, b: &str) -> f64 {
    if a == b {
        return 1.0;
    }
    let va = trigram_counts(a);
    let vb = trigram_counts(b);
    if va.is_empty() || vb.is_empty() {
        return 0.0;
    }
    let mut dot = 0.0;
    let mut na = 0.0;
    let mut nb = 0.0;
    for (k, wa) in &va {
        na += wa * wa;
        if let Some(wb) = vb.get(k) {
            dot += wa * wb;
        }
    }
    for wb in vb.values() {
        nb += wb * wb;
    }
    if na == 0.0 || nb == 0.0 {
        return 0.0;
    }
    dot / (na.sqrt() * nb.sqrt())
}

impl ResponseCache {
    /// Open (or create) a file-backed response cache from `cfg`.
    ///
    /// # Errors
    ///
    /// Returns a [`rusqlite::Error`] if the database cannot be opened or migrated.
    pub fn open(cfg: &ResponseCacheConfig) -> Result<Self, rusqlite::Error> {
        if let Some(parent) = cfg.db_path.parent() {
            if !parent.as_os_str().is_empty() {
                let _ = std::fs::create_dir_all(parent);
            }
        }
        Self::open_path(&cfg.db_path, cfg)
    }

    /// Open a response cache at an explicit `path`.
    pub fn open_path(path: &Path, cfg: &ResponseCacheConfig) -> Result<Self, rusqlite::Error> {
        let conn = Connection::open(path)?;
        Self::init(conn, cfg)
    }

    /// Open an in-memory response cache for unit/integration tests.
    pub fn open_in_memory(cfg: &ResponseCacheConfig) -> Result<Self, rusqlite::Error> {
        let conn = Connection::open_in_memory()?;
        Self::init(conn, cfg)
    }

    fn init(conn: Connection, cfg: &ResponseCacheConfig) -> Result<Self, rusqlite::Error> {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS response_cache (
                prompt_hash TEXT PRIMARY KEY,
                model TEXT NOT NULL,
                prompt_norm TEXT NOT NULL,
                reply TEXT NOT NULL,
                created_at INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_response_cache_created ON response_cache(created_at);",
        )?;
        Ok(Self {
            conn: Mutex::new(conn),
            ttl_secs: cfg.ttl_secs,
            semantic_threshold: f64::from(cfg.semantic_threshold_pct.min(100)) / 100.0,
            max_entries: cfg.max_entries.max(1),
        })
    }

    /// Look up an exact or semantic match for `(model, prompt)` within TTL.
    #[must_use]
    pub fn lookup(&self, model: &str, prompt: &str) -> Option<CacheHit> {
        let norm = normalize_prompt(prompt);
        let key = sha256_key(model, &norm);
        let cutoff =
            now_unix_secs().saturating_sub(i64::try_from(self.ttl_secs).unwrap_or(i64::MAX));

        let guard = self.conn.lock().ok()?;
        let _ = guard.execute(
            "DELETE FROM response_cache WHERE created_at < ?1",
            params![cutoff],
        );

        if let Ok((reply, used_model)) = guard.query_row(
            "SELECT reply, model FROM response_cache WHERE prompt_hash = ?1 AND created_at >= ?2",
            params![key, cutoff],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
        ) {
            return Some(CacheHit {
                kind: CacheHitKind::Exact,
                reply,
                model: used_model,
            });
        }

        if self.semantic_threshold >= 1.0 || norm.len() < 8 {
            return None;
        }

        let mut stmt = guard
            .prepare(
                "SELECT prompt_norm, reply, model FROM response_cache
                 WHERE model = ?1 AND created_at >= ?2
                 ORDER BY created_at DESC LIMIT 200",
            )
            .ok()?;
        let rows = stmt
            .query_map(params![model, cutoff], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })
            .ok()?;

        let mut best: Option<(f64, String, String)> = None;
        for row in rows.flatten() {
            let sim = trigram_cosine(&norm, &row.0);
            if sim >= self.semantic_threshold && best.as_ref().is_none_or(|(b, _, _)| sim > *b) {
                best = Some((sim, row.1, row.2));
            }
        }

        best.map(|(_, reply, used_model)| CacheHit {
            kind: CacheHitKind::Semantic,
            reply,
            model: used_model,
        })
    }

    /// Store `(model, prompt, reply)` and trim entries beyond `max_entries`.
    pub fn insert(&self, model: &str, prompt: &str, reply: &str) {
        let norm = normalize_prompt(prompt);
        let key = sha256_key(model, &norm);
        let now = now_unix_secs();
        let Ok(guard) = self.conn.lock() else {
            return;
        };
        let _ = guard.execute(
            "INSERT OR REPLACE INTO response_cache (prompt_hash, model, prompt_norm, reply, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![key, model, norm, reply, now],
        );
        let _ = guard.execute(
            "DELETE FROM response_cache WHERE prompt_hash IN (
                SELECT prompt_hash FROM response_cache ORDER BY created_at DESC LIMIT -1 OFFSET ?1
            )",
            params![i64::try_from(self.max_entries).unwrap_or(2000)],
        );
    }

    /// Current number of cached entries.
    #[must_use]
    pub fn len(&self) -> usize {
        let Ok(guard) = self.conn.lock() else {
            return 0;
        };
        guard
            .query_row("SELECT COUNT(*) FROM response_cache", [], |r| {
                r.get::<_, i64>(0)
            })
            .ok()
            .and_then(|n| usize::try_from(n).ok())
            .unwrap_or(0)
    }

    /// Whether the cache is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_and_semantic_cache_hits_work() {
        let cfg = ResponseCacheConfig {
            enabled: true,
            ttl_secs: 3600,
            semantic_threshold_pct: 80,
            max_entries: 100,
            ..ResponseCacheConfig::default()
        };
        let cache = ResponseCache::open_in_memory(&cfg).expect("open");
        cache.insert(
            "claude-web",
            "Explain how Rust ownership and borrowing work in detail",
            "Rust uses ownership...",
        );

        let exact = cache
            .lookup(
                "claude-web",
                "  Explain how Rust ownership and borrowing work in detail ",
            )
            .expect("exact hit");
        assert_eq!(exact.kind, CacheHitKind::Exact);
        assert_eq!(exact.reply, "Rust uses ownership...");

        let semantic = cache
            .lookup(
                "claude-web",
                "Explain how Rust ownership and borrowing work in detail please",
            )
            .expect("semantic hit");
        assert_eq!(semantic.kind, CacheHitKind::Semantic);
        assert_eq!(semantic.reply, "Rust uses ownership...");
    }
}
