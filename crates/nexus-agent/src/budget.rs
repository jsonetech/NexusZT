//! Per-user token budget enforcement for `nexus-agent`.

use std::collections::HashMap;
use std::sync::Mutex;

use crate::AgentError;

/// Enforces per-user token budgets across agent invocations.
#[derive(Debug)]
pub struct BudgetGuard {
    max_tokens_per_user: u64,
    used_by_user: Mutex<HashMap<String, u64>>,
}

impl BudgetGuard {
    /// Create a [`BudgetGuard`] with `max_tokens_per_user` allowance.
    #[must_use]
    pub fn new(max_tokens_per_user: u64) -> Self {
        Self {
            max_tokens_per_user,
            used_by_user: Mutex::new(HashMap::new()),
        }
    }

    /// Check whether `user_id` has enough remaining budget for `estimated_tokens`
    /// and reserve them.
    ///
    /// # Errors
    ///
    /// Returns [`AgentError::BudgetExceeded`] if the user's budget would be
    /// exceeded.
    pub fn check_and_reserve(
        &self,
        user_id: &str,
        estimated_tokens: u64,
    ) -> Result<u64, AgentError> {
        let mut guard = self
            .used_by_user
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let used = guard.entry(user_id.to_owned()).or_insert(0);
        let next = used.saturating_add(estimated_tokens);
        if next > self.max_tokens_per_user {
            return Err(AgentError::BudgetExceeded {
                max: self.max_tokens_per_user,
                requested: next,
            });
        }
        *used = next;
        Ok(self.max_tokens_per_user.saturating_sub(next))
    }

    /// Remaining token budget for `user_id`.
    #[must_use]
    pub fn remaining(&self, user_id: &str) -> u64 {
        let guard = self
            .used_by_user
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let used = guard.get(user_id).copied().unwrap_or(0);
        self.max_tokens_per_user.saturating_sub(used)
    }
}
