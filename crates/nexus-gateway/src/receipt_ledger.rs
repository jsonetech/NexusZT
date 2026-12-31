//! One serialized writer for the ACP receipt log.
//!
//! Sealing is a read-modify-write sequence: read the chain head, build and sign
//! the next receipt from it, append. Without a lock two writers read the same
//! head and the second line breaks the chain (H3). This module makes the whole
//! sequence atomic:
//!
//! - **Threads:** one [`Mutex`] per log path, held across the sequence.
//! - **Processes:** a SQLite sidecar ledger (`<log>.seals.sqlite3`) whose
//!   `BEGIN IMMEDIATE` transaction is held across the sequence, the same
//!   mechanism the proxy lease ledger uses (`nexus-acp-nexus::lease`).
//!
//! The ledger adds three guarantees on top of the mutual exclusion:
//!
//! - **No duplicated sequence.** `PRIMARY KEY (log_id, session_id, seq)` is the
//!   log-path-keyed form of the blueprint's `UNIQUE(log_id, seq)`: a session is
//!   a chain, and the database itself refuses a second row for the same
//!   position even if a bug asks for it.
//! - **Head in memory.** The last `(seq, hash)` per session is recovered once
//!   from [`nexus_acp::ReceiptStore::recover_chains`] at startup and mirrored in
//!   memory, so a seal no longer reads the whole log (H13). The ledger row stays
//!   authoritative across processes; the in-memory copy is refreshed from it.
//! - **Idempotency.** An optional key is stored with the response of the seal
//!   that produced it: the same key with the same request returns the original
//!   response instead of appending a duplicate.
//!
//! The JSONL log stays canonical: the ledger is a sidecar that can always be
//! rebuilt from it (on startup the head is reconciled against
//! `recover_chains`, which is the source of truth). Rebuilding loses the
//! idempotency history and any row whose append never committed, so a retry
//! after that crash window can seal the same logical record twice; the
//! sequence itself is never reused.

use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Duration;

use nexus_acp::{ReceiptStore, SignedReceipt, GENESIS_PREV_HASH};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde_json::Value;

use crate::routes::receipts::AppendError;

/// How long a process waits for another process to finish its seal before
/// giving up with a busy error.
const LEDGER_BUSY_TIMEOUT: Duration = Duration::from_secs(60);

/// Per-log writer registry: every path gets exactly one [`Ledger`] per
/// process, so the in-process mutex and the SQLite connection are shared by
/// every thread that seals into that log.
type Registry = Mutex<HashMap<PathBuf, Arc<Mutex<Ledger>>>>;

fn registry() -> &'static Registry {
    static REGISTRY: OnceLock<Registry> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(HashMap::new()))
}

fn lock_unpoisoned<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What a seal needs to know about the chain position it is about to occupy.
pub(crate) struct SealPosition<'a> {
    /// Sequence number of the new receipt in its session chain.
    pub seq: u64,
    /// `payload_sha256` of the previous receipt (or [`GENESIS_PREV_HASH`]).
    pub prev_hash: &'a str,
    /// Receipt lines already in the log; the new receipt's leaf index.
    pub line_count: u64,
}

/// Result of one serialized seal.
pub(crate) struct SealOutcome {
    /// Public response of the seal (the stored one on an idempotent replay).
    pub response: Value,
    /// `true` when the idempotency key matched an earlier seal and nothing was
    /// appended.
    pub replayed: bool,
}

/// In-memory mirror of one chain's ledger row.
#[derive(Clone)]
struct Head {
    next_seq: u64,
    terminal_hash: String,
    line_count: u64,
}

/// One per log path per process: the SQLite connection, the writer mutex's
/// protected state (the mutex itself lives in the registry), and the head
/// mirror recovered at startup.
struct Ledger {
    conn: Connection,
    log_path: PathBuf,
    log_id: String,
    heads: HashMap<String, Head>,
}

impl Ledger {
    /// Opens (creating if needed) the sidecar ledger of `log_path`. The chain
    /// head is not read here: [`Self::initialize`] does that lazily, under the
    /// cross-process lock, the first time a session is sealed.
    fn open(log_path: &Path) -> Result<Self, AppendError> {
        if let Some(parent) = log_path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|err| {
                    AppendError::Ledger(format!("cannot create the receipt log directory: {err}"))
                })?;
            }
        }
        let canonical = canonical_log_path(log_path);
        let db_path = ledger_path(&canonical);
        let conn = Connection::open(&db_path).map_err(|err| {
            AppendError::Ledger(format!(
                "cannot open the seal ledger {}: {err}",
                db_path.display()
            ))
        })?;
        conn.busy_timeout(LEDGER_BUSY_TIMEOUT)
            .map_err(ledger_error)?;
        // WAL + NORMAL mirrors the lease ledger: the JSONL is the durable,
        // canonical record, and the ledger is rebuilt from it after a crash.
        conn.execute_batch(
            r#"
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            CREATE TABLE IF NOT EXISTS seal_head (
                log_id        TEXT NOT NULL,
                session_id    TEXT NOT NULL,
                next_seq      INTEGER NOT NULL,
                terminal_hash TEXT NOT NULL,
                line_count    INTEGER NOT NULL,
                PRIMARY KEY (log_id, session_id)
            );
            CREATE TABLE IF NOT EXISTS seals (
                log_id          TEXT NOT NULL,
                session_id      TEXT NOT NULL,
                seq             INTEGER NOT NULL,
                receipt_id      TEXT NOT NULL,
                request_hash    TEXT NOT NULL,
                idempotency_key TEXT,
                response        TEXT NOT NULL,
                sealed_at_ms    INTEGER NOT NULL,
                PRIMARY KEY (log_id, session_id, seq)
            );
            CREATE UNIQUE INDEX IF NOT EXISTS seals_idempotency
                ON seals (log_id, session_id, idempotency_key)
                WHERE idempotency_key IS NOT NULL;
            "#,
        )
        .map_err(ledger_error)?;
        Ok(Self {
            conn,
            log_path: canonical.clone(),
            log_id: canonical.to_string_lossy().into_owned(),
            heads: HashMap::new(),
        })
    }

    /// Recovers the chain from the canonical log once and reconciles the
    /// ledger with it. Runs inside `BEGIN IMMEDIATE`, so no other ledger
    /// writer can append while the log is being read.
    fn initialize(&mut self, session: &str) -> Result<(), AppendError> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(ledger_error)?;

        // The JSONL is the source of truth: recover it instead of trusting
        // the ledger.
        let recovery = ReceiptStore::new(&self.log_path)
            .recover_chains()
            .map_err(|err| AppendError::Chain(err.to_string()))?;
        let (next_seq, terminal_hash) = recovery
            .chains
            .get(session)
            .cloned()
            .unwrap_or_else(|| (0, GENESIS_PREV_HASH.to_owned()));
        let scanned = scan_log(&self.log_path, session)
            .map_err(|err| AppendError::Ledger(format!("cannot scan the receipt log: {err}")))?;

        let stored: Option<(i64, String, i64)> = tx
            .query_row(
                "SELECT next_seq, terminal_hash, line_count FROM seal_head \
                 WHERE log_id = ?1 AND session_id = ?2",
                params![self.log_id, session],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()
            .map_err(ledger_error)?;
        if let Some((stored_seq, stored_hash, _)) = stored {
            let stored_seq = u64::try_from(stored_seq).map_err(|_| {
                AppendError::Chain("the seal ledger holds a negative sequence".to_owned())
            })?;
            if stored_seq > next_seq {
                return Err(AppendError::Chain(format!(
                    "the seal ledger is ahead of the receipt log ({stored_seq} > {next_seq}); \
                     refusing to reuse a sequence"
                )));
            }
            if stored_seq == next_seq && stored_hash != terminal_hash {
                return Err(AppendError::Chain(
                    "the seal ledger and the receipt log disagree on the chain head; \
                     refusing to append"
                        .to_owned(),
                ));
            }
        }

        // Backfill every receipt of this session so the unique sequence key
        // covers the chain sealed before this ledger existed. The stored
        // response is a placeholder: these rows carry no idempotency key, so
        // they can never be replayed.
        for (seq, receipt_id) in &scanned.receipts {
            tx.execute(
                "INSERT OR IGNORE INTO seals \
                 (log_id, session_id, seq, receipt_id, request_hash, idempotency_key, response, sealed_at_ms) \
                 VALUES (?1, ?2, ?3, ?4, '', NULL, '{}', 0)",
                params![self.log_id, session, to_i64(*seq)?, receipt_id],
            )
            .map_err(ledger_error)?;
        }

        tx.execute(
            "INSERT INTO seal_head (log_id, session_id, next_seq, terminal_hash, line_count) \
             VALUES (?1, ?2, ?3, ?4, ?5) \
             ON CONFLICT(log_id, session_id) DO UPDATE SET \
                 next_seq = excluded.next_seq, \
                 terminal_hash = excluded.terminal_hash, \
                 line_count = excluded.line_count",
            params![
                self.log_id,
                session,
                to_i64(next_seq)?,
                terminal_hash,
                to_i64(scanned.lines)?
            ],
        )
        .map_err(ledger_error)?;
        tx.commit().map_err(ledger_error)?;

        self.heads.insert(
            session.to_owned(),
            Head {
                next_seq,
                terminal_hash,
                line_count: scanned.lines,
            },
        );
        Ok(())
    }

    /// Runs one seal as the only writer of the log: idempotency lookup, head
    /// read, reservation, durable append and head update all happen inside one
    /// `BEGIN IMMEDIATE` transaction.
    fn seal<F>(
        &mut self,
        session: &str,
        idempotency_key: Option<&str>,
        request_hash: &str,
        build: F,
    ) -> Result<SealOutcome, AppendError>
    where
        F: FnOnce(&SealPosition<'_>) -> Result<(SignedReceipt, Value), AppendError>,
    {
        if !self.heads.contains_key(session) {
            self.initialize(session)?;
        }
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(ledger_error)?;

        if let Some(key) = idempotency_key {
            let stored: Option<(String, String)> = tx
                .query_row(
                    "SELECT request_hash, response FROM seals \
                     WHERE log_id = ?1 AND session_id = ?2 AND idempotency_key = ?3",
                    params![self.log_id, session, key],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()
                .map_err(ledger_error)?;
            if let Some((stored_hash, response)) = stored {
                if stored_hash != request_hash {
                    return Err(AppendError::IdempotencyConflict);
                }
                let response = serde_json::from_str(&response).map_err(|err| {
                    AppendError::Ledger(format!(
                        "the stored idempotent response is not valid JSON: {err}"
                    ))
                })?;
                tracing::Span::current().record("replayed", true);
                return Ok(SealOutcome {
                    response,
                    replayed: true,
                });
            }
        }

        // The ledger row is authoritative across processes; the in-memory
        // head is refreshed from it on every seal.
        let (next_seq, terminal_hash, line_count): (i64, String, i64) = tx
            .query_row(
                "SELECT next_seq, terminal_hash, line_count FROM seal_head \
                 WHERE log_id = ?1 AND session_id = ?2",
                params![self.log_id, session],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()
            .map_err(ledger_error)?
            .ok_or_else(|| {
                AppendError::Chain(
                    "the seal ledger head is missing after initialization".to_owned(),
                )
            })?;
        let head = Head {
            next_seq: u64::try_from(next_seq).map_err(|_| {
                AppendError::Chain("the seal ledger holds a negative sequence".into())
            })?,
            terminal_hash,
            line_count: u64::try_from(line_count).map_err(|_| {
                AppendError::Chain("the seal ledger holds a negative line count".into())
            })?,
        };
        self.heads.insert(session.to_owned(), head.clone());

        // Fail closed before appending if any complete line in the log is corrupt
        // (same rule as bundle export: only an incomplete final line is a torn tail).
        let scanned =
            scan_log(&self.log_path, session).map_err(|err| AppendError::Chain(err.to_string()))?;

        let position = SealPosition {
            seq: head.next_seq,
            prev_hash: &head.terminal_hash,
            line_count: scanned.lines,
        };
        let (signed, response) = build(&position)?;
        let receipt_id = signed.payload_sha256.clone();
        let current = tracing::Span::current();
        current.record("receipt_id", tracing::field::display(&receipt_id));
        current.record("seq", head.next_seq);
        current.record("replayed", false);
        let response_json = serde_json::to_string(&response).map_err(|err| {
            AppendError::Ledger(format!("cannot serialize the seal response: {err}"))
        })?;

        // Reserve the sequence before the durable append: a duplicate is
        // refused by the database before it can reach the log.
        tx.execute(
            "INSERT INTO seals \
             (log_id, session_id, seq, receipt_id, request_hash, idempotency_key, response, sealed_at_ms) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                self.log_id,
                session,
                to_i64(head.next_seq)?,
                receipt_id,
                request_hash,
                idempotency_key,
                response_json,
                now_ms()
            ],
        )
        .map_err(|err| match constraint_violation(&err) {
            Some(detail) => AppendError::DuplicateSequence {
                seq: head.next_seq,
                detail,
            },
            None => ledger_error(err),
        })?;

        // The canonical write. If it fails the transaction rolls the
        // reservation back, so the sequence is free again.
        ReceiptStore::new(&self.log_path)
            .append(&signed)
            .map_err(|err| AppendError::Append(err.to_string()))?;

        tx.execute(
            "UPDATE seal_head SET next_seq = ?1, terminal_hash = ?2, line_count = ?3 \
             WHERE log_id = ?4 AND session_id = ?5",
            params![
                to_i64(head.next_seq + 1)?,
                receipt_id,
                to_i64(head.line_count + 1)?,
                self.log_id,
                session
            ],
        )
        .map_err(ledger_error)?;

        if let Err(err) = tx.commit() {
            // The line may be on disk while the ledger did not commit: drop the
            // mirror so the next seal re-reads the log before choosing a seq.
            self.heads.remove(session);
            return Err(ledger_error(err));
        }
        self.heads.insert(
            session.to_owned(),
            Head {
                next_seq: head.next_seq + 1,
                terminal_hash: receipt_id,
                line_count: head.line_count + 1,
            },
        );
        Ok(SealOutcome {
            response,
            replayed: false,
        })
    }
}

/// Serializes one seal into the log at `log_path` across threads and
/// processes, and records it in the ledger.
///
/// `build` receives the chain position reserved for this seal and returns the
/// signed receipt plus its public response; it must not append to the log
/// itself. `request_hash` identifies the logical request behind
/// `idempotency_key`, so a replay with the same key and the same request
/// returns the stored response while a different request under the same key is
/// refused ([`AppendError::IdempotencyConflict`]).
#[tracing::instrument(
    name = "receipt.seal_serialized",
    skip_all,
    fields(
        session = %session,
        idempotent = idempotency_key.is_some(),
        receipt_id = tracing::field::Empty,
        seq = tracing::field::Empty,
        replayed = tracing::field::Empty,
    )
)]
pub(crate) fn seal_serialized<F>(
    log_path: &Path,
    session: &str,
    idempotency_key: Option<&str>,
    request_hash: &str,
    build: F,
) -> Result<SealOutcome, AppendError>
where
    F: FnOnce(&SealPosition<'_>) -> Result<(SignedReceipt, Value), AppendError>,
{
    let ledger = ledger_for(log_path)?;
    let mut ledger = lock_unpoisoned(&ledger);
    ledger.seal(session, idempotency_key, request_hash, build)
}

fn ledger_for(log_path: &Path) -> Result<Arc<Mutex<Ledger>>, AppendError> {
    let mut registry = lock_unpoisoned(registry());
    // Key by the canonical path: two spellings of the same log are one log,
    // and one process must hold one writer connection per log. Independent
    // connections to one SQLite database do not add parallelism; they only
    // convoy on the busy handler (measured BEGIN IMMEDIATE waits of 7-24 s
    // between two connections while each held the write lock for 200-400 ms).
    // BEGIN IMMEDIATE stays for the cross-process case, which no in-process
    // mutex can cover.
    let key = canonical_log_path(log_path);
    if let Some(ledger) = registry.get(&key) {
        return Ok(Arc::clone(ledger));
    }
    let ledger = Arc::new(Mutex::new(Ledger::open(log_path)?));
    // `open` created the parent directory, so the path canonicalizes now even
    // when it did not before: every later spelling finds this entry.
    registry.insert(canonical_log_path(log_path), Arc::clone(&ledger));
    Ok(ledger)
}

/// The sidecar ledger of one log: `<log>.seals.sqlite3`, next to the lease
/// ledger (`<log>.leases.sqlite3`) of the proxy.
fn ledger_path(log_path: &Path) -> PathBuf {
    let mut path = log_path.as_os_str().to_owned();
    path.push(".seals.sqlite3");
    PathBuf::from(path)
}

/// Absolute log path with a canonical parent, so two processes given
/// different spellings of the same log agree on one ledger and one `log_id`.
fn canonical_log_path(log_path: &Path) -> PathBuf {
    if let (Some(parent), Some(name)) = (log_path.parent(), log_path.file_name()) {
        if !parent.as_os_str().is_empty() {
            if let Ok(parent) = fs::canonicalize(parent) {
                return parent.join(name);
            }
        }
    }
    std::path::absolute(log_path).unwrap_or_else(|_| log_path.to_path_buf())
}

/// One pass over the log: the number of non-blank lines (the tree size the
/// response reports) and the `(seq, receipt hash)` of every receipt of
/// `session`.
struct ScannedLog {
    lines: u64,
    receipts: Vec<(u64, String)>,
}

/// Reads the log strictly with the same torn-tail rule as bundle export:
/// only an incomplete final line (no trailing `\n`) is ignored. Any complete
/// non-blank line that fails UTF-8 or `SignedReceipt` parsing returns an error
/// naming the offending 1-based line number.
fn scan_log(log_path: &Path, session: &str) -> std::io::Result<ScannedLog> {
    let mut scanned = ScannedLog {
        lines: 0,
        receipts: Vec::new(),
    };
    let file = match fs::File::open(log_path) {
        Ok(file) => file,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(scanned),
        Err(err) => return Err(err),
    };
    let mut reader = BufReader::new(file);
    let mut raw = Vec::new();
    let mut line_no = 0u64;
    loop {
        raw.clear();
        if reader.read_until(b'\n', &mut raw)? == 0 || nexus_acp::receipt::is_torn_tail(&raw) {
            return Ok(scanned);
        }
        line_no += 1;
        let text = std::str::from_utf8(&raw).map_err(|err| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("corrupt receipt at line {line_no}: invalid UTF-8: {err}"),
            )
        })?;
        let text = text.trim();
        if text.is_empty() {
            continue;
        }
        let signed = serde_json::from_str::<SignedReceipt>(text).map_err(|err| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("corrupt receipt at line {line_no}: {err}"),
            )
        })?;
        scanned.lines += 1;
        if signed.receipt["sessionId"].as_str() != Some(session) {
            continue;
        }
        if let Some(seq) = signed.receipt["seq"].as_u64() {
            scanned.receipts.push((seq, signed.payload_sha256));
        }
    }
}

fn to_i64(value: u64) -> Result<i64, AppendError> {
    i64::try_from(value)
        .map_err(|_| AppendError::Ledger(format!("{value} does not fit in SQLite INTEGER")))
}

use crate::authn::sessions::now_ms;

fn ledger_error(err: rusqlite::Error) -> AppendError {
    AppendError::Ledger(err.to_string())
}

/// Describes a uniqueness refusal (primary key or unique index) for the error
/// the caller sees; `None` for any other SQLite failure.
fn constraint_violation(err: &rusqlite::Error) -> Option<String> {
    match err {
        rusqlite::Error::SqliteFailure(failure, message)
            if failure.code == rusqlite::ErrorCode::ConstraintViolation =>
        {
            Some(message.clone().unwrap_or_else(|| failure.to_string()))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use nexus_acp::{
        build_v1_2, sign_with_spi, DecidedBy, Decision, ReceiptBuildInput, ReceiptKind,
        ReceiptSigner as _, ReceiptV12BuildInput, TurnCounters, Verdict,
    };
    use nexus_acp_nexus::{signing_key, CryptoReceiptSigner};
    use serde_json::json;
    use tempfile::tempdir;

    use super::*;
    use crate::routes::receipts::ATTESTATION_SESSION;

    fn log_lines(log_path: &Path) -> u64 {
        fs::read_to_string(log_path)
            .map(|text| text.lines().filter(|line| !line.trim().is_empty()).count() as u64)
            .unwrap_or(0)
    }

    /// Builds and seals one valid attestation receipt through `ledger`,
    /// mirroring what `append_attestation` does.
    fn seal_valid(ledger: &Mutex<Ledger>, state_dir: &Path) -> Result<Value, AppendError> {
        let signer = signing_key::load_or_create_signer(state_dir)
            .map(CryptoReceiptSigner::new)
            .map_err(|err| AppendError::Signer(err.to_string()))?;
        let mut ledger = lock_unpoisoned(ledger);
        let outcome = ledger.seal(ATTESTATION_SESSION, None, "", |position| {
            let ts = "2026-12-22T00:00:00Z";
            let kid = signer.kid();
            let params = json!({
                "sessionId": ATTESTATION_SESSION,
                "toolCall": { "toolCallId": format!("t-{}", position.seq), "kind": "attestation" },
            });
            let verdict = Verdict {
                decision: Decision::Allow,
                option_id: None,
                rule_id: "V0.test",
            };
            let receipt = build_v1_2(&ReceiptV12BuildInput {
                base: ReceiptBuildInput {
                    params: &params,
                    verdict: &verdict,
                    policy_hash: "test",
                    counters: &TurnCounters::default(),
                    ts,
                    kid: &kid,
                    seq: position.seq,
                    prev_hash: position.prev_hash,
                    decided_by: DecidedBy::Protocol,
                    final_outcome: json!({ "attestation": { "seq": position.seq }, "kindCode": 6 }),
                    breaker_open: false,
                    redaction: "hash-only",
                },
                kind: ReceiptKind::VerifiedCook,
                decision_ref: None,
                posture_ref: None,
                gap: None,
            });
            let signed = sign_with_spi(&signer, receipt)
                .map_err(|err| AppendError::Append(err.to_string()))?;
            Ok((signed, json!({ "seq": position.seq })))
        })?;
        Ok(outcome.response)
    }

    fn seal_in(
        ledger: &Mutex<Ledger>,
        state_dir: &Path,
        session: &str,
    ) -> Result<Value, AppendError> {
        let signer = signing_key::load_or_create_signer(state_dir)
            .map(CryptoReceiptSigner::new)
            .map_err(|err| AppendError::Signer(err.to_string()))?;
        let mut ledger = lock_unpoisoned(ledger);
        let outcome = ledger.seal(session, None, "", |position| {
            let ts = "2026-12-22T00:00:00Z";
            let kid = signer.kid();
            let params = json!({
                "sessionId": session,
                "toolCall": { "toolCallId": format!("t-{}", position.seq), "kind": "attestation" },
            });
            let verdict = Verdict {
                decision: Decision::Allow,
                option_id: None,
                rule_id: "V0.test",
            };
            let receipt = build_v1_2(&ReceiptV12BuildInput {
                base: ReceiptBuildInput {
                    params: &params,
                    verdict: &verdict,
                    policy_hash: "test",
                    counters: &TurnCounters::default(),
                    ts,
                    kid: &kid,
                    seq: position.seq,
                    prev_hash: position.prev_hash,
                    decided_by: DecidedBy::Protocol,
                    final_outcome: json!({ "attestation": { "seq": position.seq }, "kindCode": 6 }),
                    breaker_open: false,
                    redaction: "hash-only",
                },
                kind: ReceiptKind::VerifiedCook,
                decision_ref: None,
                posture_ref: None,
                gap: None,
            });
            let signed = sign_with_spi(&signer, receipt)
                .map_err(|err| AppendError::Append(err.to_string()))?;
            Ok((signed, json!({ "leafIndex": position.line_count })))
        })?;
        Ok(outcome.response)
    }

    fn leaf(response: Value) -> u64 {
        response["leafIndex"].as_u64().unwrap()
    }

    fn append_raw(log: &Path, bytes: &[u8]) {
        use std::io::Write as _;
        let mut file = fs::OpenOptions::new().append(true).open(log).unwrap();
        file.write_all(bytes).unwrap();
    }

    #[test]
    fn leaf_index_counts_the_receipts_of_every_session() {
        let dir = tempdir().unwrap();
        let log = dir.path().join("acp-receipts.jsonl");
        let ledger = Mutex::new(Ledger::open(&log).unwrap());
        for (expected, session) in ["a", "b", "a", "b", "a"].into_iter().enumerate() {
            let got = leaf(seal_in(&ledger, dir.path(), session).unwrap());
            assert_eq!(got, expected as u64, "session {session}");
        }
    }

    #[test]
    fn a_corrupt_line_stops_sealing_and_writes_nothing() {
        for when in ["before startup", "while running"] {
            let dir = tempdir().unwrap();
            let log = dir.path().join("acp-receipts.jsonl");
            let first = Mutex::new(Ledger::open(&log).unwrap());
            seal_in(&first, dir.path(), "a").unwrap();
            append_raw(&log, b"{\"receipt\"\n");
            let before = fs::read(&log).unwrap();
            let restarted = Mutex::new(Ledger::open(&log).unwrap());
            let ledger = if when == "while running" {
                &first
            } else {
                &restarted
            };
            for session in ["a", "new"] {
                let err = seal_in(ledger, dir.path(), session)
                    .unwrap_err()
                    .to_string();
                assert!(err.contains("line 2"), "{when}: {err}");
            }
            assert_eq!(fs::read(&log).unwrap(), before, "{when}");
        }
    }

    #[test]
    fn an_interrupted_last_write_does_not_stop_sealing() {
        let dir = tempdir().unwrap();
        let log = dir.path().join("acp-receipts.jsonl");
        let ledger = Mutex::new(Ledger::open(&log).unwrap());
        seal_in(&ledger, dir.path(), "a").unwrap();
        append_raw(&log, b"{\"receipt\"");
        assert_eq!(leaf(seal_in(&ledger, dir.path(), "a").unwrap()), 1);
        assert_eq!(leaf(seal_in(&ledger, dir.path(), "a").unwrap()), 2);
    }

    #[test]
    fn two_separately_opened_stores_serialize_seals_without_a_duplicate() {
        let dir = tempdir().unwrap();
        let log = dir.path().join("acp-receipts.jsonl");
        let state_dir = dir.path().to_path_buf();
        // Two independent connections to the same ledger: the same SQLite
        // locking two processes exercise.
        let first = Mutex::new(Ledger::open(&log).unwrap());
        let second = Mutex::new(Ledger::open(&log).unwrap());
        let failures: usize = std::thread::scope(|scope| {
            let handles: Vec<_> = [&first, &second]
                .into_iter()
                .map(|ledger| {
                    let state_dir = state_dir.clone();
                    scope.spawn(move || {
                        (0..25)
                            .filter(|_| seal_valid(ledger, &state_dir).is_err())
                            .count()
                    })
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).sum()
        });
        assert_eq!(failures, 0, "a serialized store must never fail a seal");

        let recovery = ReceiptStore::new(&log)
            .recover_chains()
            .expect("chain recovers");
        let (next, _) = recovery.chains.get(ATTESTATION_SESSION).expect("chain");
        assert_eq!(*next, 50);
        assert_eq!(log_lines(&log), 50);
    }

    #[test]
    fn a_duplicated_sequence_is_refused_by_the_ledger() {
        let dir = tempdir().unwrap();
        let log = dir.path().join("acp-receipts.jsonl");
        let ledger = Mutex::new(Ledger::open(&log).unwrap());
        seal_valid(&ledger, dir.path()).expect("first seal");

        // Simulate a bug: the recorded head goes back to the sequence that was
        // already sealed.
        {
            let guard = lock_unpoisoned(&ledger);
            guard
                .conn
                .execute(
                    "UPDATE seal_head SET next_seq = 0, terminal_hash = ?1",
                    params![GENESIS_PREV_HASH],
                )
                .unwrap();
        }

        let err = seal_valid(&ledger, dir.path()).expect_err("a duplicate must be refused");
        assert!(
            matches!(err, AppendError::DuplicateSequence { seq: 0, .. }),
            "unexpected error: {err}"
        );
        assert_eq!(log_lines(&log), 1, "the duplicate never reached the log");
    }
}
