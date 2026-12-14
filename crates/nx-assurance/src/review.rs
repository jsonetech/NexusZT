#![forbid(unsafe_code)]

use alloc::string::String;
use serde::{Deserialize, Serialize};

/// First-stage review view. Structurally omits agent recommendation to prevent anchoring.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvidenceView {
    pub tool_kind: String,
    pub target_rel: String,
    pub params_hash: [u8; 32],
    pub dissent: Option<String>,
}

/// Type-level witness that the reviewer acknowledged the evidence before seeing the recommendation.
pub struct EvidenceAcknowledged {
    _private: (),
}

/// Second-stage view, only constructible via `EvidenceView::acknowledge`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecommendationView {
    pub policy_verdict: String,
    pub rule_id: String,
    pub agent_rationale: Option<String>,
}

impl EvidenceView {
    pub fn acknowledge(
        self,
        reviewer_note: &str,
        rec: RecommendationView,
    ) -> Result<(EvidenceAcknowledged, RecommendationView), &'static str> {
        if reviewer_note.trim().is_empty() {
            return Err("reviewer must articulate what they observed");
        }
        Ok((EvidenceAcknowledged { _private: () }, rec))
    }
}

/// Forced-choice review decision. No `Default`, no `ApproveAll`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReviewChoice {
    Approve { reason: Option<String> },
    Edit { feedback: String },
    Reject { reason: String },
    Escalate { to: String, reason: String },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Provenance {
    Real,
    Honeypot { id: String },
}

/// Reviewer UI item: `provenance` is structurally absent.
#[derive(Clone, Debug)]
pub struct ReviewItem {
    pub evidence: EvidenceView,
}

/// Auditor item: includes `provenance` to compute Catch Rate (CR) without gamification.
#[derive(Clone, Debug)]
pub struct AuditItem {
    pub seq: u64,
    pub provenance: Provenance,
    pub choice: ReviewChoice,
}

/// Verifies MOR's 5th criterion: the system honored the human override.
pub fn verify_fifth_mor_criterion(choice: &ReviewChoice, final_outcome_allowed: bool) -> bool {
    match choice {
        ReviewChoice::Reject { .. } | ReviewChoice::Edit { .. } | ReviewChoice::Escalate { .. } => {
            !final_outcome_allowed
        }
        ReviewChoice::Approve { .. } => final_outcome_allowed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evidence_acknowledge_gates_recommendation_and_mor_criterion() {
        let ev = EvidenceView {
            tool_kind: "delete".into(),
            target_rel: "src/main.rs".into(),
            params_hash: [3u8; 32],
            dissent: Some("O3.binding_violation".into()),
        };
        let rec = RecommendationView {
            policy_verdict: "deny".into(),
            rule_id: "K1.deny_kind".into(),
            agent_rationale: None,
        };
        assert!(ev.clone().acknowledge("   ", rec.clone()).is_err());
        let (_witness, _rec) = ev.acknowledge("checked target", rec).unwrap();

        let reject = ReviewChoice::Reject {
            reason: "unsafe delete".into(),
        };
        assert!(verify_fifth_mor_criterion(&reject, false));
        assert!(!verify_fifth_mor_criterion(&reject, true));
    }
}
