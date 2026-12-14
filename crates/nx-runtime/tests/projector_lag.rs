use std::sync::atomic::{AtomicU64, Ordering};

struct VecSink {
    committed: Vec<u64>,
}

impl VecSink {
    fn new() -> Self {
        Self {
            committed: Vec::new(),
        }
    }

    fn commit(&mut self, seq: u64) -> u64 {
        self.committed.push(seq);
        seq
    }
}

struct FailingProjector {
    lag: AtomicU64,
}

impl FailingProjector {
    fn new() -> Self {
        Self {
            lag: AtomicU64::new(0),
        }
    }

    fn project(&self, _seq: u64) -> Result<(), &'static str> {
        self.lag.fetch_add(1, Ordering::Relaxed);
        Err("sqlite read model temporarily unavailable")
    }

    fn lag(&self) -> u64 {
        self.lag.load(Ordering::Relaxed)
    }
}

#[test]
fn failing_projector_does_not_lose_authoritative_receipt() {
    let mut sink = VecSink::new();
    let projector = FailingProjector::new();

    let proof_seq = sink.commit(42);
    assert_eq!(proof_seq, 42);
    assert_eq!(sink.committed, vec![42]);

    // Projection fails, but authoritative receipt remains intact and lag is observable
    assert!(projector.project(proof_seq).is_err());
    assert_eq!(projector.lag(), 1);
    assert_eq!(sink.committed, vec![42]);
}
