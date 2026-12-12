//! Supervision logic for running the gateway as an operating-system service.
//!
//! The Windows service wrapper (`service`, compiled on Windows only) is thin
//! glue around the Service Control Manager (SCM). The decisions it makes live
//! here, free of any platform API, so they are compiled and tested on every
//! platform:
//!
//! * the service counts as *running* only once the gateway says it is bound
//!   and about to serve ([`Event::Ready`]); until then it reports a pending
//!   start, with a checkpoint that advances so the SCM sees progress;
//! * if the gateway ends for any reason other than a requested stop (a startup
//!   error, a crash, a plain return), or a start or stop deadline is missed,
//!   the service ends *with a failure*, so the SCM shows the failure and can
//!   apply the service's recovery actions instead of listing a service that
//!   serves nothing as running.
//!
//! [`on_event`] is the pure transition table; [`supervise`] drives it from a
//! channel of [`Event`]s and reports each [`Status`] change.

use std::sync::mpsc::{Receiver, RecvTimeoutError, TryRecvError};
use std::time::{Duration, Instant};

/// Something the supervisor was told about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// The gateway finished starting: it is bound and about to serve.
    Ready,
    /// The service manager asked the service to stop.
    StopRequested,
    /// The gateway ended; `Err` carries why.
    Exited(Result<(), String>),
    /// The deadline for the current phase passed.
    DeadlineExceeded,
}

/// Where the service is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// Loading configuration, building state and binding the listener.
    Starting,
    /// Serving requests.
    Running,
    /// A stop was requested; waiting for the gateway to finish.
    Stopping,
}

/// What the supervisor must do in response to an [`Event`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Nothing.
    None,
    /// Report the service as running.
    ReportRunning,
    /// Tell the gateway to shut down gracefully and report a pending stop.
    BeginStop,
    /// The service is over. `failure` is why it ended abnormally, or `None`
    /// after a requested stop.
    Finish {
        /// Why the service ended abnormally, if it did.
        failure: Option<String>,
    },
}

fn fail(phase: Phase, reason: impl Into<String>) -> (Phase, Action) {
    (
        phase,
        Action::Finish {
            failure: Some(reason.into()),
        },
    )
}

/// Advance the supervisor by one event.
#[must_use]
pub fn on_event(phase: Phase, event: Event) -> (Phase, Action) {
    match (phase, event) {
        (Phase::Starting, Event::Ready) => (Phase::Running, Action::ReportRunning),

        // A stop request, while starting or serving: wind the gateway down.
        (Phase::Starting | Phase::Running, Event::StopRequested) => {
            (Phase::Stopping, Action::BeginStop)
        }

        // The gateway ended after being asked to stop: a clean stop, unless it
        // reported an error on the way out.
        (Phase::Stopping, Event::Exited(result)) => (
            phase,
            Action::Finish {
                failure: result.err(),
            },
        ),

        // The gateway ended on its own: always a failure.
        (_, Event::Exited(Err(reason))) => fail(phase, reason),
        (Phase::Starting, Event::Exited(Ok(()))) => {
            fail(phase, "the gateway exited before it finished starting")
        }
        (Phase::Running, Event::Exited(Ok(()))) => {
            fail(phase, "the gateway exited without being asked to stop")
        }

        // A deadline only matters while a transition is pending.
        (Phase::Starting, Event::DeadlineExceeded) => {
            fail(phase, "the gateway did not become ready in time")
        }
        (Phase::Stopping, Event::DeadlineExceeded) => {
            fail(phase, "the gateway did not stop in time")
        }

        // Anything else is a duplicate or a late notification: ignore it.
        (_, Event::Ready | Event::StopRequested | Event::DeadlineExceeded) => (phase, Action::None),
    }
}

/// A status to report to the service manager.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    /// Still starting. `checkpoint` advances with every report so the service
    /// manager can tell the service is making progress.
    StartPending {
        /// Progress counter.
        checkpoint: u32,
    },
    /// Serving requests.
    Running,
    /// Still stopping; `checkpoint` advances like [`Status::StartPending`]'s.
    StopPending {
        /// Progress counter.
        checkpoint: u32,
    },
    /// The service ended. `failure` is why it ended abnormally, if it did.
    Stopped {
        /// Why the service ended abnormally, if it did.
        failure: Option<String>,
    },
}

/// How long each transition may take, and how often progress is reported.
#[derive(Debug, Clone, Copy)]
pub struct Timings {
    /// Time allowed for the gateway to become ready.
    pub start: Duration,
    /// Time allowed for the gateway to stop once asked to.
    pub stop: Duration,
    /// Interval between pending-status reports.
    pub tick: Duration,
}

const CHANNEL_CLOSED: &str = "the service event channel closed unexpectedly";

/// When the phase entered at `entered` must be over, or `None` if it has no
/// deadline. A running service has none: it serves until it is stopped.
fn deadline_for(phase: Phase, entered: Instant, timings: Timings) -> Option<Instant> {
    match phase {
        Phase::Starting => entered.checked_add(timings.start),
        Phase::Running => None,
        Phase::Stopping => entered.checked_add(timings.stop),
    }
}

enum Wake {
    Event(Event),
    Tick,
}

/// Wait for the next event, a tick, or the deadline, preferring queued events
/// over a deadline that has just passed.
fn next_wake(events: &Receiver<Event>, deadline: Option<Instant>, tick: Duration) -> Wake {
    let closed = || Wake::Event(Event::Exited(Err(CHANNEL_CLOSED.to_owned())));
    match events.try_recv() {
        Ok(event) => return Wake::Event(event),
        Err(TryRecvError::Disconnected) => return closed(),
        Err(TryRecvError::Empty) => {}
    }
    let Some(deadline) = deadline else {
        return events.recv().map_or_else(|_| closed(), Wake::Event);
    };
    let now = Instant::now();
    if now >= deadline {
        return Wake::Event(Event::DeadlineExceeded);
    }
    match events.recv_timeout(deadline.saturating_duration_since(now).min(tick)) {
        Ok(event) => Wake::Event(event),
        Err(RecvTimeoutError::Timeout) => Wake::Tick,
        Err(RecvTimeoutError::Disconnected) => closed(),
    }
}

/// Run the service until it is over, and return why it ended abnormally
/// (`None` after a clean, requested stop).
///
/// `report` is called for every status change (the pending reports include a
/// first one before any event is handled); `begin_stop` is called once, when
/// the gateway should start shutting down. The final [`Status::Stopped`] is
/// left to the caller, so it can clean up first.
pub fn supervise(
    events: &Receiver<Event>,
    timings: Timings,
    mut report: impl FnMut(&Status),
    mut begin_stop: impl FnMut(),
) -> Option<String> {
    let mut phase = Phase::Starting;
    let mut entered = Instant::now();
    let mut checkpoint: u32 = 1;
    report(&Status::StartPending { checkpoint });

    loop {
        let deadline = deadline_for(phase, entered, timings);
        let event = match next_wake(events, deadline, timings.tick) {
            Wake::Event(event) => event,
            Wake::Tick => {
                checkpoint = checkpoint.saturating_add(1);
                match phase {
                    Phase::Starting => report(&Status::StartPending { checkpoint }),
                    Phase::Stopping => report(&Status::StopPending { checkpoint }),
                    Phase::Running => {}
                }
                continue;
            }
        };

        let (next, action) = on_event(phase, event);
        if next != phase {
            phase = next;
            entered = Instant::now();
            checkpoint = 1;
        }
        match action {
            Action::None => {}
            Action::ReportRunning => report(&Status::Running),
            Action::BeginStop => {
                begin_stop();
                report(&Status::StopPending { checkpoint });
            }
            Action::Finish { failure } => return failure,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;
    use std::thread;

    use super::*;

    fn failure_of(action: &Action) -> Option<&str> {
        match action {
            Action::Finish { failure } => failure.as_deref(),
            other => panic!("expected Finish, got {other:?}"),
        }
    }

    // ---- the transition table -------------------------------------------

    #[test]
    fn the_service_is_only_running_once_the_gateway_is_ready() {
        assert_eq!(
            on_event(Phase::Starting, Event::Ready),
            (Phase::Running, Action::ReportRunning)
        );
    }

    #[test]
    fn a_stop_request_winds_the_gateway_down_from_starting_or_running() {
        for phase in [Phase::Starting, Phase::Running] {
            assert_eq!(
                on_event(phase, Event::StopRequested),
                (Phase::Stopping, Action::BeginStop)
            );
        }
    }

    #[test]
    fn a_gateway_that_ends_after_a_stop_request_is_a_clean_stop() {
        let (phase, action) = on_event(Phase::Stopping, Event::Exited(Ok(())));
        assert_eq!(phase, Phase::Stopping);
        assert_eq!(action, Action::Finish { failure: None });
    }

    #[test]
    fn an_error_on_the_way_out_is_still_reported() {
        let (_, action) = on_event(Phase::Stopping, Event::Exited(Err("db busy".to_owned())));
        assert_eq!(failure_of(&action), Some("db busy"));
    }

    #[test]
    fn a_startup_failure_ends_the_service_with_the_reason() {
        let (_, action) = on_event(
            Phase::Starting,
            Event::Exited(Err("address already in use".to_owned())),
        );
        assert_eq!(failure_of(&action), Some("address already in use"));
    }

    #[test]
    fn a_crash_while_serving_ends_the_service_with_the_reason() {
        let (_, action) = on_event(
            Phase::Running,
            Event::Exited(Err("gateway task failed: panicked".to_owned())),
        );
        assert_eq!(failure_of(&action), Some("gateway task failed: panicked"));
    }

    #[test]
    fn a_gateway_that_returns_without_being_asked_to_is_a_failure() {
        for phase in [Phase::Starting, Phase::Running] {
            let (_, action) = on_event(phase, Event::Exited(Ok(())));
            assert!(failure_of(&action).is_some(), "{phase:?} must fail");
        }
    }

    #[test]
    fn missing_the_start_or_stop_deadline_is_a_failure() {
        for phase in [Phase::Starting, Phase::Stopping] {
            let (_, action) = on_event(phase, Event::DeadlineExceeded);
            assert!(failure_of(&action).is_some(), "{phase:?} must fail");
        }
    }

    #[test]
    fn a_deadline_that_fires_while_running_is_ignored() {
        assert_eq!(
            on_event(Phase::Running, Event::DeadlineExceeded),
            (Phase::Running, Action::None)
        );
    }

    #[test]
    fn duplicate_and_late_notifications_change_nothing() {
        for (phase, event) in [
            (Phase::Running, Event::Ready),
            (Phase::Stopping, Event::Ready),
            (Phase::Stopping, Event::StopRequested),
        ] {
            assert_eq!(on_event(phase, event), (phase, Action::None));
        }
    }

    // ---- the supervision loop -------------------------------------------

    const QUICK: Timings = Timings {
        start: Duration::from_millis(250),
        stop: Duration::from_millis(250),
        tick: Duration::from_millis(5),
    };

    /// What `supervise` did: the statuses it reported, how many times it asked
    /// the gateway to stop, and why it ended.
    struct Run {
        statuses: Vec<Status>,
        stops: usize,
        failure: Option<String>,
    }

    /// Run `supervise` over `rx`. A watchdog ends the run with a distinctive
    /// failure if the supervisor would otherwise wait forever, so a regression
    /// fails a test instead of hanging the suite.
    fn run_with(timings: Timings, tx: &mpsc::Sender<Event>, rx: &Receiver<Event>) -> Run {
        let watchdog_tx = tx.clone();
        let _watchdog = thread::spawn(move || {
            thread::sleep(Duration::from_secs(5));
            let _ = watchdog_tx.send(Event::Exited(Err(WATCHDOG.to_owned())));
        });
        let mut statuses = Vec::new();
        let mut stops = 0;
        let failure = supervise(rx, timings, |s| statuses.push(s.clone()), || stops += 1);
        assert_ne!(
            failure.as_deref(),
            Some(WATCHDOG),
            "the supervisor was still waiting after 5 seconds"
        );
        Run {
            statuses,
            stops,
            failure,
        }
    }

    const WATCHDOG: &str = "test watchdog: the supervisor never finished";

    /// Run `supervise` over events that were queued up front, so no ticks fire.
    fn run_queued(events: Vec<Event>) -> Run {
        let (tx, rx) = mpsc::channel();
        for event in events {
            tx.send(event).expect("queue the event");
        }
        run_with(QUICK, &tx, &rx)
    }

    #[test]
    fn only_the_transitional_phases_have_a_deadline() {
        let entered = Instant::now();
        let timings = Timings {
            start: Duration::from_secs(60),
            stop: Duration::from_secs(30),
            tick: Duration::from_secs(1),
        };
        assert_eq!(
            deadline_for(Phase::Starting, entered, timings),
            Some(entered + Duration::from_secs(60))
        );
        assert_eq!(
            deadline_for(Phase::Stopping, entered, timings),
            Some(entered + Duration::from_secs(30))
        );
        assert_eq!(deadline_for(Phase::Running, entered, timings), None);
    }

    #[test]
    fn a_timeout_too_large_to_represent_means_no_deadline() {
        let timings = Timings {
            start: Duration::MAX,
            stop: Duration::MAX,
            tick: Duration::from_secs(1),
        };
        assert_eq!(deadline_for(Phase::Starting, Instant::now(), timings), None);
    }

    #[test]
    fn a_normal_life_reports_pending_then_running_then_pending_stop() {
        let run = run_queued(vec![
            Event::Ready,
            Event::StopRequested,
            Event::Exited(Ok(())),
        ]);
        assert_eq!(
            run.statuses,
            vec![
                Status::StartPending { checkpoint: 1 },
                Status::Running,
                Status::StopPending { checkpoint: 1 },
            ]
        );
        assert_eq!(run.stops, 1, "the gateway is asked to stop exactly once");
        assert_eq!(run.failure, None);
    }

    #[test]
    fn a_service_that_fails_to_start_never_reports_running() {
        let run = run_queued(vec![Event::Exited(Err("address in use".to_owned()))]);
        assert_eq!(run.statuses, vec![Status::StartPending { checkpoint: 1 }]);
        assert_eq!(run.stops, 0);
        assert_eq!(run.failure.as_deref(), Some("address in use"));
    }

    #[test]
    fn a_crash_after_running_is_a_failure_without_a_stop_request() {
        let run = run_queued(vec![
            Event::Ready,
            Event::Exited(Err("gateway task failed".to_owned())),
        ]);
        assert!(run.statuses.contains(&Status::Running));
        assert_eq!(run.stops, 0);
        assert_eq!(run.failure.as_deref(), Some("gateway task failed"));
    }

    #[test]
    fn a_gateway_that_returns_on_its_own_is_a_failure() {
        let run = run_queued(vec![Event::Ready, Event::Exited(Ok(()))]);
        assert!(run.failure.is_some());
        assert_eq!(run.stops, 0);
    }

    #[test]
    fn an_error_while_stopping_is_reported() {
        let run = run_queued(vec![
            Event::Ready,
            Event::StopRequested,
            Event::Exited(Err("flush failed".to_owned())),
        ]);
        assert_eq!(run.failure.as_deref(), Some("flush failed"));
    }

    #[test]
    fn a_stop_during_startup_is_honoured() {
        let run = run_queued(vec![Event::StopRequested, Event::Exited(Ok(()))]);
        assert_eq!(run.stops, 1);
        assert_eq!(run.failure, None);
    }

    #[test]
    fn a_gateway_that_never_becomes_ready_times_out_with_advancing_checkpoints() {
        let (tx, rx) = mpsc::channel::<Event>();
        let run = run_with(QUICK, &tx, &rx);

        assert_eq!(
            run.failure.as_deref(),
            Some("the gateway did not become ready in time")
        );
        let checkpoints: Vec<u32> = run
            .statuses
            .iter()
            .map(|status| match status {
                Status::StartPending { checkpoint } => *checkpoint,
                other => panic!("only pending starts expected, got {other:?}"),
            })
            .collect();
        assert!(checkpoints.len() >= 2, "progress is reported while waiting");
        assert!(
            checkpoints.windows(2).all(|pair| pair[1] > pair[0]),
            "checkpoints advance: {checkpoints:?}"
        );
    }

    #[test]
    fn a_gateway_that_never_stops_times_out() {
        let (tx, rx) = mpsc::channel();
        tx.send(Event::Ready).expect("queue");
        tx.send(Event::StopRequested).expect("queue");
        let run = run_with(QUICK, &tx, &rx);

        assert_eq!(run.stops, 1);
        assert_eq!(
            run.failure.as_deref(),
            Some("the gateway did not stop in time")
        );
        assert!(run
            .statuses
            .iter()
            .any(|status| matches!(status, Status::StopPending { checkpoint } if *checkpoint > 1)));
    }

    #[test]
    fn a_running_service_has_no_deadline() {
        let (tx, rx) = mpsc::channel();
        tx.send(Event::Ready).expect("queue");
        let worker_tx = tx.clone();
        let worker = thread::spawn(move || {
            // Much longer than the start deadline.
            thread::sleep(QUICK.start * 3);
            worker_tx.send(Event::StopRequested).expect("send");
            worker_tx.send(Event::Exited(Ok(()))).expect("send");
        });
        let run = run_with(QUICK, &tx, &rx);
        worker.join().expect("worker joins");

        assert_eq!(run.failure, None);
        assert_eq!(run.stops, 1);
    }

    #[test]
    fn a_queued_event_wins_over_a_deadline_that_just_passed() {
        let timings = Timings {
            start: Duration::ZERO,
            ..QUICK
        };
        let (tx, rx) = mpsc::channel();
        tx.send(Event::Ready).expect("queue");
        tx.send(Event::StopRequested).expect("queue");
        tx.send(Event::Exited(Ok(()))).expect("queue");
        let run = run_with(timings, &tx, &rx);

        assert!(run.statuses.contains(&Status::Running));
        assert_eq!(run.failure, None);
    }

    #[test]
    fn events_sent_from_other_threads_are_handled_in_order() {
        let (tx, rx) = mpsc::channel();
        let gateway = {
            let tx = tx.clone();
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(20));
                tx.send(Event::Ready).expect("send");
            })
        };
        let scm = {
            let tx = tx.clone();
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(60));
                tx.send(Event::StopRequested).expect("send");
                tx.send(Event::Exited(Ok(()))).expect("send");
            })
        };
        let run = run_with(QUICK, &tx, &rx);
        gateway.join().expect("gateway joins");
        scm.join().expect("scm joins");

        assert_eq!(run.failure, None);
        let running = run.statuses.iter().position(|s| *s == Status::Running);
        let stopping = run
            .statuses
            .iter()
            .position(|s| matches!(s, Status::StopPending { .. }));
        assert!(running < stopping, "{:?}", run.statuses);

        // Each pending operation counts its own checkpoints from 1, however
        // many were reported while the service was starting.
        assert_eq!(
            run.statuses.get(stopping.expect("a stop was reported")),
            Some(&Status::StopPending { checkpoint: 1 }),
            "{:?}",
            run.statuses
        );
    }

    #[test]
    fn a_closed_channel_ends_the_service_as_a_failure() {
        // `supervise` itself holds no sender, so dropping the only one closes
        // the channel (the watchdog's clone is created inside `run_with`, so
        // this test calls `supervise` directly).
        let (tx, rx) = mpsc::channel::<Event>();
        drop(tx);
        let failure = supervise(&rx, QUICK, |_| {}, || {});
        assert_eq!(failure.as_deref(), Some(CHANNEL_CLOSED));
    }

    #[test]
    fn a_closed_channel_still_delivers_what_was_queued_first() {
        let (tx, rx) = mpsc::channel();
        for event in [Event::Ready, Event::StopRequested, Event::Exited(Ok(()))] {
            tx.send(event).expect("queue");
        }
        drop(tx);

        let mut stops = 0;
        let failure = supervise(&rx, QUICK, |_| {}, || stops += 1);
        assert_eq!(failure, None);
        assert_eq!(stops, 1);
    }
}
