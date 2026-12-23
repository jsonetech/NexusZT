//! The gateway's fixed-window rate limiters.
//!
//! The windows live in memory instead of in the authentication database: the
//! limited routes must keep answering - and stay limited - when the auth store
//! is unavailable, and each has an obvious key without a user lookup.
//!
//! - **The public verifier** (`POST /v1/verify`): the policy mirrors the login
//!   limiter (five attempts per fifteen minutes), keyed by the client address,
//!   resolved like login's (`peer`, or `X-Forwarded-For` behind a configured
//!   trusted proxy).
//! - **The batch seal** (`POST /v1/records/batch`): [`BATCH_MAX_PER_WINDOW`]
//!   batches per [`BATCH_WINDOW_SECS`], keyed by the authenticated tenant (a
//!   machine key belongs to one tenant, and the address of a machine says
//!   nothing about who pays for the seals).
//!
//! [`VerifyRateLimiter`] is the one implementation both use; the name is the
//! first route it served.

use std::collections::HashMap;
use std::sync::Mutex;

/// Attempts allowed per window (the login policy).
pub const VERIFY_MAX_ATTEMPTS: u32 = 5;
/// Length of the window, in seconds (the login window).
pub const VERIFY_WINDOW_SECS: u64 = 15 * 60;
/// Batches allowed per window per tenant (an initial parameter, like every
/// quota: recalibrate with measurements).
pub const BATCH_MAX_PER_WINDOW: u32 = 60;
/// Length of the batch window, in seconds.
pub const BATCH_WINDOW_SECS: u64 = 60;

impl VerifyRateLimiter {
    /// The batch route's limiter: [`BATCH_MAX_PER_WINDOW`] per
    /// [`BATCH_WINDOW_SECS`].
    #[must_use]
    pub fn for_batches() -> Self {
        Self::new(BATCH_MAX_PER_WINDOW, BATCH_WINDOW_SECS)
    }
}
/// Windows kept before expired ones are dropped. A public route sees many
/// addresses; the cap keeps a hostile spray from growing the map without
/// bound (a full map is cleared, which is the worst case of a best-effort
/// limiter, never a correctness claim).
const MAX_WINDOWS: usize = 10_000;

#[derive(Debug, Clone, Copy)]
struct Window {
    start: u64,
    count: u32,
}

/// Counts attempts per key in fixed windows.
#[derive(Debug)]
pub struct VerifyRateLimiter {
    max_attempts: u32,
    window_secs: u64,
    windows: Mutex<HashMap<String, Window>>,
}

impl Default for VerifyRateLimiter {
    fn default() -> Self {
        Self::new(VERIFY_MAX_ATTEMPTS, VERIFY_WINDOW_SECS)
    }
}

impl VerifyRateLimiter {
    /// A limiter admitting `max_attempts` per `window_secs`-long window.
    #[must_use]
    pub fn new(max_attempts: u32, window_secs: u64) -> Self {
        Self {
            max_attempts,
            window_secs,
            windows: Mutex::new(HashMap::new()),
        }
    }

    /// Counts one attempt for `key` at `now_secs`.
    ///
    /// Returns `Err(retry_after_secs)` when the window is exhausted. A refused
    /// attempt is not counted, so retrying does not extend the caller's own
    /// lockout.
    ///
    /// # Errors
    ///
    /// `Err(retry_after)` when `key` already used `max_attempts` inside the
    /// current window.
    pub fn allow(&self, key: &str, now_secs: u64) -> Result<(), u64> {
        let mut windows = self
            .windows
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if windows.len() >= MAX_WINDOWS {
            windows.retain(|_, window| now_secs.saturating_sub(window.start) < self.window_secs);
            if windows.len() >= MAX_WINDOWS {
                windows.clear();
            }
        }
        let window = windows.entry(key.to_owned()).or_insert(Window {
            start: now_secs,
            count: 0,
        });
        let elapsed = now_secs.saturating_sub(window.start);
        if elapsed >= self.window_secs {
            *window = Window {
                start: now_secs,
                count: 0,
            };
        }
        if window.count >= self.max_attempts {
            return Err((self.window_secs - elapsed).max(1));
        }
        window.count += 1;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: u64 = 1_781_222_400;

    #[test]
    fn the_sixth_attempt_inside_the_window_waits_for_its_end() {
        let limiter = VerifyRateLimiter::default();
        for _ in 0..VERIFY_MAX_ATTEMPTS {
            assert_eq!(limiter.allow("203.0.113.9", START), Ok(()));
        }
        assert_eq!(limiter.allow("203.0.113.9", START), Err(VERIFY_WINDOW_SECS));
        assert_eq!(
            limiter.allow("203.0.113.9", START + 60),
            Err(VERIFY_WINDOW_SECS - 60),
            "a refused attempt does not extend the window"
        );
        // Another address has its own window; the end of the window starts over.
        assert_eq!(limiter.allow("10.0.0.1", START), Ok(()));
        assert_eq!(
            limiter.allow("203.0.113.9", START + VERIFY_WINDOW_SECS),
            Ok(())
        );
    }

    #[test]
    fn the_policy_is_the_login_one() {
        assert_eq!(VERIFY_MAX_ATTEMPTS, 5);
        assert_eq!(VERIFY_WINDOW_SECS, 15 * 60);
    }
}
