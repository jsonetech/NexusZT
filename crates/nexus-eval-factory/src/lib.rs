// SPDX-License-Identifier: Apache-2.0
//! Persisted, idempotent evolution state machine for NexusZT Eval (`M7` / `E1`).
//!
//! States advance strictly in order:
//! `Measure -> Diagnose -> Propose -> SealCandidate -> Judge -> AwaitHuman -> Done`.
//!
//! Security & reliability guarantees:
//! - Persisted to disk after every transition (`save` / `load`) so resuming
//!   never repeats spend or double-seals receipts.
//! - Hard budget limits (`max_tokens`, `max_cost_micro_usd`, `max_wall_ms`,
//!   `max_iterations`) halt cleanly into [`FactoryState::Halted`] instead of
//!   running unbounded.
//! - Publishing an [`EvolutionDecision::Accepted`] candidate strictly requires
//!   a non-empty `human_approval_receipt_id` (`WP7.3`).

#![forbid(unsafe_code)]

use std::fs;
use std::path::Path;

use nexus_eval_core::payloads::EvolutionDecision;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Errors returned by `nexus-eval-factory`.
#[derive(Debug, Error)]
pub enum FactoryError {
    #[error("invalid state transition from {from:?}: {reason}")]
    InvalidTransition { from: FactoryState, reason: String },

    #[error("budget or iteration cap exhausted: {0}")]
    LimitExhausted(String),

    #[error("human approval receipt required before completing accepted candidate")]
    MissingHumanApproval,

    #[error("I/O error on `{path}`: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("serialization error: {0}")]
    Json(#[from] serde_json::Error),
}

/// Persisted state machine stage (`WP7.1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FactoryState {
    Measure,
    Diagnose,
    Propose,
    SealCandidate,
    Judge,
    AwaitHuman,
    Done,
    Halted,
}

/// Hard caps that halt the factory when reached.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FactoryLimits {
    pub max_tokens: u64,
    pub max_cost_micro_usd: u64,
    pub max_wall_ms: u64,
    pub max_iterations: u32,
}

/// Spend recorded so far across the current evolution cycle.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FactorySpend {
    pub tokens: u64,
    pub cost_micro_usd: u64,
    pub wall_ms: u64,
    pub iterations: u32,
}

/// Complete persisted record for one evolution factory run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FactoryRun {
    pub lineage_id: String,
    pub candidate_id: String,
    pub state: FactoryState,
    pub limits: FactoryLimits,
    pub spend: FactorySpend,
    pub candidate_receipt_id: Option<String>,
    pub decision: Option<EvolutionDecision>,
    pub human_approval_receipt_id: Option<String>,
    pub halt_reason: Option<String>,
}

impl FactoryRun {
    /// Start a fresh evolution run at [`FactoryState::Measure`].
    #[must_use]
    pub fn new(
        lineage_id: impl Into<String>,
        candidate_id: impl Into<String>,
        limits: FactoryLimits,
    ) -> Self {
        Self {
            lineage_id: lineage_id.into(),
            candidate_id: candidate_id.into(),
            state: FactoryState::Measure,
            limits,
            spend: FactorySpend::default(),
            candidate_receipt_id: None,
            decision: None,
            human_approval_receipt_id: None,
            halt_reason: None,
        }
    }

    /// Record spend atomically; halts cleanly if any hard limit is exceeded.
    pub fn record_spend(
        &mut self,
        tokens: u64,
        cost_micro_usd: u64,
        wall_ms: u64,
    ) -> Result<(), FactoryError> {
        let next_tokens = self.spend.tokens.saturating_add(tokens);
        let next_cost = self.spend.cost_micro_usd.saturating_add(cost_micro_usd);
        let next_wall = self.spend.wall_ms.saturating_add(wall_ms);

        if next_tokens > self.limits.max_tokens {
            return self.halt("max_tokens exceeded");
        }
        if next_cost > self.limits.max_cost_micro_usd {
            return self.halt("max_cost_micro_usd exceeded");
        }
        if next_wall > self.limits.max_wall_ms {
            return self.halt("max_wall_ms exceeded");
        }

        self.spend.tokens = next_tokens;
        self.spend.cost_micro_usd = next_cost;
        self.spend.wall_ms = next_wall;
        Ok(())
    }

    /// Advance one step strictly following the `M7` transition graph.
    pub fn advance(&mut self) -> Result<FactoryState, FactoryError> {
        let next = match self.state {
            FactoryState::Measure => FactoryState::Diagnose,
            FactoryState::Diagnose => FactoryState::Propose,
            FactoryState::Propose => FactoryState::SealCandidate,
            FactoryState::SealCandidate => {
                if self.candidate_receipt_id.is_none() {
                    return Err(FactoryError::InvalidTransition {
                        from: self.state,
                        reason: "candidate_receipt_id must be sealed before Judge".to_string(),
                    });
                }
                FactoryState::Judge
            }
            FactoryState::Judge => {
                let Some(decision) = self.decision else {
                    return Err(FactoryError::InvalidTransition {
                        from: self.state,
                        reason: "decision must be recorded before AwaitHuman".to_string(),
                    });
                };
                if decision == EvolutionDecision::Rejected {
                    FactoryState::Done
                } else {
                    FactoryState::AwaitHuman
                }
            }
            FactoryState::AwaitHuman => {
                if self
                    .human_approval_receipt_id
                    .as_deref()
                    .map(str::trim)
                    .unwrap_or("")
                    .is_empty()
                {
                    return Err(FactoryError::MissingHumanApproval);
                }
                FactoryState::Done
            }
            FactoryState::Done | FactoryState::Halted => {
                return Err(FactoryError::InvalidTransition {
                    from: self.state,
                    reason: "terminal state".to_string(),
                });
            }
        };

        if matches!(next, FactoryState::Diagnose) {
            let next_iter = self.spend.iterations.saturating_add(1);
            if next_iter > self.limits.max_iterations {
                return self.halt("max_iterations exceeded").map(|()| self.state);
            }
            self.spend.iterations = next_iter;
        }

        self.state = next;
        Ok(self.state)
    }

    /// Idempotently record the sealed candidate receipt ID.
    pub fn set_candidate_receipt(&mut self, receipt_id: impl Into<String>) -> Result<(), FactoryError> {
        let id = receipt_id.into();
        if id.trim().is_empty() {
            return Err(FactoryError::InvalidTransition {
                from: self.state,
                reason: "candidate_receipt_id must not be empty".to_string(),
            });
        }
        if let Some(existing) = &self.candidate_receipt_id {
            if existing == &id {
                return Ok(());
            }
            return Err(FactoryError::InvalidTransition {
                from: self.state,
                reason: "candidate_receipt_id already set to a different receipt".to_string(),
            });
        }
        self.candidate_receipt_id = Some(id);
        Ok(())
    }

    /// Persist state to disk as pretty JSON.
    pub fn save(&self, path: &Path) -> Result<(), FactoryError> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|source| FactoryError::Io {
                    path: parent.display().to_string(),
                    source,
                })?;
            }
        }
        let text = serde_json::to_string_pretty(self)?;
        fs::write(path, text).map_err(|source| FactoryError::Io {
            path: path.display().to_string(),
            source,
        })
    }

    /// Load persisted state from disk.
    pub fn load(path: &Path) -> Result<Self, FactoryError> {
        let text = fs::read_to_string(path).map_err(|source| FactoryError::Io {
            path: path.display().to_string(),
            source,
        })?;
        Ok(serde_json::from_str(&text)?)
    }

    fn halt(&mut self, reason: &str) -> Result<(), FactoryError> {
        self.state = FactoryState::Halted;
        self.halt_reason = Some(reason.to_string());
        Err(FactoryError::LimitExhausted(reason.to_string()))
    }
}
