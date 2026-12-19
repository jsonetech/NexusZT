//! Chaos scenarios for the anchor aggregator: failures must stay fail-closed.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;

use nexus_acp::spi::{Anchor, AnchorError, AnchorReceipt, Checkpoint};
use nexus_gateway::anchor::aggregator::{
    AggregatorError, AnchorAggregator, FileWitness, MonotonicClock, Witness, WitnessError,
    WitnessRecord,
};

struct FakeClock(Rc<Cell<Duration>>);

impl MonotonicClock for FakeClock {
    fn now(&self) -> Duration {
        self.0.get()
    }
}

struct FlakyAnchor {
    calls: Arc<AtomicU32>,
    healthy: Arc<AtomicBool>,
}

impl Anchor for FlakyAnchor {
    fn publish(&self, checkpoint: &Checkpoint) -> Result<AnchorReceipt, AnchorError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if self.healthy.load(Ordering::SeqCst) {
            Ok(AnchorReceipt {
                checkpoint: *checkpoint,
                token: b"token".to_vec(),
            })
        } else {
            Err(AnchorError("the TSA is unreachable".into()))
        }
    }
}

struct FailingWitness;

impl Witness for FailingWitness {
    fn append(&mut self, _record: &WitnessRecord) -> Result<(), WitnessError> {
        Err(WitnessError::Append("the witness is unwritable".into()))
    }
}

fn checkpoint(size: u64) -> Checkpoint {
    Checkpoint {
        tree_size: size,
        root: [size as u8; 32],
    }
}

fn scratch(label: &str) -> std::path::PathBuf {
    let dir =
        std::env::temp_dir().join(format!("nexus-anchor-chaos-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create scratch dir");
    dir.join("witness.jsonl")
}

#[test]
fn a_failing_witness_withholds_the_token_and_caches_nothing() {
    let calls = Arc::new(AtomicU32::new(0));
    let healthy = Arc::new(AtomicBool::new(true));
    let anchor = FlakyAnchor {
        calls: Arc::clone(&calls),
        healthy,
    };
    let clock = FakeClock(Rc::new(Cell::new(Duration::ZERO)));
    let mut aggregator = AnchorAggregator::new(anchor, FailingWitness, clock);

    assert!(matches!(
        aggregator.publish("replica-a", &checkpoint(1)),
        Err(AggregatorError::Witness(_))
    ));
    assert!(matches!(
        aggregator.publish("replica-a", &checkpoint(1)),
        Err(AggregatorError::Witness(_))
    ));
    assert_eq!(
        calls.load(Ordering::SeqCst),
        2,
        "a failed witness append must not cache the token"
    );
}

#[test]
fn a_tsa_outage_never_yields_a_silent_ok() {
    let calls = Arc::new(AtomicU32::new(0));
    let healthy = Arc::new(AtomicBool::new(false));
    let anchor = FlakyAnchor {
        calls: Arc::clone(&calls),
        healthy: Arc::clone(&healthy),
    };
    let clock = FakeClock(Rc::new(Cell::new(Duration::ZERO)));
    let path = scratch("outage");
    let mut aggregator = AnchorAggregator::new(anchor, FileWitness::new(path.clone()), clock);

    assert!(matches!(
        aggregator.publish("replica-a", &checkpoint(1)),
        Err(AggregatorError::Anchor(_))
    ));
    assert!(
        FileWitness::new(path.clone())
            .records()
            .expect("read witness")
            .is_empty(),
        "a failed anchor writes nothing to the witness"
    );

    healthy.store(true, Ordering::SeqCst);
    aggregator
        .publish("replica-a", &checkpoint(1))
        .expect("recovery anchors the same checkpoint");
    assert_eq!(
        FileWitness::new(path)
            .records()
            .expect("read witness")
            .len(),
        1
    );
}

#[test]
fn a_replica_regression_is_reported_before_any_tsa_call() {
    let calls = Arc::new(AtomicU32::new(0));
    let healthy = Arc::new(AtomicBool::new(true));
    let anchor = FlakyAnchor {
        calls: Arc::clone(&calls),
        healthy,
    };
    let clock = FakeClock(Rc::new(Cell::new(Duration::ZERO)));
    let mut aggregator = AnchorAggregator::new(anchor, FileWitness::new(scratch("regress")), clock);

    aggregator
        .publish("replica-a", &checkpoint(3))
        .expect("first");
    let calls_after_first = calls.load(Ordering::SeqCst);
    assert!(matches!(
        aggregator.publish("replica-a", &checkpoint(2)),
        Err(AggregatorError::TruncatedLog {
            got: 2,
            last: 3,
            ..
        })
    ));
    assert_eq!(
        calls.load(Ordering::SeqCst),
        calls_after_first,
        "a regression is refused before spending TSA quota"
    );
}

#[test]
fn a_network_split_rate_limits_the_next_replica_then_recovers() {
    let calls = Arc::new(AtomicU32::new(0));
    let healthy = Arc::new(AtomicBool::new(true));
    let anchor = FlakyAnchor { calls, healthy };
    let times = Rc::new(Cell::new(Duration::ZERO));
    let clock = FakeClock(Rc::clone(&times));
    let mut aggregator = AnchorAggregator::new(anchor, FileWitness::new(scratch("split")), clock)
        .with_min_interval(Duration::from_secs(10));

    aggregator
        .publish("replica-a", &checkpoint(1))
        .expect("first publication");
    times.set(Duration::from_secs(5));
    assert!(matches!(
        aggregator.publish("replica-b", &checkpoint(1)),
        Err(AggregatorError::RateLimited { .. })
    ));
    times.set(Duration::from_secs(10));
    aggregator
        .publish("replica-b", &checkpoint(1))
        .expect("after the interval the next replica anchors");
}

#[test]
fn the_witness_only_ever_grows() {
    let path = scratch("append-only");
    let mut witness = FileWitness::new(path.clone());
    let record = |size: u64| WitnessRecord {
        log_id: "replica-a".into(),
        tree_size: size,
        root: format!("{size:064x}"),
        token: "00".into(),
    };
    witness.append(&record(1)).expect("append the first");
    let first = FileWitness::new(path.clone()).records().expect("read");
    witness.append(&record(2)).expect("append the second");
    let second = FileWitness::new(path).records().expect("read");
    assert_eq!(second.len(), first.len() + 1);
    assert_eq!(
        &second[..first.len()],
        &first[..],
        "the witness is append-only: every earlier record survives"
    );
}
