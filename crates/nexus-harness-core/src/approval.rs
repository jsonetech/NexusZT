// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`packages/interaction/user-approval`, MIT).
//!
//! Enforces every documented invariant:
//! - Closed [`ApprovalOutcome`]: only `AllowedOnce` grants; missing or failing
//!   answerers fail closed to `Unavailable`.
//! - Per-session [`ApprovalPolicy`] (`Ask` / `Never`), projected from the last
//!   `approval_policy` event in [`SessionLog`]. `Never` deterministically returns
//!   `Rejected` **before** any answerer runs.
//! - Turn enclosure: [`ApprovalService::request`] rejects when no turn is open
//!   before appending any audit event.
//! - Paired log-only audit events: every request emits both `approval_asked`
//!   and `approval_decided` paired by a fresh [`ApprovalRequestId`].

use serde::{Deserialize, Serialize};
use serde_json::json;
use thiserror::Error;
use uuid::Uuid;

use crate::session::{SessionEventKind, SessionLog};

/// Freshly issued ID pairing one `approval_asked` event with `approval_decided`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ApprovalRequestId(pub Uuid);

impl ApprovalRequestId {
    #[must_use]
    pub fn fresh() -> Self {
        Self(Uuid::new_v4())
    }
}

/// Closed approval outcome vocabulary; only `AllowedOnce` permits the action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ApprovalOutcome {
    AllowedOnce,
    Rejected,
    Cancelled,
    Unavailable,
}

impl ApprovalOutcome {
    /// Returns `true` strictly for [`Self::AllowedOnce`].
    #[must_use]
    pub fn is_granted(self) -> bool {
        matches!(self, Self::AllowedOnce)
    }
}

/// Per-session approval policy evaluated BEFORE interactive answerers run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalPolicy {
    Ask,
    Never,
}

/// Projection of the session's approval policy override and turn enclosure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApprovalState {
    pub policy: Option<ApprovalPolicy>,
    pub turn_open: bool,
}

/// Input describing one readonly permission question (arguments omitted by design;
/// `call_id` correlates with the already-streamed tool call).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApprovalRequest {
    pub tool_name: String,
    pub call_id: Option<String>,
    pub reason: Option<String>,
    pub cancelled: bool,
}

/// Outcome plus issued correlation ID returned by [`ApprovalService::request`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApprovalDecision {
    pub request_id: ApprovalRequestId,
    pub outcome: ApprovalOutcome,
    pub effective_policy: ApprovalPolicy,
}

/// Errors produced when approval invariants prevent running a decision.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ApprovalError {
    #[error("approval request requires an open turn (turn_start without matching turn_end)")]
    NoOpenTurn,
    #[error("tool_name must not be empty")]
    EmptyToolName,
}

/// Projects the durable `approvalState` from a [`SessionLog`].
#[must_use]
pub fn project_approval_state(log: &SessionLog) -> ApprovalState {
    let mut policy = None;
    let mut turn_open = false;
    for ev in log.events() {
        match ev.kind {
            SessionEventKind::TurnStart => turn_open = true,
            SessionEventKind::TurnEnd => turn_open = false,
            _ => {
                if let Some(raw) = ev.payload.get("approval_policy").and_then(|v| v.as_str()) {
                    match raw {
                        "ask" => policy = Some(ApprovalPolicy::Ask),
                        "never" => policy = Some(ApprovalPolicy::Never),
                        _ => {}
                    }
                }
            }
        }
    }
    ApprovalState { policy, turn_open }
}

/// Single authoritative write path for a session's approval policy override.
pub fn set_approval_policy(
    log: &mut SessionLog,
    turn: u64,
    step: u64,
    policy: ApprovalPolicy,
    source: Option<&str>,
    timestamp_ms: u64,
) {
    let policy_str = match policy {
        ApprovalPolicy::Ask => "ask",
        ApprovalPolicy::Never => "never",
    };
    let mut payload = json!({ "approval_policy": policy_str });
    if let Some(src) = source {
        payload["source"] = json!(src);
    }
    log.append(
        turn,
        step,
        format!("approval-policy-{turn}-{step}"),
        SessionEventKind::SystemMessage,
        timestamp_ms,
        payload,
    );
}

/// Coordinates policy evaluation, answerer waterfall, and paired audit logging.
#[derive(Debug, Clone, Copy)]
pub struct ApprovalService {
    default_policy: ApprovalPolicy,
}

impl Default for ApprovalService {
    fn default() -> Self {
        Self {
            default_policy: ApprovalPolicy::Ask,
        }
    }
}

impl ApprovalService {
    #[must_use]
    pub fn new(default_policy: ApprovalPolicy) -> Self {
        Self { default_policy }
    }

    #[must_use]
    pub fn default_policy(&self) -> ApprovalPolicy {
        self.default_policy
    }

    #[must_use]
    pub fn effective_policy(&self, log: &SessionLog) -> ApprovalPolicy {
        project_approval_state(log)
            .policy
            .unwrap_or(self.default_policy)
    }

    /// Evaluates one approval request against `log` and appends the paired
    /// `approval_asked` / `approval_decided` audit events.
    ///
    /// Answerers return `Some(outcome)` to claim the request or `None` to
    /// delegate to the next answerer; with no claimant the outcome fails closed
    /// to [`ApprovalOutcome::Unavailable`].
    pub fn request<F>(
        &self,
        log: &mut SessionLog,
        turn: u64,
        step: u64,
        req: &ApprovalRequest,
        timestamp_ms: u64,
        answerers: &[F],
    ) -> Result<ApprovalDecision, ApprovalError>
    where
        F: Fn(&ApprovalRequest) -> Option<ApprovalOutcome>,
    {
        if req.tool_name.trim().is_empty() {
            return Err(ApprovalError::EmptyToolName);
        }
        let state = project_approval_state(log);
        if !state.turn_open {
            return Err(ApprovalError::NoOpenTurn);
        }

        let effective_policy = state.policy.unwrap_or(self.default_policy);
        let request_id = ApprovalRequestId::fresh();
        let corr = request_id.0.to_string();

        log.append(
            turn,
            step,
            corr.clone(),
            SessionEventKind::SystemMessage,
            timestamp_ms,
            json!({
                "approval_asked": {
                    "request_id": request_id.0,
                    "tool_name": req.tool_name,
                    "call_id": req.call_id,
                    "reason": req.reason,
                    "policy": effective_policy,
                }
            }),
        );

        let outcome = if req.cancelled {
            ApprovalOutcome::Cancelled
        } else if effective_policy == ApprovalPolicy::Never {
            ApprovalOutcome::Rejected
        } else {
            let mut decided = None;
            for answerer in answerers {
                if let Some(out) = answerer(req) {
                    decided = Some(out);
                    break;
                }
            }
            decided.unwrap_or(ApprovalOutcome::Unavailable)
        };

        log.append(
            turn,
            step,
            corr,
            SessionEventKind::SystemMessage,
            timestamp_ms,
            json!({
                "approval_decided": {
                    "request_id": request_id.0,
                    "outcome": outcome,
                }
            }),
        );

        Ok(ApprovalDecision {
            request_id,
            outcome,
            effective_policy,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approval_requires_open_turn_and_never_bypasses_policy() {
        let mut log = SessionLog::new(Uuid::nil());
        let svc = ApprovalService::default();
        let req = ApprovalRequest {
            tool_name: "shell".into(),
            call_id: Some("c1".into()),
            reason: Some("run tests".into()),
            cancelled: false,
        };
        let allow_all: [fn(&ApprovalRequest) -> Option<ApprovalOutcome>; 1] =
            [|_| Some(ApprovalOutcome::AllowedOnce)];

        // Closed turn fails before appending anything.
        assert_eq!(
            svc.request(&mut log, 0, 0, &req, 10, &allow_all),
            Err(ApprovalError::NoOpenTurn)
        );
        assert!(log.events().is_empty());

        // Open turn with no answerers fails closed to Unavailable.
        log.append(0, 0, "t0", SessionEventKind::TurnStart, 1, json!({}));
        let empty: [fn(&ApprovalRequest) -> Option<ApprovalOutcome>; 0] = [];
        let d_unavail = svc.request(&mut log, 0, 1, &req, 11, &empty).unwrap();
        assert_eq!(d_unavail.outcome, ApprovalOutcome::Unavailable);
        assert!(!d_unavail.outcome.is_granted());

        // Policy `never` rejects deterministically even when an answerer allows.
        set_approval_policy(&mut log, 0, 2, ApprovalPolicy::Never, Some("delegation"), 12);
        let d_never = svc.request(&mut log, 0, 3, &req, 13, &allow_all).unwrap();
        assert_eq!(d_never.outcome, ApprovalOutcome::Rejected);
        assert_eq!(d_never.effective_policy, ApprovalPolicy::Never);

        // Switching back to `ask` lets the answerer grant AllowedOnce.
        set_approval_policy(&mut log, 0, 4, ApprovalPolicy::Ask, None, 14);
        let d_ok = svc.request(&mut log, 0, 5, &req, 15, &allow_all).unwrap();
        assert_eq!(d_ok.outcome, ApprovalOutcome::AllowedOnce);
        assert!(d_ok.outcome.is_granted());

        // Every request logged its exact asked/decided pair.
        assert_eq!(
            log.events()
                .iter()
                .filter(|e| e.payload.get("approval_asked").is_some())
                .count(),
            3
        );
        assert_eq!(
            log.events()
                .iter()
                .filter(|e| e.payload.get("approval_decided").is_some())
                .count(),
            3
        );
    }

    #[test]
    fn approval_cancellation_settles_cancelled_immediately() {
        let mut log = SessionLog::new(Uuid::nil());
        log.append(0, 0, "t0", SessionEventKind::TurnStart, 1, json!({}));
        let svc = ApprovalService::default();
        let req = ApprovalRequest {
            tool_name: "write_file".into(),
            call_id: None,
            reason: None,
            cancelled: true,
        };
        let allow_all: [fn(&ApprovalRequest) -> Option<ApprovalOutcome>; 1] =
            [|_| Some(ApprovalOutcome::AllowedOnce)];
        let decision = svc.request(&mut log, 0, 1, &req, 2, &allow_all).unwrap();
        assert_eq!(decision.outcome, ApprovalOutcome::Cancelled);
    }
}
