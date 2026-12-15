//! Read-only ACP [`BudgetView`] adapter over [`BudgetGuard`].
//!
//! Never mutates or reserves budget; maps unavailable/zero ceilings cleanly.

use std::sync::Arc;

use nexus_acp::{BudgetState, BudgetView, Scope};

use crate::BudgetGuard;

/// Read-only [`BudgetView`] adapter over [`BudgetGuard`].
#[derive(Clone)]
pub struct BudgetGuardView {
    guard: Arc<BudgetGuard>,
    ceiling_units: u64,
}

impl BudgetGuardView {
    /// Wraps `guard` with its configured `ceiling_units`.
    #[must_use]
    pub fn new(guard: Arc<BudgetGuard>, ceiling_units: u64) -> Self {
        Self {
            guard,
            ceiling_units,
        }
    }
}

impl BudgetView for BudgetGuardView {
    async fn snapshot(&self, scope: Scope<'_>) -> BudgetState {
        if self.ceiling_units == 0 {
            return BudgetState::Unavailable;
        }
        let remaining = self.guard.remaining(scope.tenant);
        let spent_units = self.ceiling_units.saturating_sub(remaining);
        BudgetState::Available {
            ceiling_units: self.ceiling_units,
            spent_units,
        }
    }
}
