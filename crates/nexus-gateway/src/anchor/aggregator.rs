//! Anchor aggregation across replicas: one TSA token per unique checkpoint.
//!
//! Each replica keeps its own receipt log and chain, so each publishes its own
//! [`Checkpoint`]. The aggregator is the single process that talks to the TSA: it
//! deduplicates identical checkpoints, refuses a log that went backwards, rate-limits
//! the TSA, and records every published checkpoint in a shared append-only witness
//! store before returning the token.

use std::collections::BTreeMap;
use std::time::Duration;

use nexus_acp::encode_hex;
use nexus_acp::spi::{Anchor, AnchorError, AnchorReceipt, Checkpoint};
use serde::{Deserialize, Serialize};

/// A monotonic clock, injectable so rate limiting is deterministic in tests.
pub trait MonotonicClock {
    /// Time elapsed since the clock started.
    fn now(&self) -> Duration;
}

/// The process clock, backed by [`std::time::Instant`].
#[derive(Debug)]
pub struct StdClock(std::time::Instant);

impl StdClock {
    /// Starts the clock at the current instant.
    #[must_use]
    pub fn new() -> Self {
        Self(std::time::Instant::now())
    }
}

impl Default for StdClock {
    fn default() -> Self {
        Self::new()
    }
}

impl MonotonicClock for StdClock {
    fn now(&self) -> Duration {
        self.0.elapsed()
    }
}

/// One published checkpoint, as the witness keeps it.
///
/// `root` and `token` are lowercase hex so the record is plain JSON.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WitnessRecord {
    /// Identifies the replica's receipt log.
    pub log_id: String,
    /// Merkle tree size the checkpoint commits to.
    pub tree_size: u64,
    /// Lowercase hex of the checkpoint root.
    pub root: String,
    /// Lowercase hex of the anchor token.
    pub token: String,
}

/// Append-only shared store that keeps every published checkpoint.
///
/// A witness implementation must never lose a record: an operator holding the
/// same credentials must not be able to delete a published checkpoint.
pub trait Witness {
    /// Appends one record. Must fail (never silently drop) when it cannot persist.
    fn append(&mut self, record: &WitnessRecord) -> Result<(), WitnessError>;
}

/// Errors from a witness store.
#[derive(Debug, thiserror::Error)]
pub enum WitnessError {
    /// The underlying file could not be read or written.
    #[error("witness i/o failed: {0}")]
    Io(#[from] std::io::Error),
    /// A stored record is not valid JSON.
    #[error("witness record is not valid JSON: {0}")]
    Json(#[from] serde_json::Error),
    /// The durable append itself failed.
    #[error("witness append failed: {0}")]
    Append(String),
}

/// File-backed witness: one JSON line per record, appended durably.
#[derive(Debug)]
pub struct FileWitness {
    path: std::path::PathBuf,
}

impl FileWitness {
    /// Points the witness at `path` (created on first append).
    #[must_use]
    pub fn new(path: impl Into<std::path::PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Reads every record the witness holds, in append order.
    pub fn records(&self) -> Result<Vec<WitnessRecord>, WitnessError> {
        if !self.path.exists() {
            return Ok(Vec::new());
        }
        let text = std::fs::read_to_string(&self.path)?;
        text.lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| Ok(serde_json::from_str(line)?))
            .collect()
    }
}

impl Witness for FileWitness {
    fn append(&mut self, record: &WitnessRecord) -> Result<(), WitnessError> {
        let line = serde_json::to_string(record)?;
        nexus_acp::append_line_durably(&self.path, line.as_bytes())
            .map_err(|error| WitnessError::Append(error.to_string()))
    }
}

/// Errors from the aggregator.
#[derive(Debug, thiserror::Error)]
pub enum AggregatorError {
    /// The TSA/anchor side failed; nothing was recorded and nothing is cached.
    #[error("anchor failed: {0}")]
    Anchor(#[from] AnchorError),
    /// The witness failed; the token is withheld rather than returned unwitnessed.
    #[error("witness failed: {0}")]
    Witness(#[from] WitnessError),
    /// A tree size smaller than one already published for the same log.
    #[error("log {log_id} went backwards: tree_size {got} < {last} (truncation or fork)")]
    TruncatedLog {
        /// The log that regressed.
        log_id: String,
        /// The smaller size just received.
        got: u64,
        /// The largest size already published for that log.
        last: u64,
    },
    /// The TSA was called too recently.
    #[error("anchor rate limited: retry after {retry_after:?}")]
    RateLimited {
        /// Time left before the next call is allowed.
        retry_after: Duration,
    },
}

/// Aggregates several replicas' checkpoints onto one TSA and one witness.
///
/// Invariants:
/// - one `tree_size` per log only grows (a smaller one is a truncation or fork);
/// - `(log_id, tree_size, root)` is published at most once (retries cost no quota);
/// - a token is returned only after its record reached the witness;
/// - a failed anchor is never cached.
pub struct AnchorAggregator<A, W, C> {
    anchor: A,
    witness: W,
    clock: C,
    min_interval: Option<Duration>,
    last_anchor_call: Option<Duration>,
    published: BTreeMap<(String, u64, [u8; 32]), AnchorReceipt>,
    last_tree_size: BTreeMap<String, u64>,
}

impl<A: Anchor, W: Witness, C: MonotonicClock> AnchorAggregator<A, W, C> {
    /// Builds an aggregator over `anchor`, `witness` and `clock`.
    pub fn new(anchor: A, witness: W, clock: C) -> Self {
        Self {
            anchor,
            witness,
            clock,
            min_interval: None,
            last_anchor_call: None,
            published: BTreeMap::new(),
            last_tree_size: BTreeMap::new(),
        }
    }

    /// Enables rate limiting: at most one TSA call per `interval`.
    #[must_use]
    pub fn with_min_interval(mut self, interval: Duration) -> Self {
        self.min_interval = Some(interval);
        self
    }

    /// Publishes one checkpoint for `log_id` and returns its anchor token.
    ///
    /// Idempotent per `(log_id, tree_size, root)`: a retry of the same checkpoint
    /// returns the stored receipt without another TSA call. A `tree_size` smaller
    /// than one already published for the same log is refused: the log can only
    /// grow, so that is a truncation or a fork.
    pub fn publish(
        &mut self,
        log_id: &str,
        checkpoint: &Checkpoint,
    ) -> Result<AnchorReceipt, AggregatorError> {
        if let Some(&last) = self.last_tree_size.get(log_id) {
            if checkpoint.tree_size < last {
                return Err(AggregatorError::TruncatedLog {
                    log_id: log_id.to_owned(),
                    got: checkpoint.tree_size,
                    last,
                });
            }
        }
        let key = (log_id.to_owned(), checkpoint.tree_size, checkpoint.root);
        if let Some(receipt) = self.published.get(&key) {
            return Ok(receipt.clone());
        }
        if let (Some(interval), Some(last)) = (self.min_interval, self.last_anchor_call) {
            let elapsed = self.clock.now().saturating_sub(last);
            if elapsed < interval {
                return Err(AggregatorError::RateLimited {
                    retry_after: interval - elapsed,
                });
            }
        }
        self.last_anchor_call = Some(self.clock.now());
        let receipt = self.anchor.publish(checkpoint)?;
        self.witness.append(&WitnessRecord {
            log_id: log_id.to_owned(),
            tree_size: checkpoint.tree_size,
            root: encode_hex(&checkpoint.root),
            token: encode_hex(&receipt.token),
        })?;
        self.published.insert(key, receipt.clone());
        self.last_tree_size
            .insert(log_id.to_owned(), checkpoint.tree_size);
        Ok(receipt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;
    use std::sync::Mutex;

    struct CountingAnchor {
        calls: Mutex<Vec<Checkpoint>>,
        fail: bool,
    }

    impl CountingAnchor {
        fn new(fail: bool) -> Self {
            Self {
                calls: Mutex::new(Vec::new()),
                fail,
            }
        }

        fn calls(&self) -> usize {
            self.calls.lock().expect("anchor lock").len()
        }
    }

    impl Anchor for CountingAnchor {
        fn publish(&self, checkpoint: &Checkpoint) -> Result<AnchorReceipt, AnchorError> {
            self.calls.lock().expect("anchor lock").push(*checkpoint);
            if self.fail {
                return Err(AnchorError("tsa unreachable".to_owned()));
            }
            Ok(AnchorReceipt {
                checkpoint: *checkpoint,
                token: vec![0xab; 4],
            })
        }
    }

    #[derive(Default)]
    struct MemWitness(Vec<WitnessRecord>);

    impl Witness for MemWitness {
        fn append(&mut self, record: &WitnessRecord) -> Result<(), WitnessError> {
            self.0.push(record.clone());
            Ok(())
        }
    }

    #[derive(Clone, Default)]
    struct FakeClock(Rc<Cell<Duration>>);

    impl FakeClock {
        fn advance(&self, delta: Duration) {
            self.0.set(self.0.get() + delta);
        }
    }

    impl MonotonicClock for FakeClock {
        fn now(&self) -> Duration {
            self.0.get()
        }
    }

    fn checkpoint(tree_size: u64, root: [u8; 32]) -> Checkpoint {
        Checkpoint { tree_size, root }
    }

    #[test]
    fn three_replicas_of_one_root_share_a_single_token() {
        let mut aggregator = AnchorAggregator::new(
            CountingAnchor::new(false),
            MemWitness::default(),
            FakeClock::default(),
        );
        let cp = checkpoint(3, [1; 32]);
        let first = aggregator.publish("replica-a", &cp).expect("first");
        let second = aggregator.publish("replica-b", &cp).expect("second");
        let third = aggregator.publish("replica-c", &cp).expect("third");
        assert_eq!(first, second);
        assert_eq!(second, third);
        // Each replica is a different log, so each gets its own record...
        assert_eq!(aggregator.witness.0.len(), 3);
        // ...but the retry path within one log never calls the TSA twice for one root.
        aggregator.publish("replica-a", &cp).expect("retry");
        assert_eq!(aggregator.anchor.calls(), 3);
    }

    #[test]
    fn a_retry_after_success_costs_no_extra_anchor_call() {
        let mut aggregator = AnchorAggregator::new(
            CountingAnchor::new(false),
            MemWitness::default(),
            FakeClock::default(),
        );
        let cp = checkpoint(2, [2; 32]);
        aggregator.publish("log", &cp).expect("first");
        aggregator.publish("log", &cp).expect("retry");
        assert_eq!(aggregator.anchor.calls(), 1);
        assert_eq!(aggregator.witness.0.len(), 1);
    }

    #[test]
    fn a_smaller_tree_size_is_refused_as_truncation() {
        let mut aggregator = AnchorAggregator::new(
            CountingAnchor::new(false),
            MemWitness::default(),
            FakeClock::default(),
        );
        aggregator
            .publish("log", &checkpoint(3, [3; 32]))
            .expect("size 3");
        let error = aggregator
            .publish("log", &checkpoint(2, [4; 32]))
            .expect_err("size 2 after 3 must fail");
        assert!(
            matches!(
                error,
                AggregatorError::TruncatedLog {
                    got: 2,
                    last: 3,
                    ..
                }
            ),
            "unexpected: {error}"
        );
        assert_eq!(aggregator.anchor.calls(), 1);
    }

    #[test]
    fn distinct_roots_each_get_their_own_token() {
        let mut aggregator = AnchorAggregator::new(
            CountingAnchor::new(false),
            MemWitness::default(),
            FakeClock::default(),
        );
        aggregator
            .publish("log", &checkpoint(2, [5; 32]))
            .expect("root 5");
        aggregator
            .publish("log", &checkpoint(2, [6; 32]))
            .expect("root 6");
        assert_eq!(aggregator.anchor.calls(), 2);
        assert_eq!(aggregator.witness.0.len(), 2);
    }

    #[test]
    fn the_anchor_is_rate_limited_between_distinct_roots() {
        let clock = FakeClock::default();
        let mut aggregator = AnchorAggregator::new(
            CountingAnchor::new(false),
            MemWitness::default(),
            clock.clone(),
        )
        .with_min_interval(Duration::from_millis(10));
        aggregator
            .publish("log", &checkpoint(1, [7; 32]))
            .expect("first");
        let error = aggregator
            .publish("log", &checkpoint(1, [8; 32]))
            .expect_err("too soon");
        assert!(
            matches!(error, AggregatorError::RateLimited { .. }),
            "unexpected: {error}"
        );
        assert_eq!(aggregator.anchor.calls(), 1);
        clock.advance(Duration::from_millis(10));
        aggregator
            .publish("log", &checkpoint(1, [8; 32]))
            .expect("after the interval");
        assert_eq!(aggregator.anchor.calls(), 2);
    }

    #[test]
    fn a_failed_anchor_is_never_cached() {
        let mut aggregator = AnchorAggregator::new(
            CountingAnchor::new(true),
            MemWitness::default(),
            FakeClock::default(),
        );
        let cp = checkpoint(1, [9; 32]);
        assert!(aggregator.publish("log", &cp).is_err());
        assert!(aggregator.publish("log", &cp).is_err());
        assert_eq!(
            aggregator.anchor.calls(),
            2,
            "both attempts reached the TSA"
        );
        assert!(
            aggregator.witness.0.is_empty(),
            "nothing witnessed on failure"
        );
    }

    #[test]
    fn the_witness_keeps_every_published_checkpoint() {
        let dir = std::env::temp_dir().join(format!("nexus-witness-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join("witness.jsonl");
        let mut aggregator = AnchorAggregator::new(
            CountingAnchor::new(false),
            FileWitness::new(&path),
            FakeClock::default(),
        );
        aggregator
            .publish("log", &checkpoint(1, [0xde; 32]))
            .expect("publish");
        let records = FileWitness::new(&path).records().expect("records");
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].log_id, "log");
        assert_eq!(records[0].root, "de".repeat(32));
        assert_eq!(records[0].token, "abababab");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
