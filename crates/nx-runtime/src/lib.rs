use nx_assurance::posture::{reconcile_posture, ProbeReport};
use nx_assurance::spi::{EnforcementPort, Posture, Tier};
use nx_platform::{detect_nested_host, AnyEnforcer, ProtocolEnforcer};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, Waker};
use std::sync::Mutex;

/// Probes the runtime environment and returns an honest, non-inflated posture report.
pub fn probe_runtime_posture(declared: Posture) -> ProbeReport {
    let enforcer = AnyEnforcer::ProtocolOnly(ProtocolEnforcer);
    let e_tier = enforcer.probe().unwrap_or(Tier::T0);
    let probed = Posture {
        enforce: e_tier,
        isolation: Tier::T0,
        attest: Tier::T1,
        custody: Tier::T1,
    };
    reconcile_posture(declared, probed, detect_nested_host())
}

/// Bounded capacity queue for sink backpressure.
pub struct BoundedQueue {
    cap: usize,
    used: AtomicUsize,
    wakers: Mutex<Vec<Waker>>,
}

impl BoundedQueue {
    pub fn new(cap: usize) -> Arc<Self> {
        Arc::new(Self {
            cap,
            used: AtomicUsize::new(0),
            wakers: Mutex::new(Vec::new()),
        })
    }

    pub fn try_reserve(self: &Arc<Self>) -> Option<SinkPermit> {
        let mut cur = self.used.load(Ordering::Acquire);
        loop {
            if cur >= self.cap {
                return None;
            }
            match self.used.compare_exchange_weak(
                cur,
                cur + 1,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => {
                    return Some(SinkPermit {
                        queue: Arc::clone(self),
                        consumed: false,
                    });
                }
                Err(next) => cur = next,
            }
        }
    }

    pub fn register_waker(&self, waker: &Waker) {
        if let Ok(mut w) = self.wakers.lock() {
            w.push(waker.clone());
        }
    }

    fn release_one(&self) {
        self.used.fetch_sub(1, Ordering::Release);
        if let Ok(mut w) = self.wakers.lock() {
            for waker in w.drain(..) {
                waker.wake();
            }
        }
    }
}

/// RAII permit reserved in `poll_ready` and released on `Drop` if `call` is never invoked.
pub struct SinkPermit {
    queue: Arc<BoundedQueue>,
    consumed: bool,
}

impl SinkPermit {
    pub fn consume(mut self) {
        self.consumed = true;
        self.queue.release_one();
    }
}

impl Drop for SinkPermit {
    fn drop(&mut self) {
        if !self.consumed {
            self.queue.release_one();
        }
    }
}

/// Helper to check `poll_ready` contract with `SinkPermit`.
pub fn poll_sink_ready(
    queue: &Arc<BoundedQueue>,
    slot: &mut Option<SinkPermit>,
    cx: &mut Context<'_>,
) -> Poll<Result<(), std::convert::Infallible>> {
    if slot.is_some() {
        return Poll::Ready(Ok(()));
    }
    if let Some(permit) = queue.try_reserve() {
        *slot = Some(permit);
        Poll::Ready(Ok(()))
    } else {
        queue.register_waker(cx.waker());
        Poll::Pending
    }
}
