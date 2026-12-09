//! Per-session concurrency limiter (`Semaphore`) and in-flight request
//! coalescing to protect captured web sessions from burst rate-limits.

use std::collections::HashMap;
use std::future::Future;
use std::sync::Arc;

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

/// Manages per-session `Semaphore` queues and in-flight coalescing channels.
#[derive(Debug)]
pub struct SessionQueueManager {
    max_in_flight: usize,
    coalesce: bool,
    semaphores: Mutex<HashMap<String, Arc<Semaphore>>>,
    inflight: Mutex<InflightMap>,
}

impl SessionQueueManager {
    /// Create a queue manager with `max_in_flight` permits per session key.
    #[must_use]
    pub fn new(max_in_flight: usize, coalesce: bool) -> Self {
        Self {
            max_in_flight: max_in_flight.max(1),
            coalesce,
            semaphores: Mutex::new(HashMap::new()),
            inflight: Mutex::new(HashMap::new()),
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
    /// upstream call.
    pub async fn run_coalesced<F, Fut>(&self, coalesce_key: &str, work: F) -> CoalesceResult
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = CoalesceResult>,
    {
        if !self.coalesce {
            return work().await;
        }

        let mut rx_opt = None;
        let tx_leader = {
            let mut map = self.inflight.lock().await;
            if let Some(existing) = map.get(coalesce_key) {
                rx_opt = Some(existing.subscribe());
                None
            } else {
                let (tx, _) = broadcast::channel(4);
                map.insert(coalesce_key.to_owned(), tx.clone());
                Some(tx)
            }
        };

        if let Some(mut rx) = rx_opt {
            return match rx.recv().await {
                Ok(res) => res,
                Err(_) => work().await,
            };
        }

        let res = work().await;
        if let Some(tx) = tx_leader {
            {
                let mut map = self.inflight.lock().await;
                map.remove(coalesce_key);
            }
            let _ = tx.send(res.clone());
        }
        res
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
    }
}
