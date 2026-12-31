// SPDX-License-Identifier: Apache-2.0

//! Clean-room deterministic planner for NexusZT ARTEX explorations.
//!
//! Schedules exploration intents subject to strict budget ceilings and
//! fail-closed scope validation.

#![forbid(unsafe_code)]

use std::collections::VecDeque;

use nexus_artex_budget::Budget;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PlannerError {
    #[error("out of scope: {0}")]
    OutOfScope(String),
    #[error("budget exhausted: {0}")]
    BudgetExhausted(String),
    #[error("empty goal")]
    EmptyGoal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedIntent {
    pub id: Uuid,
    pub task_id: Uuid,
    pub target: String,
    pub goal: String,
    pub priority: u32,
}

#[derive(Debug)]
pub struct DeterministicPlanner {
    allowed_scopes: Vec<String>,
    queue: VecDeque<PlannedIntent>,
}

impl DeterministicPlanner {
    pub fn new(allowed_scopes: Vec<String>) -> Self {
        Self {
            allowed_scopes,
            queue: VecDeque::new(),
        }
    }

    pub fn enqueue(&mut self, intent: PlannedIntent, budget: &Budget) -> Result<(), PlannerError> {
        if intent.goal.trim().is_empty() {
            return Err(PlannerError::EmptyGoal);
        }
        if !self.is_in_scope(&intent.target) {
            return Err(PlannerError::OutOfScope(intent.target));
        }
        if budget.available_turns() == 0 {
            return Err(PlannerError::BudgetExhausted(
                "no available turns remaining".into(),
            ));
        }
        self.queue.push_back(intent);
        Ok(())
    }

    pub fn next_intent(&mut self) -> Option<PlannedIntent> {
        if self.queue.is_empty() {
            return None;
        }
        let mut best_idx = 0usize;
        for (i, item) in self.queue.iter().enumerate().skip(1) {
            if item.priority > self.queue[best_idx].priority {
                best_idx = i;
            }
        }
        self.queue.remove(best_idx)
    }

    pub fn pending(&self) -> usize {
        self.queue.len()
    }

    fn is_in_scope(&self, target: &str) -> bool {
        if target.trim().is_empty() {
            return false;
        }
        self.allowed_scopes.iter().any(|scope| {
            !scope.is_empty() && (target == scope || target.ends_with(&format!(".{scope}")))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_budget(turns: u64, spent_turns: u64) -> Budget {
        let mut b = Budget::new(
            Uuid::new_v4(),
            None,
            nexus_artex_budget::BudgetLevel::Task,
            10_000,
            turns,
            100_000,
        );
        b.wrap_up_reserve_percent = 0;
        b.spent_turns = spent_turns;
        b
    }

    #[test]
    fn planner_enforces_scope_and_budget_fail_closed() {
        let mut planner = DeterministicPlanner::new(vec!["example.com".into()]);
        let ok = PlannedIntent {
            id: Uuid::new_v4(),
            task_id: Uuid::new_v4(),
            target: "api.example.com".into(),
            goal: "audit jwt".into(),
            priority: 5,
        };
        assert_eq!(
            planner.enqueue(ok.clone(), &sample_budget(1, 1)),
            Err(PlannerError::BudgetExhausted(
                "no available turns remaining".into()
            ))
        );
        let mut out_of_scope = ok.clone();
        out_of_scope.target = "evil.org".into();
        assert!(matches!(
            planner.enqueue(out_of_scope, &sample_budget(5, 0)),
            Err(PlannerError::OutOfScope(_))
        ));
        planner.enqueue(ok, &sample_budget(5, 0)).unwrap();
        assert_eq!(planner.pending(), 1);
    }

    #[test]
    fn planner_dispatches_highest_priority_first() {
        let mut planner = DeterministicPlanner::new(vec!["example.com".into()]);
        let budget = sample_budget(10, 0);
        planner
            .enqueue(
                PlannedIntent {
                    id: Uuid::new_v4(),
                    task_id: Uuid::new_v4(),
                    target: "example.com".into(),
                    goal: "low".into(),
                    priority: 1,
                },
                &budget,
            )
            .unwrap();
        planner
            .enqueue(
                PlannedIntent {
                    id: Uuid::new_v4(),
                    task_id: Uuid::new_v4(),
                    target: "sub.example.com".into(),
                    goal: "high".into(),
                    priority: 9,
                },
                &budget,
            )
            .unwrap();
        assert_eq!(planner.next_intent().unwrap().goal, "high");
        assert_eq!(planner.next_intent().unwrap().goal, "low");
        assert!(planner.next_intent().is_none());
    }
}
