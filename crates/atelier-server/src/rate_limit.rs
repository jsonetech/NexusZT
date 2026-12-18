//! In-memory fixed-window rate limiter for the AI routes.
//!
//! One window per key (the authenticated owner) with a fixed policy. The map is
//! bounded: expired windows are swept at most once per window, and when the map
//! is full the oldest window is evicted, so a stream of distinct keys can never
//! grow it without limit.
//!
//! Time is injected through [`RateLimiter::check_at`] in tests, so window
//! behavior is deterministic without sleeping.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

/// Requests allowed per window by default.
pub const DEFAULT_MAX_REQUESTS: u32 = 20;

/// Default window length.
pub const DEFAULT_WINDOW: Duration = Duration::from_secs(60);

/// Hard cap on tracked keys.
pub const MAX_TRACKED_KEYS: usize = 4_096;

/// Fixed-window policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RateLimitPolicy {
    /// Requests allowed inside one window.
    pub max_requests: u32,
    /// Window length.
    pub window: Duration,
}

impl RateLimitPolicy {
    /// Creates a policy, clamping to at least one request and one second.
    pub fn new(max_requests: u32, window: Duration) -> Self {
        Self {
            max_requests: max_requests.max(1),
            window: window.max(Duration::from_secs(1)),
        }
    }
}

impl Default for RateLimitPolicy {
    fn default() -> Self {
        Self {
            max_requests: DEFAULT_MAX_REQUESTS,
            window: DEFAULT_WINDOW,
        }
    }
}

#[derive(Debug)]
struct Window {
    started: Instant,
    count: u32,
}

#[derive(Debug)]
struct Inner {
    entries: HashMap<String, Window>,
    last_cleanup: Instant,
}

/// Thread-safe fixed-window limiter.
#[derive(Debug)]
pub struct RateLimiter {
    policy: RateLimitPolicy,
    inner: Mutex<Inner>,
}

impl RateLimiter {
    /// Creates a limiter with `policy`.
    pub fn new(policy: RateLimitPolicy) -> Self {
        Self {
            policy,
            inner: Mutex::new(Inner {
                entries: HashMap::new(),
                last_cleanup: Instant::now(),
            }),
        }
    }

    /// The active policy.
    pub fn policy(&self) -> RateLimitPolicy {
        self.policy
    }

    /// Counts one request for `key`.
    ///
    /// Returns the number of seconds to wait when the key exhausted its window;
    /// denied requests do not consume budget.
    pub fn check(&self, key: &str) -> Result<(), u64> {
        self.check_at(key, Instant::now())
    }

    fn check_at(&self, key: &str, now: Instant) -> Result<(), u64> {
        let mut inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);

        if now.saturating_duration_since(inner.last_cleanup) >= self.policy.window {
            inner.entries.retain(|_, window| {
                now.saturating_duration_since(window.started) < self.policy.window
            });
            inner.last_cleanup = now;
        }

        match inner.entries.get_mut(key) {
            Some(window) if now.saturating_duration_since(window.started) < self.policy.window => {
                if window.count >= self.policy.max_requests {
                    return Err(retry_after(now, window, self.policy.window));
                }
                window.count += 1;
                Ok(())
            }
            _ => {
                if inner.entries.len() >= MAX_TRACKED_KEYS {
                    evict_oldest(&mut inner.entries);
                }
                inner.entries.insert(
                    key.to_string(),
                    Window {
                        started: now,
                        count: 1,
                    },
                );
                Ok(())
            }
        }
    }
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self::new(RateLimitPolicy::default())
    }
}

/// Seconds until the window frees up, rounded up and at least one.
fn retry_after(now: Instant, window: &Window, length: Duration) -> u64 {
    let elapsed = now.saturating_duration_since(window.started);
    let remaining = length.saturating_sub(elapsed);
    let millis = remaining.as_millis();
    u64::try_from(millis.div_ceil(1000))
        .unwrap_or(u64::MAX)
        .max(1)
}

/// Drops the window that started first.
fn evict_oldest(entries: &mut HashMap<String, Window>) {
    if let Some(oldest) = entries
        .iter()
        .min_by_key(|(_, window)| window.started)
        .map(|(key, _)| key.clone())
    {
        entries.remove(&oldest);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limiter(max_requests: u32) -> RateLimiter {
        RateLimiter::new(RateLimitPolicy::new(max_requests, Duration::from_secs(60)))
    }

    #[test]
    fn a_key_is_limited_after_its_budget_and_recovers_after_the_window() {
        let limiter = limiter(2);
        let start = Instant::now();
        assert_eq!(limiter.check_at("owner", start), Ok(()));
        assert_eq!(
            limiter.check_at("owner", start + Duration::from_secs(1)),
            Ok(())
        );
        let retry = limiter
            .check_at("owner", start + Duration::from_secs(2))
            .unwrap_err();
        assert_eq!(retry, 58);
        // Denied requests do not consume budget, and the next window resets.
        assert!(limiter
            .check_at("owner", start + Duration::from_secs(60))
            .is_ok());
    }

    #[test]
    fn keys_are_independent() {
        let limiter = limiter(1);
        let start = Instant::now();
        assert_eq!(limiter.check_at("a", start), Ok(()));
        assert!(limiter.check_at("a", start).is_err());
        assert_eq!(limiter.check_at("b", start), Ok(()));
    }

    #[test]
    fn retry_after_rounds_up_and_is_at_least_one() {
        let limiter = limiter(1);
        let start = Instant::now();
        assert_eq!(limiter.check_at("owner", start), Ok(()));
        assert_eq!(
            limiter
                .check_at("owner", start + Duration::from_millis(59_500))
                .unwrap_err(),
            1
        );
        assert_eq!(
            limiter
                .check_at("owner", start + Duration::from_millis(500))
                .unwrap_err(),
            60
        );
    }

    #[test]
    fn expired_windows_are_swept() {
        let limiter = limiter(1);
        let start = Instant::now();
        for index in 0..100 {
            assert!(limiter.check_at(&format!("key-{index}"), start).is_ok());
        }
        assert_eq!(limiter.inner.lock().unwrap().entries.len(), 100);
        // A check after the window sweeps every expired entry first.
        assert!(limiter
            .check_at("fresh", start + Duration::from_secs(61))
            .is_ok());
        assert_eq!(limiter.inner.lock().unwrap().entries.len(), 1);
    }

    #[test]
    fn the_map_is_capped_by_evicting_the_oldest_window() {
        let limiter = limiter(1);
        let start = Instant::now();
        for index in 0..(MAX_TRACKED_KEYS + 10) {
            // Sub-second spacing keeps every window alive (window is 60s)
            // while making the oldest entry deterministic.
            let now = start + Duration::from_millis(index as u64);
            assert!(limiter.check_at(&format!("key-{index}"), now).is_ok());
        }
        let inner = limiter.inner.lock().unwrap();
        assert!(inner.entries.len() <= MAX_TRACKED_KEYS);
        assert!(!inner.entries.contains_key("key-0"));
        assert!(inner
            .entries
            .contains_key(&format!("key-{}", MAX_TRACKED_KEYS + 9)));
    }

    #[test]
    fn the_policy_is_clamped_to_a_usable_window() {
        let policy = RateLimitPolicy::new(0, Duration::ZERO);
        assert_eq!(policy.max_requests, 1);
        assert_eq!(policy.window, Duration::from_secs(1));
    }
}
