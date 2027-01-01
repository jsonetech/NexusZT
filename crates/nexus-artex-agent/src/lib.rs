// SPDX-License-Identifier: Apache-2.0

//! Clean-room ARTEX agent step coordinator.
//!
//! Every scheduled intent passes through [`Interceptor::intercept`] before
//! execution; any deny/ask verdict stops execution fail-closed.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::sync::Arc;

use nexus_artex_intercept::{InterceptAction, InterceptError, Interceptor};
use nexus_artex_planner::{DeterministicPlanner, PlannedIntent};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum AgentCoordinatorError {
    #[error("intercept error: {0}")]
    Intercept(#[from] InterceptError),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum StepOutcome {
    Allowed { intent: PlannedIntent },
    Denied { intent: PlannedIntent },
    AwaitApproval { intent: PlannedIntent },
}

/// Human-in-the-loop queue holding intents paused by `InterceptAction::Ask`.
#[derive(Debug, Default)]
pub struct ApprovalQueue {
    pending: Vec<PlannedIntent>,
}

impl ApprovalQueue {
    pub fn push(&mut self, intent: PlannedIntent) {
        self.pending.push(intent);
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.pending.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }

    /// Approve and remove the matching intent by ID, returning it for dispatch.
    pub fn approve(&mut self, intent_id: Uuid) -> Option<PlannedIntent> {
        let pos = self.pending.iter().position(|i| i.id == intent_id)?;
        Some(self.pending.remove(pos))
    }

    /// Reject and remove the matching intent by ID.
    pub fn reject(&mut self, intent_id: Uuid) -> bool {
        let Some(pos) = self.pending.iter().position(|i| i.id == intent_id) else {
            return false;
        };
        self.pending.remove(pos);
        true
    }
}

pub struct ArtexAgentCoordinator {
    interceptor: Arc<Interceptor>,
}

impl ArtexAgentCoordinator {
    pub fn new(interceptor: Arc<Interceptor>) -> Self {
        Self { interceptor }
    }

    pub async fn gate_intent(
        &self,
        intent: PlannedIntent,
        action: &str,
        mut context: BTreeMap<String, String>,
    ) -> Result<StepOutcome, AgentCoordinatorError> {
        context
            .entry("target".to_string())
            .or_insert_with(|| intent.target.clone());
        let verdict = self
            .interceptor
            .intercept(&intent.task_id.to_string(), action, &context)
            .await?;
        Ok(match verdict {
            InterceptAction::Allow => StepOutcome::Allowed { intent },
            InterceptAction::Deny => StepOutcome::Denied { intent },
            InterceptAction::Ask => StepOutcome::AwaitApproval { intent },
        })
    }

    /// Drain up to `max_steps` intents from `planner`, gating every intent
    /// through [`Self::gate_intent`] and queueing `Ask` verdicts into
    /// `approvals`.
    pub async fn run_bounded_loop(
        &self,
        planner: &mut DeterministicPlanner,
        approvals: &mut ApprovalQueue,
        action: &str,
        max_steps: usize,
    ) -> Result<Vec<StepOutcome>, AgentCoordinatorError> {
        let mut outcomes = Vec::new();
        for _ in 0..max_steps {
            let Some(intent) = planner.next_intent() else {
                break;
            };
            let outcome = self.gate_intent(intent, action, BTreeMap::new()).await?;
            if let StepOutcome::AwaitApproval { ref intent } = outcome {
                approvals.push(intent.clone());
            }
            outcomes.push(outcome);
        }
        Ok(outcomes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_artex_intercept::DenyAllPolicy;
    use uuid::Uuid;

    #[tokio::test]
    async fn coordinator_denies_by_default_with_deny_all_policy() {
        let interceptor = Arc::new(Interceptor::new(Arc::new(DenyAllPolicy)));
        let coord = ArtexAgentCoordinator::new(interceptor);
        let intent = PlannedIntent {
            id: Uuid::new_v4(),
            task_id: Uuid::new_v4(),
            target: "api.example.com".into(),
            goal: "probe".into(),
            priority: 1,
        };
        let out = coord
            .gate_intent(intent, "fetch", BTreeMap::new())
            .await
            .unwrap();
        assert!(matches!(out, StepOutcome::Denied { .. }));
    }

    #[test]
    fn approval_queue_approves_and_rejects_by_id() {
        let mut queue = ApprovalQueue::default();
        let i1 = PlannedIntent {
            id: Uuid::new_v4(),
            task_id: Uuid::new_v4(),
            target: "a.example.com".into(),
            goal: "check".into(),
            priority: 1,
        };
        let i2 = PlannedIntent {
            id: Uuid::new_v4(),
            task_id: i1.task_id,
            target: "b.example.com".into(),
            goal: "probe".into(),
            priority: 2,
        };
        queue.push(i1.clone());
        queue.push(i2.clone());
        assert_eq!(queue.len(), 2);
        assert_eq!(queue.approve(i1.id).unwrap().id, i1.id);
        assert!(queue.reject(i2.id));
        assert!(queue.is_empty());
    }
}
