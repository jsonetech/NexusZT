// SPDX-License-Identifier: Apache-2.0

//! NexusZT ARTEX budget layer.
//!
//! Hierarchical budgets (task → intent → planner round), micro-unit accounting
//! (tokens/turns/cost), wrap-up reserve, fail-closed exhaustion.
//!
//! # Design constraints (mirroring `nexus-acp` discipline)
//!
//! - `forbid(unsafe_code)` — no FFI, no unsafe blocks.
//! - Fail-closed: any budget exhaustion or store failure yields an error,
//!   never silent degradation.
//! - All amounts are integer micro-units (no float drift).
//! - Hierarchical: task budget contains intent budgets; planner round budget
//!   contains task budgets. Spending at a lower level propagates upward.
//! - Wrap-up reserve (default 5%) guarantees the agent can always summarize.
//! - Clean-room concept-level design: no ARTEX Go source copied.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use tracing::debug;
use uuid::Uuid;

// ===========================================================================
// Budget
// ===========================================================================

/// Hierarchical budget for a task/intent/planner round.
///
/// All amounts are integer micro-units:
/// - tokens: LLM token budget
/// - turns: number of agent turns
/// - cost_micros: cost in micro-currency units
///
/// A wrap-up reserve (default 5%) is kept so the agent can always summarize.
/// Floors are absolute minimums that cannot be overridden downward.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Budget {
    pub id: Uuid,
    pub parent_id: Option<Uuid>, // parent budget (task → intent → planner round)
    pub level: BudgetLevel,
    pub tokens: u64,
    pub turns: u64,
    pub cost_micros: u64,
    pub wrap_up_reserve_percent: u8,
    pub floor_tokens: u64,
    pub floor_turns: u64,
    pub spent_tokens: u64,
    pub spent_turns: u64,
    pub spent_cost_micros: u64,
}

impl Budget {
    /// Create a new budget at the given level.
    pub fn new(
        id: Uuid,
        parent_id: Option<Uuid>,
        level: BudgetLevel,
        tokens: u64,
        turns: u64,
        cost_micros: u64,
    ) -> Self {
        Self {
            id,
            parent_id,
            level,
            tokens,
            turns,
            cost_micros,
            wrap_up_reserve_percent: 5,
            floor_tokens: 0,
            floor_turns: 0,
            spent_tokens: 0,
            spent_turns: 0,
            spent_cost_micros: 0,
        }
    }

    /// Returns the available tokens (total minus reserve and spent).
    pub fn available_tokens(&self) -> u64 {
        let reserve = self
            .tokens
            .saturating_mul(self.wrap_up_reserve_percent as u64)
            / 100;
        self.tokens.saturating_sub(reserve).saturating_sub(self.spent_tokens)
    }

    /// Returns the available turns (total minus reserve and spent).
    pub fn available_turns(&self) -> u64 {
        let reserve = self
            .turns
            .saturating_mul(self.wrap_up_reserve_percent as u64)
            / 100;
        self.turns.saturating_sub(reserve).saturating_sub(self.spent_turns)
    }

    /// Returns the available cost micros (total minus spent).
    pub fn available_cost_micros(&self) -> u64 {
        self.cost_micros.saturating_sub(self.spent_cost_micros)
    }

    /// Returns true if spending `tokens`/`turns`/`cost_micros` would exceed
    /// the budget (considering wrap-up reserve).
    pub fn would_exceed(&self, tokens: u64, turns: u64, cost_micros: u64) -> bool {
        tokens > self.available_tokens()
            || turns > self.available_turns()
            || cost_micros > self.available_cost_micros()
    }

    /// Returns true if after spending, floors would still be met.
    pub fn respects_floors(&self, spent_tokens: u64, spent_turns: u64) -> bool {
        self.tokens
            .saturating_sub(self.spent_tokens.saturating_add(spent_tokens))
            >= self.floor_tokens
            && self
                .turns
                .saturating_sub(self.spent_turns.saturating_add(spent_turns))
                >= self.floor_turns
    }

    /// Returns true if the budget is exhausted (no available tokens or turns).
    pub fn is_exhausted(&self) -> bool {
        self.available_tokens() == 0 || self.available_turns() == 0
    }

    /// Apply a charge atomically. Returns the updated budget on success.
    pub fn charge(
        mut self,
        tokens: u64,
        turns: u64,
        cost_micros: u64,
    ) -> Result<Self, BudgetError> {
        if self.would_exceed(tokens, turns, cost_micros) {
            return Err(BudgetError::Exhausted {
                level: self.level.clone(),
                requested_tokens: tokens,
                requested_turns: turns,
                requested_cost_micros: cost_micros,
                available_tokens: self.available_tokens(),
                available_turns: self.available_turns(),
                available_cost_micros: self.available_cost_micros(),
            });
        }
        if !self.respects_floors(tokens, turns) {
            return Err(BudgetError::FloorViolation {
                level: self.level.clone(),
            });
        }
        self.spent_tokens += tokens;
        self.spent_turns += turns;
        self.spent_cost_micros += cost_micros;
        Ok(self)
    }
}

/// Budget level in the hierarchy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BudgetLevel {
    PlannerRound,
    Task,
    Intent,
}

impl fmt::Display for BudgetLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BudgetLevel::PlannerRound => write!(f, "planner_round"),
            BudgetLevel::Task => write!(f, "task"),
            BudgetLevel::Intent => write!(f, "intent"),
        }
    }
}

// ===========================================================================
// Budget charge (atomic, durable)
// ===========================================================================

/// A single atomic charge against a budget.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BudgetCharge {
    pub id: Uuid,
    pub budget_id: Uuid,
    pub tokens: u64,
    pub turns: u64,
    pub cost_micros: u64,
    pub charged_at: u64,
    pub reason: String,
}

impl BudgetCharge {
    pub fn new(
        id: Uuid,
        budget_id: Uuid,
        tokens: u64,
        turns: u64,
        cost_micros: u64,
        reason: String,
    ) -> Self {
        Self {
            id,
            budget_id,
            tokens,
            turns,
            cost_micros,
            charged_at: now_seconds(),
            reason,
        }
    }
}

// ===========================================================================
// Budget errors
// ===========================================================================

#[derive(Debug, Error)]
pub enum BudgetError {
    #[error("budget exhausted: level={level}, requested {requested_tokens} tokens/{requested_turns} turns/{requested_cost_micros} cost, available {available_tokens}/{available_turns}/{available_cost_micros}")]
    Exhausted {
        level: BudgetLevel,
        requested_tokens: u64,
        requested_turns: u64,
        requested_cost_micros: u64,
        available_tokens: u64,
        available_turns: u64,
        available_cost_micros: u64,
    },
    #[error("floor violation: level={level}")]
    FloorViolation { level: BudgetLevel },
    #[error("budget not found: {0}")]
    NotFound(Uuid),
    #[error("store failure: {0}")]
    StoreFailure(String),
}

pub type BudgetResult<T> = Result<T, BudgetError>;

// ===========================================================================
// Budget store (dyn-compatible)
// ===========================================================================

/// Append-only budget store.
#[async_trait::async_trait]
pub trait BudgetStore: Send + Sync {
    async fn create_budget(&self, budget: &Budget) -> BudgetResult<Uuid>;
    async fn get_budget(&self, id: Uuid) -> BudgetResult<Option<Budget>>;
    async fn update_budget(&self, budget: &Budget) -> BudgetResult<()>;
    async fn charge_budget(&self, charge: &BudgetCharge) -> BudgetResult<Uuid>;
    async fn list_charges_for_budget(
        &self,
        budget_id: Uuid,
    ) -> BudgetResult<Vec<BudgetCharge>>;
}

/// In-memory budget store for tests/dev.
#[derive(Debug, Default)]
pub struct MemoryBudgetStore {
    budgets: Mutex<BTreeMap<Uuid, Budget>>,
    charges: Mutex<BTreeMap<Uuid, BudgetCharge>>,
}

impl MemoryBudgetStore {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait::async_trait]
impl BudgetStore for MemoryBudgetStore {
    async fn create_budget(&self, budget: &Budget) -> BudgetResult<Uuid> {
        let id = budget.id;
        self.budgets.lock().unwrap().insert(id, budget.clone());
        Ok(id)
    }
    async fn get_budget(&self, id: Uuid) -> BudgetResult<Option<Budget>> {
        Ok(self.budgets.lock().unwrap().get(&id).cloned())
    }
    async fn update_budget(&self, budget: &Budget) -> BudgetResult<()> {
        self.budgets.lock().unwrap().insert(budget.id, budget.clone());
        Ok(())
    }
    async fn charge_budget(&self, charge: &BudgetCharge) -> BudgetResult<Uuid> {
        let id = charge.id;
        self.charges.lock().unwrap().insert(id, charge.clone());
        Ok(id)
    }
    async fn list_charges_for_budget(
        &self,
        budget_id: Uuid,
    ) -> BudgetResult<Vec<BudgetCharge>> {
        Ok(self
            .charges
            .lock()
            .unwrap()
            .values()
            .filter(|c| c.budget_id == budget_id)
            .cloned()
            .collect())
    }
}

// ===========================================================================
// Hierarchical budget manager
// ===========================================================================

/// Manages a hierarchy of budgets (planner round → task → intent).
///
/// Spending at a lower level propagates upward to parent budgets.
/// Fail-closed: exhaustion at any level denies the charge.
pub struct HierarchicalBudgetManager {
    store: Arc<dyn BudgetStore>,
}

impl HierarchicalBudgetManager {
    pub fn new(store: Arc<dyn BudgetStore>) -> Self {
        Self { store }
    }

    /// Create a new budget at the given level.
    pub async fn create_budget(
        &self,
        id: Uuid,
        parent_id: Option<Uuid>,
        level: BudgetLevel,
        tokens: u64,
        turns: u64,
        cost_micros: u64,
    ) -> BudgetResult<Uuid> {
        let budget = Budget::new(id, parent_id, level, tokens, turns, cost_micros);
        self.store.create_budget(&budget).await
    }

    /// Charge `tokens`/`turns`/`cost_micros` against the budget at `budget_id`,
    /// propagating the cost upward to all parent budgets.
    ///
    /// Fail-closed: if any budget in the chain would exceed its limit,
    /// the entire charge is rejected (no partial application).
    pub async fn charge(
        &self,
        budget_id: Uuid,
        tokens: u64,
        turns: u64,
        cost_micros: u64,
        reason: String,
    ) -> BudgetResult<BudgetCharge> {
        // Collect the chain of budgets from `budget_id` up to the root.
        let chain = self.collect_chain(budget_id).await?;

        // Pre-check: verify all budgets in the chain can afford the charge.
        for budget in &chain {
            if budget.would_exceed(tokens, turns, cost_micros) {
                return Err(BudgetError::Exhausted {
                    level: budget.level.clone(),
                    requested_tokens: tokens,
                    requested_turns: turns,
                    requested_cost_micros: cost_micros,
                    available_tokens: budget.available_tokens(),
                    available_turns: budget.available_turns(),
                    available_cost_micros: budget.available_cost_micros(),
                });
            }
            if !budget.respects_floors(tokens, turns) {
                return Err(BudgetError::FloorViolation {
                    level: budget.level.clone(),
                });
            }
        }

        // Apply the charge to all budgets in the chain (bottom-up).
        for budget in &chain {
            let updated = budget.clone().charge(tokens, turns, cost_micros)?;
            self.store.update_budget(&updated).await?;
        }

        // Record the charge.
        let charge = BudgetCharge::new(
            Uuid::new_v4(),
            budget_id,
            tokens,
            turns,
            cost_micros,
            reason,
        );
        let charge_id = self.store.charge_budget(&charge).await?;

        debug!(
            budget_id = ?budget_id.to_string(),
            charge_id = ?charge_id.to_string(),
            tokens,
            turns,
            cost_micros,
            "budget charge applied"
        );

        Ok(charge)
    }

    /// Get a budget by id.
    pub async fn get_budget(&self, id: Uuid) -> BudgetResult<Option<Budget>> {
        self.store.get_budget(id).await
    }

    /// Collect the chain of budgets from `budget_id` up to the root
    /// (bottom-up: leaf first, root last).
    async fn collect_chain(&self, budget_id: Uuid) -> BudgetResult<Vec<Budget>> {
        let mut chain = Vec::new();
        let mut current_id = Some(budget_id);
        let mut visited = std::collections::HashSet::new();

        while let Some(id) = current_id {
            if !visited.insert(id) {
                return Err(BudgetError::StoreFailure(format!(
                    "cycle detected in budget chain at {id}"
                )));
            }
            let budget = self
                .store
                .get_budget(id)
                .await?
                .ok_or(BudgetError::NotFound(id))?;
            current_id = budget.parent_id;
            chain.push(budget);
        }

        Ok(chain)
    }
}

/// Current time in seconds since Unix epoch.
fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn budget_charge_succeeds() {
        let store: Arc<MemoryBudgetStore> = Arc::new(MemoryBudgetStore::new());
        let mgr = HierarchicalBudgetManager::new(store.clone());

        let id = mgr
            .create_budget(Uuid::new_v4(), None, BudgetLevel::Task, 1000, 100, 5000)
            .await
            .unwrap();

        let charge = mgr
            .charge(id, 100, 10, 500, "test charge".into())
            .await
            .unwrap();
        assert_eq!(charge.tokens, 100);
        assert_eq!(charge.turns, 10);
        assert_eq!(charge.cost_micros, 500);

        let budget = mgr.get_budget(id).await.unwrap().unwrap();
        assert_eq!(budget.spent_tokens, 100);
        assert_eq!(budget.spent_turns, 10);
        assert_eq!(budget.spent_cost_micros, 500);
    }

    #[tokio::test]
    async fn budget_exhaustion_denies() {
        let store: Arc<MemoryBudgetStore> = Arc::new(MemoryBudgetStore::new());
        let mgr = HierarchicalBudgetManager::new(store.clone());

        let id = mgr
            .create_budget(Uuid::new_v4(), None, BudgetLevel::Task, 100, 10, 5000)
            .await
            .unwrap();

        // Charge almost all tokens.
        mgr.charge(id, 90, 5, 1000, "first".into())
            .await
            .unwrap();

        // Remaining available tokens: 100 - 5% reserve(5) - 90 spent = 5.
        // Requesting 10 should exceed.
        let err = mgr.charge(id, 10, 0, 0, "second".into()).await.unwrap_err();
        assert!(matches!(err, BudgetError::Exhausted { .. }));
    }

    #[tokio::test]
    async fn hierarchical_propagation() {
        let store: Arc<MemoryBudgetStore> = Arc::new(MemoryBudgetStore::new());
        let mgr = HierarchicalBudgetManager::new(store.clone());

        let planner_id = mgr
            .create_budget(
                Uuid::new_v4(),
                None,
                BudgetLevel::PlannerRound,
                10000,
                1000,
                50000,
            )
            .await
            .unwrap();
        let task_id = mgr
            .create_budget(
                Uuid::new_v4(),
                Some(planner_id),
                BudgetLevel::Task,
                1000,
                100,
                5000,
            )
            .await
            .unwrap();

        // Charge against the task; should propagate to planner too.
        mgr.charge(task_id, 100, 10, 500, "task charge".into())
            .await
            .unwrap();

        let task_budget = mgr.get_budget(task_id).await.unwrap().unwrap();
        assert_eq!(task_budget.spent_tokens, 100);

        let planner_budget = mgr.get_budget(planner_id).await.unwrap().unwrap();
        assert_eq!(planner_budget.spent_tokens, 100);
    }

    #[tokio::test]
    async fn hierarchical_exhaustion_propagates() {
        let store: Arc<MemoryBudgetStore> = Arc::new(MemoryBudgetStore::new());
        let mgr = HierarchicalBudgetManager::new(store.clone());

        let planner_id = mgr
            .create_budget(
                Uuid::new_v4(),
                None,
                BudgetLevel::PlannerRound,
                100,
                10,
                5000,
            )
            .await
            .unwrap();
        let task_id = mgr
            .create_budget(
                Uuid::new_v4(),
                Some(planner_id),
                BudgetLevel::Task,
                1000,
                100,
                5000,
            )
            .await
            .unwrap();

        // Exhaust the planner budget.
        mgr.charge(planner_id, 95, 5, 1000, "planner charge".into())
            .await
            .unwrap();

        // Task still has tokens, but planner is exhausted → charge denied.
        let err = mgr
            .charge(task_id, 10, 1, 100, "task charge".into())
            .await
            .unwrap_err();
        assert!(matches!(err, BudgetError::Exhausted { .. }));
    }

    #[tokio::test]
    async fn wrap_up_reserve_respected() {
        let store: Arc<MemoryBudgetStore> = Arc::new(MemoryBudgetStore::new());
        let mgr = HierarchicalBudgetManager::new(store.clone());

        // 100 tokens, 50% reserve → 50 available.
        let id = mgr
            .create_budget(
                Uuid::new_v4(),
                None,
                BudgetLevel::Task,
                100,
                100,
                5000,
            )
            .await
            .unwrap();

        // Custom: modify wrap_up_reserve_percent to 50.
        let mut budget = mgr.get_budget(id).await.unwrap().unwrap();
        budget.wrap_up_reserve_percent = 50;
        mgr.store.update_budget(&budget).await.unwrap();

        // Requesting 60 tokens should exceed (only 50 available after reserve).
        let err = mgr.charge(id, 60, 0, 0, "large charge".into()).await.unwrap_err();
        assert!(matches!(err, BudgetError::Exhausted { .. }));

        // Requesting 40 should succeed.
        mgr.charge(id, 40, 0, 0, "ok charge".into())
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn list_charges() {
        let store: Arc<MemoryBudgetStore> = Arc::new(MemoryBudgetStore::new());
        let mgr = HierarchicalBudgetManager::new(store.clone());

        let id = mgr
            .create_budget(Uuid::new_v4(), None, BudgetLevel::Task, 1000, 100, 5000)
            .await
            .unwrap();

        mgr.charge(id, 10, 1, 100, "first".into())
            .await
            .unwrap();
        mgr.charge(id, 20, 2, 200, "second".into())
            .await
            .unwrap();

        let charges = mgr.store.list_charges_for_budget(id).await.unwrap();
        assert_eq!(charges.len(), 2);
    }

    #[tokio::test]
    async fn dispatch_gate_fails_closed_when_exhausted() {
        let store: Arc<MemoryBudgetStore> = Arc::new(MemoryBudgetStore::new());
        let mgr = Arc::new(HierarchicalBudgetManager::new(store));
        let id = mgr
            .create_budget(Uuid::new_v4(), None, BudgetLevel::Task, 100, 10, 1000)
            .await
            .unwrap();
        let gate = BudgetDispatchGate::new(mgr);
        // 5% reserve => 95 tokens available.
        gate.check_and_reserve(id, 50, 1, 100, "turn-1")
            .await
            .unwrap();
        let err = gate
            .check_and_reserve(id, 50, 1, 100, "turn-2")
            .await
            .unwrap_err();
        assert!(matches!(err, BudgetError::Exhausted { .. }));
    }
}

/// Fail-closed pre-dispatch gate wrapping [`HierarchicalBudgetManager`] for
/// ACP tool/LLM dispatch callers.
pub struct BudgetDispatchGate {
    manager: Arc<HierarchicalBudgetManager>,
}

impl BudgetDispatchGate {
    /// Create a dispatch gate backed by `manager`.
    pub fn new(manager: Arc<HierarchicalBudgetManager>) -> Self {
        Self { manager }
    }

    /// Atomically verify available budget (respecting wrap-up reserve) and
    /// charge the requested amounts before dispatching an ACP call.
    pub async fn check_and_reserve(
        &self,
        budget_id: Uuid,
        tokens: u64,
        turns: u64,
        cost_micros: u64,
        reason: &str,
    ) -> BudgetResult<()> {
        self.manager
            .charge(budget_id, tokens, turns, cost_micros, reason.to_owned())
            .await
            .map(|_| ())
    }
}
