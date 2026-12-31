// SPDX-License-Identifier: Apache-2.0

//! Clean-room ARTEX agent step coordinator.
//!
//! Every scheduled intent passes through [`Interceptor::intercept`] before
//! execution; any deny/ask verdict stops execution fail-closed.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::sync::Arc;

use nexus_artex_intercept::{InterceptAction, InterceptError, Interceptor};
use nexus_artex_planner::PlannedIntent;
use serde::{Deserialize, Serialize};
use thiserror::Error;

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
}
