//! Per-session concurrency limiter (`Semaphore`) and in-flight request
//! coalescing to protect captured web sessions from burst rate-limits.

use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex as StdMutex, MutexGuard, PoisonError};

use tokio::sync::{broadcast, Mutex, OwnedSemaphorePermit, Semaphore};

/// Typed error propagated across coalesced callers.
#[derive(Debug, Clone)]
pub enum CoalescedError {
    /// No backend or captured session is available (`503`).
    Unavailable(String),
    /// Upstream execution failed (`502`).
    Upstream(String),
}

type CoalesceResult = Result<(String, String), CoalescedError>;
type InflightMap = HashMap<String, broadcast::Sender<CoalesceResult>>;

/// What a caller of [`SessionQueueManager::run_coalesced`] does for its key.
enum Role {
    /// An identical request is already running: wait for its result.
    Follower(broadcast::Receiver<CoalesceResult>),
    /// Nothing is running for the key: run the work and publish the result.
    Leader(broadcast::Sender<CoalesceResult>),
}

/// Removes the leader's in-flight entry when dropped.
///
/// The leader's future can be dropped at any `.await` (the client disconnects,
/// the request times out, the task is aborted) or can panic. Without this
/// guard the entry would stay in the map forever: every later request for the
/// same key would subscribe to a channel nobody will ever send on and hang.
/// Dropping the entry also drops the map's sender, so followers waiting on the
/// channel are woken with an error and take over instead of waiting.
struct LeaderGuard<'a> {
    inflight: &'a StdMutex<InflightMap>,
    key: &'a str,
}

impl Drop for LeaderGuard<'_> {
    fn drop(&mut self) {
        lock_inflight(self.inflight).remove(self.key);
    }
}

/// Lock the in-flight map. It only ever holds short, non-blocking critical
/// sections, so a poisoned lock (a panic elsewhere) is safe to keep using.
fn lock_inflight(map: &StdMutex<InflightMap>) -> MutexGuard<'_, InflightMap> {
    map.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Manages per-session `Semaphore` queues and in-flight coalescing channels.
#[derive(Debug)]
pub struct SessionQueueManager {
    max_in_flight: usize,
    coalesce: bool,
    semaphores: Mutex<HashMap<String, Arc<Semaphore>>>,
    /// A std mutex on purpose: [`LeaderGuard`] must be able to unregister the
    /// key from `Drop`, which cannot `.await` an async lock.
    inflight: StdMutex<InflightMap>,
}

impl SessionQueueManager {
    /// Create a queue manager with `max_in_flight` permits per session key.
    #[must_use]
    pub fn new(max_in_flight: usize, coalesce: bool) -> Self {
        Self {
            max_in_flight: max_in_flight.max(1),
            coalesce,
            semaphores: Mutex::new(HashMap::new()),
            inflight: StdMutex::new(HashMap::new()),
        }
    }

    /// Acquire a concurrency permit for `session_key` (e.g. `claude-web:work`).
    pub async fn acquire(&self, session_key: &str) -> OwnedSemaphorePermit {
        let sem = {
            let mut map = self.semaphores.lock().await;
            map.entry(session_key.to_owned())
                .or_insert_with(|| Arc::new(Semaphore::new(self.max_in_flight)))
                .clone()
        };
        sem.acquire_owned()
            .await
            .expect("session semaphore is never closed")
    }

    /// Execute `work` with optional in-flight coalescing on `coalesce_key`.
    ///
    /// When `coalesce` is enabled and an identical `coalesce_key` is already
    /// running, this awaits the leader's result instead of firing a duplicate
    /// upstream call. If the leader is cancelled or panics before producing a
    /// result, one of the waiting callers takes over as the new leader (the
    /// others coalesce onto it) rather than waiting forever.
    pub async fn run_coalesced<F, Fut>(&self, coalesce_key: &str, work: F) -> CoalesceResult
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = CoalesceResult>,
    {
        if !self.coalesce {
            return work().await;
        }

        loop {
            match self.join_or_lead(coalesce_key) {
                Role::Follower(mut rx) => {
                    if let Ok(res) = rx.recv().await {
                        return res;
                    }
                    // The leader went away without a result: go round again.
                }
                Role::Leader(tx) => {
                    let guard = LeaderGuard {
                        inflight: &self.inflight,
                        key: coalesce_key,
                    };
                    let res = work().await;
                    // Unregister before publishing, so a request arriving after
                    // this point starts a fresh execution instead of
                    // subscribing to a channel that has already fired.
                    drop(guard);
                    let _ = tx.send(res.clone());
                    return res;
                }
            }
        }
    }

    /// Subscribe to the running leader for `key`, or register as the leader.
    fn join_or_lead(&self, key: &str) -> Role {
        let mut map = lock_inflight(&self.inflight);
        if let Some(existing) = map.get(key) {
            return Role::Follower(existing.subscribe());
        }
        let (tx, _) = broadcast::channel(4);
        map.insert(key.to_owned(), tx.clone());
        Role::Leader(tx)
    }

    /// Number of keys with a running leader.
    #[cfg(test)]
    fn inflight_len(&self) -> usize {
        lock_inflight(&self.inflight).len()
    }

    /// Number of followers currently waiting on the leader of `key`.
    #[cfg(test)]
    fn follower_count(&self, key: &str) -> usize {
        lock_inflight(&self.inflight)
            .get(key)
            .map_or(0, broadcast::Sender::receiver_count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    #[tokio::test]
    async fn semaphore_caps_concurrent_in_flight_per_session() {
        let mgr = Arc::new(SessionQueueManager::new(1, false));
        let active = Arc::new(AtomicUsize::new(0));
        let max_seen = Arc::new(AtomicUsize::new(0));

        let mut handles = Vec::new();
        for _ in 0..4 {
            let m = Arc::clone(&mgr);
            let a = Arc::clone(&active);
            let mx = Arc::clone(&max_seen);
            handles.push(tokio::spawn(async move {
                let _permit = m.acquire("claude-web:default").await;
                let cur = a.fetch_add(1, Ordering::SeqCst) + 1;
                mx.fetch_max(cur, Ordering::SeqCst);
                tokio::time::sleep(Duration::from_millis(20)).await;
                a.fetch_sub(1, Ordering::SeqCst);
            }));
        }
        for h in handles {
            h.await.expect("task joins");
        }
        assert_eq!(max_seen.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn coalesces_identical_concurrent_requests_into_one_execution() {
        let mgr = Arc::new(SessionQueueManager::new(2, true));
        let calls = Arc::new(AtomicUsize::new(0));

        let mut handles = Vec::new();
        for _ in 0..5 {
            let m = Arc::clone(&mgr);
            let c = Arc::clone(&calls);
            handles.push(tokio::spawn(async move {
                m.run_coalesced("key-1", || async move {
                    c.fetch_add(1, Ordering::SeqCst);
                    tokio::time::sleep(Duration::from_millis(30)).await;
                    Ok(("reply".to_owned(), "claude-web".to_owned()))
                })
                .await
            }));
        }
        for h in handles {
            let res = h.await.expect("join").expect("ok");
            assert_eq!(res.0, "reply");
        }
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(mgr.inflight_len(), 0, "finished work unregisters its key");
    }

    /// Poll until `done` holds, failing the test if it never does.
    async fn wait_until(what: &str, mut done: impl FnMut() -> bool) {
        for _ in 0..500 {
            if done() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
        panic!("timed out waiting for: {what}");
    }

    fn pending_work() -> impl Future<Output = CoalesceResult> {
        std::future::pending()
    }

    async fn panicking_work() -> CoalesceResult {
        panic!("boom")
    }

    #[tokio::test]
    async fn a_cancelled_leader_does_not_poison_its_key() {
        let mgr = Arc::new(SessionQueueManager::new(1, true));

        let leader = tokio::spawn({
            let mgr = Arc::clone(&mgr);
            async move { mgr.run_coalesced("key", pending_work).await }
        });
        wait_until("the leader to register", || mgr.inflight_len() == 1).await;

        // The client disconnects: the handler future is dropped mid-flight.
        leader.abort();
        assert!(leader.await.expect_err("leader was aborted").is_cancelled());
        assert_eq!(mgr.inflight_len(), 0, "the dropped leader unregistered");

        // A later identical request must run its own work, not hang.
        let reply = tokio::time::timeout(
            Duration::from_secs(5),
            mgr.run_coalesced("key", || async {
                Ok(("fresh".to_owned(), "model".to_owned()))
            }),
        )
        .await
        .expect("a request after a cancelled leader must not hang")
        .expect("work succeeds");
        assert_eq!(reply.0, "fresh");
    }

    #[tokio::test]
    async fn a_panicking_leader_does_not_poison_its_key() {
        let mgr = Arc::new(SessionQueueManager::new(1, true));

        let leader = tokio::spawn({
            let mgr = Arc::clone(&mgr);
            async move { mgr.run_coalesced("key", panicking_work).await }
        });
        assert!(leader.await.expect_err("leader panicked").is_panic());
        assert_eq!(mgr.inflight_len(), 0);

        let reply = tokio::time::timeout(
            Duration::from_secs(5),
            mgr.run_coalesced("key", || async {
                Ok(("after panic".to_owned(), "model".to_owned()))
            }),
        )
        .await
        .expect("a request after a panicked leader must not hang")
        .expect("work succeeds");
        assert_eq!(reply.0, "after panic");
    }

    #[tokio::test]
    async fn a_follower_takes_over_when_its_leader_is_cancelled() {
        let mgr = Arc::new(SessionQueueManager::new(1, true));
        let calls = Arc::new(AtomicUsize::new(0));

        let leader = tokio::spawn({
            let mgr = Arc::clone(&mgr);
            async move { mgr.run_coalesced("key", pending_work).await }
        });
        wait_until("the leader to register", || mgr.inflight_len() == 1).await;

        let follower = tokio::spawn({
            let mgr = Arc::clone(&mgr);
            let calls = Arc::clone(&calls);
            async move {
                mgr.run_coalesced("key", || async move {
                    calls.fetch_add(1, Ordering::SeqCst);
                    Ok(("taken over".to_owned(), "model".to_owned()))
                })
                .await
            }
        });
        wait_until("the follower to subscribe", || {
            mgr.follower_count("key") == 1
        })
        .await;

        leader.abort();
        let reply = tokio::time::timeout(Duration::from_secs(5), follower)
            .await
            .expect("the follower must not wait for a dead leader")
            .expect("follower task joins")
            .expect("work succeeds");

        assert_eq!(reply.0, "taken over");
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(mgr.inflight_len(), 0);
    }

    #[tokio::test]
    async fn waiting_followers_coalesce_onto_the_replacement_leader() {
        let mgr = Arc::new(SessionQueueManager::new(1, true));
        let calls = Arc::new(AtomicUsize::new(0));

        let leader = tokio::spawn({
            let mgr = Arc::clone(&mgr);
            async move { mgr.run_coalesced("key", pending_work).await }
        });
        wait_until("the leader to register", || mgr.inflight_len() == 1).await;

        let followers: Vec<_> = (0..3)
            .map(|_| {
                let mgr = Arc::clone(&mgr);
                let calls = Arc::clone(&calls);
                tokio::spawn(async move {
                    mgr.run_coalesced("key", || async move {
                        calls.fetch_add(1, Ordering::SeqCst);
                        tokio::time::sleep(Duration::from_millis(20)).await;
                        Ok(("shared".to_owned(), "model".to_owned()))
                    })
                    .await
                })
            })
            .collect();
        wait_until("all followers to subscribe", || {
            mgr.follower_count("key") == 3
        })
        .await;

        leader.abort();
        for follower in followers {
            let reply = tokio::time::timeout(Duration::from_secs(5), follower)
                .await
                .expect("no follower may hang")
                .expect("follower task joins")
                .expect("work succeeds");
            assert_eq!(reply.0, "shared");
        }
        assert_eq!(
            calls.load(Ordering::SeqCst),
            1,
            "one follower led; the others coalesced onto it"
        );
    }
}
