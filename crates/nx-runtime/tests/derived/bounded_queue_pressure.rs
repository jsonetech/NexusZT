//! Derived evaluation for `nx_runtime::BoundedQueue`: backpressure under
//! extreme pressure. These are the adversarial counterpart to the native
//! `degradation.rs` tests (Anexo C, Fase 4/5).
//!
//! `SinkPermit` releases its slot on `Drop`, so every test that wants to hold
//! capacity keeps the permits in a `Vec` until it wants them released.

use std::sync::atomic::{AtomicUsize, Ordering};

use nx_runtime::BoundedQueue;

#[test]
fn zero_capacity_queue_rejects_every_reservation() {
    // A queue with capacity 0 must never hand out a permit: backpressure is
    // immediate, not eventual. This is the fail-closed behaviour under
    // extreme pressure.
    let queue = BoundedQueue::new(0);
    for _ in 0..10_000 {
        assert!(
            queue.try_reserve().is_none(),
            "cap-0 queue must not reserve"
        );
    }
}

#[test]
fn reserve_exceeding_capacity_is_refused() {
    let queue = BoundedQueue::new(3);
    let p1 = queue.try_reserve().expect("first reserve");
    let p2 = queue.try_reserve().expect("second reserve");
    let p3 = queue.try_reserve().expect("third reserve");
    assert!(
        queue.try_reserve().is_none(),
        "4th reservation on cap-3 queue refused"
    );
    drop(p1);
    drop(p2);
    drop(p3);
    // After releasing all permits, capacity is available again.
    assert!(
        queue.try_reserve().is_some(),
        "capacity reusable after drop"
    );
}

#[test]
fn unconsumed_permit_releases_on_drop_without_leaking() {
    // A permit that is dropped without `consume()` must return its slot to
    // the queue (no leaked capacity under churn).
    let queue = BoundedQueue::new(1);
    let p1 = queue.try_reserve().expect("first reserve");
    assert!(
        queue.try_reserve().is_none(),
        "second refused while p1 held"
    );
    // p1 is unconsumed; dropping it releases the slot.
    drop(p1);
    assert!(
        queue.try_reserve().is_some(),
        "slot must be reusable after drop"
    );
}

#[test]
fn consumed_permit_keeps_slot_held_until_consume() {
    // `consume()` is what releases the slot; merely holding the permit keeps
    // backpressure applied.
    let queue = BoundedQueue::new(1);
    let permit = queue.try_reserve().expect("first reserve");
    assert!(queue.try_reserve().is_none());
    permit.consume();
    assert!(queue.try_reserve().is_some(), "slot released after consume");
}

#[test]
fn atomic_usize_basics_work() {
    let used = AtomicUsize::new(0);
    assert_eq!(used.load(Ordering::Acquire), 0);
    assert!(used
        .compare_exchange(0, 1, Ordering::AcqRel, Ordering::Acquire)
        .is_ok());
    assert_eq!(used.load(Ordering::Acquire), 1);
    assert!(used
        .compare_exchange(1, 2, Ordering::AcqRel, Ordering::Acquire)
        .is_ok());
    assert_eq!(used.load(Ordering::Acquire), 2);
    assert!(used
        .compare_exchange(2, 3, Ordering::AcqRel, Ordering::Acquire)
        .is_ok());
    assert_eq!(used.load(Ordering::Acquire), 3);
}
