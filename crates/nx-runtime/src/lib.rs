use nexus_acp::{BudgetView, Clock, PolicySource, ReceiptSigner, ReceiptSink, SignedReceipt};
use nexus_acp_wire::proxy::PostureEmitError;
use nexus_acp_wire::{PolicyGate, PostureReceiptInput};
use nx_assurance::posture::{reconcile_posture, ProbeReport};
use nx_assurance::spi::{EnforcementPort, Posture, Tier};
use nx_platform::{detect_nested_host, AnyEnforcer, ProtocolEnforcer};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::sync::Mutex;
use std::task::{Context, Poll, Waker};

/// Agent version pinned into production posture receipts when a caller does not
/// supply one explicitly. Derived from the crate version so it is always a real,
/// non-empty value; the wire emitter still rejects an empty override.
pub const AGENT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Declared baseline posture from the specification: E1 / I0 / A1 / K1.
///
/// This is an aspiration, never a claim: [`probe_runtime_posture`] reconciles it
/// against the real probe and degrades any tier the runtime cannot verify.
#[must_use]
pub fn declared_base_posture() -> Posture {
    Posture {
        enforce: Tier::T1,
        isolation: Tier::T0,
        attest: Tier::T1,
        custody: Tier::T1,
    }
}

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

/// Maps an honestly reconciled probe report to the wire emitter's posture input.
///
/// Only the *verified* tiers are reported: a declared tier above the probe never
/// leaks into the signed receipt.
#[must_use]
pub fn posture_receipt_input<'a>(
    report: &ProbeReport,
    session_id: &'a str,
    platform: &'a str,
    probe_evidence: Option<&'a serde_json::Value>,
    agent_version: &'a str,
) -> PostureReceiptInput<'a> {
    PostureReceiptInput {
        session_id,
        e_tier: report.verified.enforce as u8,
        i_tier: report.verified.isolation as u8,
        a_tier: report.verified.attest as u8,
        k_tier: report.verified.custody as u8,
        platform,
        degraded: report.degraded,
        host_is_nested: Some(report.host_is_nested),
        probe_evidence,
        agent_version,
    }
}

/// Probes the runtime, then emits and persists a signed posture receipt through
/// the supplied wire gate. Returns the report used so callers can display it.
///
/// The receipt is appended through the gate's durable sink at the correct
/// `seq`/`prevHash`; `None` in the returned pair means signing or persistence
/// failed and no chain position was consumed.
pub fn emit_posture_receipt<B, C, P, S, K>(
    gate: &PolicyGate<B, C, P, S, K>,
    declared: Posture,
    session_id: &str,
    platform: &str,
    probe_evidence: Option<&serde_json::Value>,
) -> (ProbeReport, Option<SignedReceipt>)
where
    B: BudgetView + 'static,
    C: Clock + 'static,
    P: PolicySource + 'static,
    S: ReceiptSigner + 'static,
    K: ReceiptSink + 'static,
{
    let (report, signed) = emit_posture_receipt_with_agent_version(
        gate,
        declared,
        session_id,
        platform,
        probe_evidence,
        AGENT_VERSION,
    );
    (report, signed.ok())
}

/// Probes the runtime and emits a signed posture receipt with an explicit agent
/// version. The emitter fails closed with [`PostureEmitError`] when that version
/// is empty, so no receipt can be issued without a version pin.
pub fn emit_posture_receipt_with_agent_version<B, C, P, S, K>(
    gate: &PolicyGate<B, C, P, S, K>,
    declared: Posture,
    session_id: &str,
    platform: &str,
    probe_evidence: Option<&serde_json::Value>,
    agent_version: &str,
) -> (ProbeReport, Result<SignedReceipt, PostureEmitError>)
where
    B: BudgetView + 'static,
    C: Clock + 'static,
    P: PolicySource + 'static,
    S: ReceiptSigner + 'static,
    K: ReceiptSink + 'static,
{
    let report = probe_runtime_posture(declared);
    let signed = gate.emit_posture_receipt(posture_receipt_input(
        &report,
        session_id,
        platform,
        probe_evidence,
        agent_version,
    ));
    (report, signed)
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
            match self
                .used
                .compare_exchange_weak(cur, cur + 1, Ordering::AcqRel, Ordering::Acquire)
            {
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

#[cfg(test)]
mod tests {
    use super::*;
    use nx_assurance::spi::Tier;

    fn declared() -> Posture {
        Posture {
            enforce: Tier::T3,
            isolation: Tier::T2,
            attest: Tier::T2,
            custody: Tier::T2,
        }
    }

    #[test]
    fn posture_input_reports_only_verified_tiers_and_degrades() {
        let report = nx_assurance::posture::reconcile_posture(
            declared(),
            Posture {
                enforce: Tier::T1,
                isolation: Tier::T0,
                attest: Tier::T1,
                custody: Tier::T1,
            },
            false,
        );
        let agent_version = "nexus-sentinel/0.1.0";
        let input = posture_receipt_input(&report, "sess-1", "linux-x86_64", None, agent_version);
        assert_eq!(input.e_tier, 1);
        assert_eq!(input.i_tier, 0);
        assert_eq!(input.a_tier, 1);
        assert_eq!(input.k_tier, 1);
        assert!(input.degraded);
        assert_eq!(input.host_is_nested, Some(false));
        assert_eq!(input.platform, "linux-x86_64");
        assert!(input.probe_evidence.is_none());
        assert_eq!(input.agent_version, agent_version);
        assert!(!input.agent_version.trim().is_empty());
    }
}
