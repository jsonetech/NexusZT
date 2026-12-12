//! Token budget enforcement for `nexus-agent`.
//!
//! A user may use `max_tokens_per_user` tokens per window (or, with no window,
//! until the process restarts). A request first *reserves* its estimated prompt
//! tokens with [`BudgetGuard::reserve`]. The returned [`Reservation`] is
//! refunded when it is dropped, so a request that fails, times out or is
//! abandoned by its client costs nothing; once a request was answered,
//! [`Reservation::commit`] keeps the reservation and charges the reply on top.
//!
//! # Users are labels, not identities
//!
//! The gateway authenticates with one shared token, so the user of a request is
//! only the name the caller chose. A caller that names a new user for every
//! request never meets the per-user allowance. What does hold is the optional
//! ceiling over *all* users together ([`BudgetGuard::with_total_ceiling`]): it
//! counts every request whatever user it names, and forgetting a user (see
//! [`BudgetGuard::with_max_tracked_users`]) does not give its tokens back.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use nexus_core::config::BudgetConfig;

use crate::AgentError;

type UsageTable = HashMap<String, Usage>;

/// Consumption in one window.
#[derive(Debug, Clone, Copy)]
struct Usage {
    used: u64,
    window_start: Instant,
}

/// Everything the guard counts. One lock covers all of it, so a request is
/// checked against, and charged to, its user and the ceiling together.
#[derive(Debug, Default)]
struct Ledger {
    users: UsageTable,
    /// All users together; `None` until the first charge.
    total: Option<Usage>,
}

/// Enforces token budgets across agent invocations.
#[derive(Debug)]
pub struct BudgetGuard {
    max_tokens_per_user: u64,
    /// `None`: no ceiling over all users together.
    max_tokens_total: Option<u64>,
    /// `None`: the allowances never reset.
    window: Option<Duration>,
    max_tracked_users: usize,
    usage: Mutex<Ledger>,
}

impl BudgetGuard {
    /// Create a [`BudgetGuard`] with a `max_tokens_per_user` allowance that
    /// never resets and no ceiling over all users. Add a reset with
    /// [`with_window`](Self::with_window) and a ceiling with
    /// [`with_total_ceiling`](Self::with_total_ceiling).
    #[must_use]
    pub fn new(max_tokens_per_user: u64) -> Self {
        Self {
            max_tokens_per_user,
            max_tokens_total: None,
            window: None,
            max_tracked_users: BudgetConfig::default().max_tracked_users.max(1),
            usage: Mutex::new(Ledger::default()),
        }
    }

    /// Create a [`BudgetGuard`] from the `[budget]` configuration section.
    #[must_use]
    pub fn from_config(config: &BudgetConfig) -> Self {
        Self::new(config.max_tokens_per_user)
            .with_total_ceiling(config.max_tokens_total)
            .with_window(Duration::from_secs(config.window_secs))
            .with_max_tracked_users(config.max_tracked_users)
    }

    /// Reset each allowance `window` after its first charge in it. A zero
    /// `window` means the allowances never reset.
    #[must_use]
    pub fn with_window(mut self, window: Duration) -> Self {
        self.window = (!window.is_zero()).then_some(window);
        self
    }

    /// Also limit what *all* users together may use per window to
    /// `max_tokens_total`, whatever users the requests name. A zero ceiling
    /// means there is none.
    #[must_use]
    pub fn with_total_ceiling(mut self, max_tokens_total: u64) -> Self {
        self.max_tokens_total = (max_tokens_total > 0).then_some(max_tokens_total);
        self
    }

    /// Limit how many distinct users are tracked at once (at least one). When
    /// the table is full, users with nothing charged and windows that already
    /// ended are dropped first, then the user whose window started longest ago.
    /// What a dropped user had used still counts towards the ceiling.
    #[must_use]
    pub fn with_max_tracked_users(mut self, max_tracked_users: usize) -> Self {
        self.max_tracked_users = max_tracked_users.max(1);
        self
    }

    /// Reserve `estimated_tokens` for `user_id`.
    ///
    /// The tokens are held until the returned [`Reservation`] is committed or
    /// dropped (which refunds them).
    ///
    /// # Errors
    ///
    /// Returns [`AgentError::BudgetExceeded`] if the reservation would take the
    /// user over their allowance for the current window, and
    /// [`AgentError::TotalBudgetExceeded`] if it would take all users together
    /// over the ceiling (the user's own allowance is checked first). Nothing is
    /// charged then.
    pub fn reserve(
        &self,
        user_id: &str,
        estimated_tokens: u64,
    ) -> Result<Reservation<'_>, AgentError> {
        self.reserve_at(user_id, estimated_tokens, Instant::now())
    }

    /// Remaining token budget for `user_id` in their current window (their
    /// own allowance; the ceiling over all users is not part of it).
    #[must_use]
    pub fn remaining(&self, user_id: &str) -> u64 {
        self.remaining_at(user_id, Instant::now())
    }

    fn reserve_at(
        &self,
        user_id: &str,
        estimated_tokens: u64,
        now: Instant,
    ) -> Result<Reservation<'_>, AgentError> {
        let mut ledger = self.lock();

        // A user with no entry, or whose window has ended, starts a new window.
        let current = match ledger.users.get(user_id) {
            Some(usage) if !self.is_expired(usage, now) => *usage,
            _ => Usage {
                used: 0,
                window_start: now,
            },
        };
        let next = current.used.saturating_add(estimated_tokens);
        if next > self.max_tokens_per_user {
            // Waiting for the allowance to reset helps only if the request would
            // then also fit under the ceiling.
            let fits_ceiling = self
                .max_tokens_total
                .is_none_or(|max_total| estimated_tokens <= max_total);
            return Err(AgentError::BudgetExceeded {
                max: self.max_tokens_per_user,
                requested: next,
                retry_after_secs: self
                    .retry_after_secs(&current, estimated_tokens, self.max_tokens_per_user, now)
                    .filter(|_| fits_ceiling),
            });
        }

        // All users together have their own window, which starts at the first
        // charge in it whoever made it.
        let total = match ledger.total {
            Some(usage) if !self.is_expired(&usage, now) => usage,
            _ => Usage {
                used: 0,
                window_start: now,
            },
        };
        let total_next = total.used.saturating_add(estimated_tokens);
        if let Some(max_total) = self.max_tokens_total {
            if total_next > max_total {
                return Err(AgentError::TotalBudgetExceeded {
                    retry_after_secs: self.retry_after_secs(
                        &total,
                        estimated_tokens,
                        max_total,
                        now,
                    ),
                });
            }
        }

        let updated = Usage {
            used: next,
            window_start: current.window_start,
        };
        if let Some(usage) = ledger.users.get_mut(user_id) {
            *usage = updated;
        } else {
            if ledger.users.len() >= self.max_tracked_users {
                self.make_room(&mut ledger.users, now);
            }
            ledger.users.insert(user_id.to_owned(), updated);
        }
        ledger.total = Some(Usage {
            used: total_next,
            window_start: total.window_start,
        });
        Ok(Reservation {
            guard: self,
            user_id: user_id.to_owned(),
            tokens: estimated_tokens,
            windows: Windows {
                user: current.window_start,
                total: total.window_start,
            },
            settled: false,
        })
    }

    fn remaining_at(&self, user_id: &str, now: Instant) -> u64 {
        let ledger = self.lock();
        let used = ledger
            .users
            .get(user_id)
            .filter(|usage| !self.is_expired(usage, now))
            .map_or(0, |usage| usage.used);
        self.max_tokens_per_user.saturating_sub(used)
    }

    /// Whether `usage`'s window has ended. Such an entry is equivalent to no
    /// entry at all.
    fn is_expired(&self, usage: &Usage, now: Instant) -> bool {
        self.window.is_some_and(|window| {
            usage
                .window_start
                .checked_add(window)
                .is_some_and(|end| end <= now)
        })
    }

    /// Seconds until a request of `estimated_tokens` could succeed again under
    /// an allowance of `max`, or `None` when waiting would not help (no window,
    /// or the request alone is larger than the whole allowance).
    fn retry_after_secs(
        &self,
        current: &Usage,
        estimated_tokens: u64,
        max: u64,
        now: Instant,
    ) -> Option<u64> {
        if estimated_tokens > max {
            return None;
        }
        let window_end = current.window_start.checked_add(self.window?)?;
        // The window is still open (`current` was not expired), so the wait is
        // positive; rounding it up means it is never advertised as zero seconds.
        let wait = window_end.saturating_duration_since(now);
        Some(wait.as_secs() + u64::from(wait.subsec_nanos() > 0))
    }

    /// Free one slot in a full table: forget users with nothing charged and
    /// windows that already ended (both are the same as no entry), and if that
    /// is not enough, the user whose window began first.
    fn make_room(&self, table: &mut UsageTable, now: Instant) {
        table.retain(|_, usage| usage.used > 0 && !self.is_expired(usage, now));
        if table.len() < self.max_tracked_users {
            return;
        }
        let oldest = table
            .iter()
            .min_by_key(|(_, usage)| usage.window_start)
            .map(|(user_id, _)| user_id.clone());
        if let Some(user_id) = oldest {
            table.remove(&user_id);
        }
    }

    /// Apply `change` to the user's usage and to the total, each provided it is
    /// still in the window the change belongs to (a window that ended, or a
    /// user that was evicted, took the reservation with it).
    fn adjust(&self, user_id: &str, windows: Windows, change: impl Fn(u64) -> u64) {
        let mut ledger = self.lock();
        if let Some(usage) = ledger.users.get_mut(user_id) {
            if usage.window_start == windows.user {
                usage.used = change(usage.used);
            }
        }
        if let Some(total) = ledger.total.as_mut() {
            if total.window_start == windows.total {
                total.used = change(total.used);
            }
        }
    }

    fn lock(&self) -> MutexGuard<'_, Ledger> {
        self.usage.lock().unwrap_or_else(PoisonError::into_inner)
    }

    #[cfg(test)]
    fn tracked_users(&self) -> usize {
        self.lock().users.len()
    }

    /// Tokens charged to all users together in the window `now` falls in.
    #[cfg(test)]
    fn total_used_at(&self, now: Instant) -> u64 {
        self.lock()
            .total
            .filter(|usage| !self.is_expired(usage, now))
            .map_or(0, |usage| usage.used)
    }
}

/// The windows a reservation was made in: its user's and the total's.
#[derive(Debug, Clone, Copy)]
struct Windows {
    user: Instant,
    total: Instant,
}

/// Tokens held against one user's budget (and the ceiling) for one in-flight
/// request.
///
/// Dropping a reservation gives the tokens back, so an error, a timeout or a
/// disconnected client never costs the user budget. Call
/// [`commit`](Self::commit) once the request was answered to keep them.
#[derive(Debug)]
#[must_use = "a reservation that is dropped immediately is refunded immediately"]
pub struct Reservation<'a> {
    guard: &'a BudgetGuard,
    user_id: String,
    tokens: u64,
    windows: Windows,
    settled: bool,
}

impl Reservation<'_> {
    /// Tokens that were reserved.
    #[must_use]
    pub fn tokens(&self) -> u64 {
        self.tokens
    }

    /// Keep the reservation and charge `extra_tokens` on top of it (the reply).
    pub fn commit(mut self, extra_tokens: u64) {
        self.settled = true;
        self.guard.adjust(&self.user_id, self.windows, |used| {
            used.saturating_add(extra_tokens)
        });
    }

    /// Give the reserved tokens back: the request cost nothing.
    pub fn release(self) {
        // Dropping an unsettled reservation is the refund.
    }
}

impl Drop for Reservation<'_> {
    fn drop(&mut self) {
        if !self.settled {
            self.guard.adjust(&self.user_id, self.windows, |used| {
                used.saturating_sub(self.tokens)
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    const MINUTE: Duration = Duration::from_secs(60);

    fn exceeded(err: AgentError) -> (u64, u64, Option<u64>) {
        match err {
            AgentError::BudgetExceeded {
                max,
                requested,
                retry_after_secs,
            } => (max, requested, retry_after_secs),
            other => panic!("expected BudgetExceeded, got {other:?}"),
        }
    }

    /// The retry hint of a refusal because all users together hit the ceiling.
    fn ceiling_hit(err: AgentError) -> Option<u64> {
        match err {
            AgentError::TotalBudgetExceeded { retry_after_secs } => retry_after_secs,
            other => panic!("expected TotalBudgetExceeded, got {other:?}"),
        }
    }

    #[test]
    fn a_reservation_is_charged_and_reported_as_used() {
        let guard = BudgetGuard::new(100);
        let reservation = guard.reserve("alice", 30).expect("within budget");
        assert_eq!(reservation.tokens(), 30);
        assert_eq!(guard.remaining("alice"), 70);
        reservation.commit(0);
        assert_eq!(guard.remaining("alice"), 70);
    }

    #[test]
    fn dropping_a_reservation_refunds_it() {
        let guard = BudgetGuard::new(100);
        drop(guard.reserve("alice", 30).expect("within budget"));
        assert_eq!(guard.remaining("alice"), 100);
    }

    #[test]
    fn releasing_a_reservation_refunds_it() {
        let guard = BudgetGuard::new(100);
        guard.reserve("alice", 30).expect("within budget").release();
        assert_eq!(guard.remaining("alice"), 100);
    }

    #[test]
    fn committing_charges_the_reply_on_top_of_the_prompt() {
        let guard = BudgetGuard::new(100);
        guard
            .reserve("alice", 30)
            .expect("within budget")
            .commit(20);
        assert_eq!(guard.remaining("alice"), 50);
    }

    #[test]
    fn a_request_over_the_allowance_is_rejected_and_not_charged() {
        let guard = BudgetGuard::new(100);
        guard.reserve("alice", 80).expect("within budget").commit(0);

        let err = guard.reserve("alice", 30).expect_err("over budget");
        assert_eq!(exceeded(err), (100, 110, None), "no window, no retry hint");
        assert_eq!(guard.remaining("alice"), 20);
    }

    #[test]
    fn a_reply_can_overdraw_so_the_next_request_is_refused() {
        let guard = BudgetGuard::new(100);
        guard
            .reserve("alice", 90)
            .expect("within budget")
            .commit(50);
        assert_eq!(guard.remaining("alice"), 0);
        assert!(guard.reserve("alice", 1).is_err());
    }

    #[test]
    fn budgets_are_tracked_per_user() {
        let guard = BudgetGuard::new(100);
        guard
            .reserve("alice", 100)
            .expect("within budget")
            .commit(0);
        assert_eq!(guard.remaining("alice"), 0);
        assert_eq!(guard.remaining("bob"), 100);
        guard
            .reserve("bob", 100)
            .expect("bob has his own allowance")
            .commit(0);
    }

    #[test]
    fn the_allowance_resets_when_the_window_ends() {
        let guard = BudgetGuard::new(100).with_window(MINUTE);
        let start = Instant::now();
        guard
            .reserve_at("alice", 100, start)
            .expect("within budget")
            .commit(0);

        let err = guard
            .reserve_at("alice", 1, start + Duration::from_secs(30))
            .expect_err("still inside the window");
        assert_eq!(exceeded(err), (100, 101, Some(30)));
        assert_eq!(
            guard.remaining_at("alice", start + Duration::from_secs(30)),
            0
        );

        let later = start + MINUTE + Duration::from_secs(1);
        assert_eq!(guard.remaining_at("alice", later), 100);
        let fresh = guard
            .reserve_at("alice", 40, later)
            .expect("a new window has started");
        assert_eq!(guard.remaining_at("alice", later), 60);
        fresh.commit(0);
    }

    #[test]
    fn the_retry_hint_rounds_up_and_is_never_zero() {
        let guard = BudgetGuard::new(10).with_window(MINUTE);
        let start = Instant::now();
        guard
            .reserve_at("alice", 10, start)
            .expect("within budget")
            .commit(0);

        let almost_over = start + Duration::from_millis(59_500);
        let err = guard
            .reserve_at("alice", 1, almost_over)
            .expect_err("the window has half a second left");
        assert_eq!(exceeded(err).2, Some(1));

        let err = guard
            .reserve_at("alice", 1, start + Duration::from_millis(1500))
            .expect_err("still inside the window");
        assert_eq!(exceeded(err).2, Some(59), "58.5 seconds left rounds up");
    }

    #[test]
    fn a_request_larger_than_the_whole_allowance_gets_no_retry_hint() {
        let guard = BudgetGuard::new(100).with_window(MINUTE);
        let start = Instant::now();

        let err = guard
            .reserve_at("alice", 150, start)
            .expect_err("can never fit");
        assert_eq!(exceeded(err), (100, 150, None));
        assert_eq!(guard.tracked_users(), 0, "a rejected user is not tracked");

        guard
            .reserve_at("alice", 10, start)
            .expect("within budget")
            .commit(0);
        let err = guard
            .reserve_at("alice", 150, start)
            .expect_err("can never fit");
        assert_eq!(exceeded(err).2, None);
    }

    #[test]
    fn a_zero_window_means_the_allowance_never_resets() {
        let guard = BudgetGuard::new(100).with_window(Duration::ZERO);
        let start = Instant::now();
        guard
            .reserve_at("alice", 100, start)
            .expect("within budget")
            .commit(0);
        let much_later = start + Duration::from_secs(365 * 24 * 3600);
        assert!(guard.reserve_at("alice", 1, much_later).is_err());
    }

    #[test]
    fn an_enormous_window_does_not_overflow() {
        let guard = BudgetGuard::new(100).with_window(Duration::from_secs(u64::MAX));
        let start = Instant::now();
        guard
            .reserve_at("alice", 100, start)
            .expect("within budget")
            .commit(0);
        let err = guard
            .reserve_at("alice", 1, start + MINUTE)
            .expect_err("the window never ends in practice");
        assert_eq!(exceeded(err).2, None);
    }

    #[test]
    fn a_refund_after_the_window_rolled_over_is_ignored() {
        let guard = BudgetGuard::new(100).with_window(MINUTE);
        let start = Instant::now();
        let stale = guard.reserve_at("alice", 40, start).expect("within budget");

        // The window ends while `stale` is still in flight; a new one begins.
        let later = start + MINUTE + Duration::from_secs(1);
        guard
            .reserve_at("alice", 10, later)
            .expect("a new window has started")
            .commit(0);

        // Refunding the old window's tokens must not touch the new window.
        drop(stale);
        assert_eq!(guard.remaining_at("alice", later), 90);
    }

    #[test]
    fn the_table_is_bounded_and_forgets_the_oldest_window_first() {
        let guard = BudgetGuard::new(100).with_max_tracked_users(2);
        let start = Instant::now();
        for (offset, user) in [(0, "a"), (1, "b"), (2, "c")] {
            guard
                .reserve_at(user, 10, start + Duration::from_secs(offset))
                .expect("within budget")
                .commit(0);
        }

        assert_eq!(guard.tracked_users(), 2);
        let now = start + Duration::from_secs(3);
        assert_eq!(guard.remaining_at("a", now), 100, "a was forgotten");
        assert_eq!(guard.remaining_at("b", now), 90);
        assert_eq!(guard.remaining_at("c", now), 90);
    }

    #[test]
    fn users_with_nothing_charged_are_dropped_before_anyone_is_evicted() {
        let guard = BudgetGuard::new(100).with_max_tracked_users(2);
        let start = Instant::now();
        // a's only request failed, so a has nothing charged.
        drop(guard.reserve_at("a", 10, start).expect("within budget"));
        guard
            .reserve_at("b", 10, start + Duration::from_secs(1))
            .expect("within budget")
            .commit(0);

        let now = start + Duration::from_secs(2);
        guard.reserve_at("c", 10, now).expect("ok").commit(0);

        assert_eq!(guard.tracked_users(), 2);
        assert_eq!(guard.remaining_at("b", now), 90, "b kept its usage");
        assert_eq!(guard.remaining_at("c", now), 90);
    }

    #[test]
    fn a_reply_is_still_charged_after_a_concurrent_refund_emptied_the_entry() {
        let guard = BudgetGuard::new(100);
        // An empty prompt reserves nothing; another request refunds meanwhile.
        let empty_prompt = guard.reserve("alice", 0).expect("within budget");
        drop(guard.reserve("alice", 10).expect("within budget"));

        empty_prompt.commit(5);
        assert_eq!(guard.remaining("alice"), 95);
    }

    #[test]
    fn windows_that_already_ended_are_dropped_before_anyone_is_evicted() {
        let guard = BudgetGuard::new(100)
            .with_window(MINUTE)
            .with_max_tracked_users(2);
        let start = Instant::now();
        guard.reserve_at("a", 10, start).expect("ok").commit(0);
        guard
            .reserve_at("b", 10, start + Duration::from_secs(50))
            .expect("ok")
            .commit(0);

        // a's window has ended by now, b's has not: only a goes.
        let now = start + Duration::from_secs(70);
        guard.reserve_at("c", 10, now).expect("ok").commit(0);

        assert_eq!(guard.tracked_users(), 2);
        assert_eq!(guard.remaining_at("b", now), 90, "b kept its usage");
        assert_eq!(guard.remaining_at("c", now), 90);
    }

    #[test]
    fn used_tokens_saturate_instead_of_overflowing() {
        let guard = BudgetGuard::new(u64::MAX);
        guard
            .reserve("alice", 10)
            .expect("within budget")
            .commit(u64::MAX);
        assert_eq!(guard.remaining("alice"), 0);
    }

    #[test]
    fn the_ceiling_saturates_instead_of_overflowing() {
        let guard = BudgetGuard::new(u64::MAX).with_total_ceiling(u64::MAX - 5);
        guard.reserve("alice", 10).expect("ok").commit(u64::MAX);
        // Wrapping around would count this as 9 tokens used.
        assert!(matches!(
            guard.reserve("bob", 10),
            Err(AgentError::TotalBudgetExceeded { .. })
        ));
    }

    #[test]
    fn a_poisoned_lock_does_not_stop_the_guard() {
        let guard = Arc::new(BudgetGuard::new(100));
        let poisoner = Arc::clone(&guard);
        let joined = std::thread::spawn(move || {
            let _table = poisoner.usage.lock().expect("lock");
            panic!("poison the lock");
        })
        .join();
        assert!(joined.is_err());

        guard.reserve("alice", 10).expect("still usable").commit(0);
        assert_eq!(guard.remaining("alice"), 90);
    }

    #[test]
    fn concurrent_reservations_never_exceed_the_allowance() {
        let guard = Arc::new(BudgetGuard::new(500));
        let threads: Vec<_> = (0..8)
            .map(|_| {
                let guard = Arc::clone(&guard);
                std::thread::spawn(move || {
                    (0..100)
                        .filter(|_| match guard.reserve("alice", 1) {
                            Ok(reservation) => {
                                reservation.commit(0);
                                true
                            }
                            Err(_) => false,
                        })
                        .count()
                })
            })
            .collect();
        let granted: usize = threads
            .into_iter()
            .map(|thread| thread.join().expect("thread joins"))
            .sum();

        assert_eq!(granted, 500);
        assert_eq!(guard.remaining("alice"), 0);
    }

    // ---- the ceiling over all users together

    #[test]
    fn the_ceiling_is_shared_by_all_users() {
        let guard = BudgetGuard::new(100).with_total_ceiling(100);
        guard.reserve("alice", 60).expect("within both").commit(0);

        // Bob is far inside his own allowance, but the users together are not.
        let err = guard.reserve("bob", 60).expect_err("over the ceiling");
        assert_eq!(ceiling_hit(err), None, "no window, no retry hint");
        guard
            .reserve("bob", 40)
            .expect("exactly the rest")
            .commit(0);

        let err = guard
            .reserve("carol", 1)
            .expect_err("the ceiling is used up");
        assert_eq!(ceiling_hit(err), None);
    }

    #[test]
    fn a_caller_that_names_a_new_user_each_time_still_meets_the_ceiling() {
        let guard = BudgetGuard::new(100).with_total_ceiling(250);
        let granted = (0..10)
            .filter(|n| match guard.reserve(&format!("user-{n}"), 100) {
                Ok(reservation) => {
                    reservation.commit(0);
                    true
                }
                Err(err) => {
                    assert!(matches!(err, AgentError::TotalBudgetExceeded { .. }));
                    false
                }
            })
            .count();
        assert_eq!(granted, 2, "250 tokens buy two requests of 100");
    }

    #[test]
    fn without_a_ceiling_new_users_are_not_limited_together() {
        let guard = BudgetGuard::new(100);
        for n in 0..50 {
            guard
                .reserve(&format!("user-{n}"), 100)
                .expect("each user has an allowance")
                .commit(0);
        }
        let zero = BudgetGuard::new(100).with_total_ceiling(0);
        for n in 0..50 {
            zero.reserve(&format!("user-{n}"), 100)
                .expect("a zero ceiling is no ceiling")
                .commit(0);
        }
    }

    #[test]
    fn a_users_own_allowance_is_reported_first() {
        let guard = BudgetGuard::new(50).with_total_ceiling(60);
        guard.reserve("alice", 50).expect("ok").commit(0);
        // 70 is over alice's 50 and over the ceiling's 60: alice hears about hers.
        let err = guard.reserve("alice", 20).expect_err("over both");
        assert_eq!(exceeded(err), (50, 70, None));
    }

    #[test]
    fn a_refused_request_is_charged_to_neither() {
        let guard = BudgetGuard::new(100).with_total_ceiling(100);
        let now = Instant::now();
        guard.reserve_at("alice", 70, now).expect("ok").commit(0);

        guard
            .reserve_at("bob", 50, now)
            .expect_err("over the ceiling");
        guard
            .reserve_at("alice", 200, now)
            .expect_err("over her allowance");

        assert_eq!(guard.total_used_at(now), 70);
        assert_eq!(guard.remaining_at("bob", now), 100, "bob was not charged");
        assert_eq!(guard.remaining_at("alice", now), 30);
        assert_eq!(guard.tracked_users(), 1, "a refused user is not tracked");
    }

    #[test]
    fn a_refund_gives_the_tokens_back_to_the_ceiling_too() {
        let guard = BudgetGuard::new(100).with_total_ceiling(100);
        let now = Instant::now();
        drop(guard.reserve_at("alice", 80, now).expect("ok"));
        assert_eq!(guard.total_used_at(now), 0);
        guard
            .reserve_at("bob", 100, now)
            .expect("alice's refunded tokens are free again")
            .commit(0);
    }

    #[test]
    fn a_reply_is_charged_to_the_ceiling_too() {
        let guard = BudgetGuard::new(1000).with_total_ceiling(100);
        let now = Instant::now();
        guard.reserve_at("alice", 30, now).expect("ok").commit(50);
        assert_eq!(guard.total_used_at(now), 80);
        guard
            .reserve_at("bob", 20, now)
            .expect("exactly the rest")
            .commit(0);
        assert!(guard.reserve_at("bob", 1, now).is_err());
    }

    #[test]
    fn forgetting_a_user_does_not_give_their_tokens_back() {
        let guard = BudgetGuard::new(100)
            .with_total_ceiling(100)
            .with_max_tracked_users(1);
        let start = Instant::now();
        guard.reserve_at("a", 60, start).expect("ok").commit(0);
        // b takes a's only slot: a is forgotten and would start from a full allowance.
        let later = start + Duration::from_secs(1);
        guard.reserve_at("b", 40, later).expect("ok").commit(0);
        assert_eq!(guard.tracked_users(), 1);
        assert_eq!(guard.remaining_at("a", later), 100);

        let err = guard
            .reserve_at("a", 10, later)
            .expect_err("the ceiling remembers a");
        assert_eq!(ceiling_hit(err), None);
    }

    #[test]
    fn the_ceiling_resets_with_its_own_window() {
        let guard = BudgetGuard::new(100)
            .with_total_ceiling(100)
            .with_window(MINUTE);
        let start = Instant::now();
        guard.reserve_at("alice", 60, start).expect("ok").commit(0);
        // Bob's window begins 30 s later, the ceiling's began with alice's charge.
        let bob_start = start + Duration::from_secs(30);
        guard
            .reserve_at("bob", 40, bob_start)
            .expect("ok")
            .commit(0);

        let err = guard
            .reserve_at("carol", 1, start + Duration::from_secs(40))
            .expect_err("the ceiling is used up");
        assert_eq!(ceiling_hit(err), Some(20), "its window ends at 60 s");

        // Past 60 s the ceiling starts over, though bob's own window has 30 s to go.
        let after = start + Duration::from_secs(61);
        assert_eq!(guard.total_used_at(after), 0);
        guard
            .reserve_at("carol", 100, after)
            .expect("a new window")
            .commit(0);
        assert_eq!(guard.remaining_at("bob", after), 60, "bob's window runs on");
    }

    #[test]
    fn a_later_users_reply_and_refund_reach_the_ceiling() {
        let guard = BudgetGuard::new(1000)
            .with_total_ceiling(1000)
            .with_window(MINUTE);
        let start = Instant::now();
        guard.reserve_at("alice", 100, start).expect("ok").commit(0);

        // Bob's own window starts later than the ceiling's.
        let later = start + Duration::from_secs(20);
        guard.reserve_at("bob", 100, later).expect("ok").commit(50);
        assert_eq!(guard.total_used_at(later), 250, "the reply counts");

        drop(guard.reserve_at("bob", 300, later).expect("ok"));
        assert_eq!(guard.total_used_at(later), 250, "a refund gives it back");
    }

    #[test]
    fn a_refund_after_the_ceilings_window_rolled_over_is_ignored() {
        let guard = BudgetGuard::new(1000)
            .with_total_ceiling(100)
            .with_window(MINUTE);
        let start = Instant::now();
        let stale = guard.reserve_at("alice", 40, start).expect("ok");

        // The ceiling's window ends while `stale` is in flight; a new one begins.
        let later = start + MINUTE + Duration::from_secs(1);
        guard.reserve_at("bob", 10, later).expect("ok").commit(0);

        drop(stale);
        assert_eq!(
            guard.total_used_at(later),
            10,
            "the new window is untouched"
        );
    }

    #[test]
    fn the_ceiling_hint_rounds_up_and_is_never_zero() {
        let guard = BudgetGuard::new(100)
            .with_total_ceiling(10)
            .with_window(MINUTE);
        let start = Instant::now();
        guard.reserve_at("alice", 10, start).expect("ok").commit(0);

        let err = guard
            .reserve_at("bob", 1, start + Duration::from_millis(59_500))
            .expect_err("half a second left");
        assert_eq!(ceiling_hit(err), Some(1));
        let err = guard
            .reserve_at("bob", 1, start + Duration::from_millis(1500))
            .expect_err("58.5 seconds left");
        assert_eq!(ceiling_hit(err), Some(59));
    }

    #[test]
    fn no_retry_hint_when_the_request_could_never_fit_under_the_ceiling() {
        let guard = BudgetGuard::new(150)
            .with_total_ceiling(100)
            .with_window(MINUTE);
        let start = Instant::now();
        guard.reserve_at("bob", 10, start).expect("ok").commit(0);
        let alice = start + Duration::from_secs(30);
        guard.reserve_at("alice", 90, alice).expect("ok").commit(0);

        // The ceiling's window ended, alice's has not. 120 is over her allowance, and
        // would be over the ceiling too once hers resets: waiting does not help.
        let later = start + Duration::from_secs(61);
        let err = guard
            .reserve_at("alice", 120, later)
            .expect_err("over her allowance");
        assert_eq!(exceeded(err), (150, 210, None));

        // A request that could fit under the ceiling (even exactly) does get the hint.
        for fits in [70, 100] {
            let err = guard
                .reserve_at("alice", fits, later)
                .expect_err("over her allowance");
            assert_eq!(exceeded(err).2, Some(29), "{fits} tokens");
        }
    }

    #[test]
    fn a_request_larger_than_the_allowance_gets_no_hint_whatever_the_ceiling() {
        let guard = BudgetGuard::new(100)
            .with_total_ceiling(1000)
            .with_window(MINUTE);
        let err = guard
            .reserve_at("alice", 150, Instant::now())
            .expect_err("can never fit her allowance");
        assert_eq!(exceeded(err), (100, 150, None));
    }

    #[test]
    fn a_request_larger_than_the_whole_ceiling_gets_no_retry_hint() {
        let guard = BudgetGuard::new(1000)
            .with_total_ceiling(100)
            .with_window(MINUTE);
        let err = guard
            .reserve_at("alice", 150, Instant::now())
            .expect_err("can never fit");
        assert_eq!(ceiling_hit(err), None);
    }

    #[test]
    fn the_refusal_does_not_say_how_much_the_others_used() {
        // `{err}` is what a caller reads in the 429 body.
        let guard = BudgetGuard::new(10_000).with_total_ceiling(4242);
        guard.reserve("alice", 4000).expect("ok").commit(0);
        let err = guard.reserve("bob", 1000).expect_err("over the ceiling");
        assert!(matches!(err, AgentError::TotalBudgetExceeded { .. }));
        let text = err.to_string();
        assert!(
            !text.chars().any(|c| c.is_ascii_digit()),
            "no numbers in {text:?}"
        );
    }

    #[test]
    fn concurrent_callers_never_get_past_the_ceiling() {
        let guard = Arc::new(BudgetGuard::new(10_000).with_total_ceiling(300));
        let threads: Vec<_> = (0..8)
            .map(|t| {
                let guard = Arc::clone(&guard);
                std::thread::spawn(move || {
                    (0..100)
                        .filter(|n| match guard.reserve(&format!("user-{t}-{n}"), 1) {
                            Ok(reservation) => {
                                reservation.commit(0);
                                true
                            }
                            Err(_) => false,
                        })
                        .count()
                })
            })
            .collect();
        let granted: usize = threads
            .into_iter()
            .map(|thread| thread.join().expect("thread joins"))
            .sum();
        assert_eq!(granted, 300);
    }

    #[test]
    fn the_guard_is_built_from_the_budget_section() {
        let config = BudgetConfig {
            max_tokens_per_user: 7,
            max_tokens_total: 20,
            window_secs: 5,
            max_tracked_users: 3,
        };
        let guard = BudgetGuard::from_config(&config);
        assert_eq!(guard.max_tokens_per_user, 7);
        assert_eq!(guard.max_tokens_total, Some(20));
        assert_eq!(guard.window, Some(Duration::from_secs(5)));
        assert_eq!(guard.max_tracked_users, 3);

        let no_reset = BudgetGuard::from_config(&BudgetConfig {
            window_secs: 0,
            ..config
        });
        assert_eq!(no_reset.window, None);

        let no_ceiling = BudgetGuard::from_config(&BudgetConfig {
            max_tokens_total: 0,
            ..config
        });
        assert_eq!(no_ceiling.max_tokens_total, None, "0 means no ceiling");
    }
}
