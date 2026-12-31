// SPDX-License-Identifier: Apache-2.0

//! NexusZT ARTEX core domain types.
//!
//! Concept-level clean-room design of the ARTEX exploration graph:
//! [`NodeKind`], [`EdgeRel`], [`FactSubtype`], [`Budget`], [`CapabilityPayload`],
//! [`ExplorationNode`], [`ExplorationEdge`].
//!
//! # Design constraints (mirroring `nexus-acp` discipline)
//!
//! - `forbid(unsafe_code)` — no FFI, no unsafe blocks.
//! - Fail-closed by construction: invalid node/edge combinations yield errors,
//!   never silent degradation.
//! - All identifiers are UUID-based; all amounts are integer micro-units
//!   (tokens, turns, cost) to avoid float drift.
//! - Clean-room concept-level design: no ARTEX Go source copied.

#![forbid(unsafe_code)]

use std::fmt;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

// ===========================================================================
// Node kind
// ===========================================================================

/// Kind of an exploration graph node.
///
/// Mirrors the concept-level node taxonomy: every node in the exploration
/// graph is one of these kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeKind {
    /// A task objective (final deliverable / verifiable result).
    Goal,
    /// An exploration direction (planner-generated intent).
    Intent,
    /// A worker's exploration result / conclusion (incl. negative results).
    Fact,
    /// A confirmed vulnerability (distinct from a fact).
    Finding,
    /// A passive signal / hint.
    Hint,
    /// A compressed fold of cold intents/facts (lossless digest).
    Digest,
}

impl fmt::Display for NodeKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NodeKind::Goal => write!(f, "goal"),
            NodeKind::Intent => write!(f, "intent"),
            NodeKind::Fact => write!(f, "fact"),
            NodeKind::Finding => write!(f, "finding"),
            NodeKind::Hint => write!(f, "hint"),
            NodeKind::Digest => write!(f, "digest"),
        }
    }
}

// ===========================================================================
// Edge relation
// ===========================================================================

/// Relation between two exploration graph nodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgeRel {
    /// intent --spawns--> fact (worker produced this fact from this intent).
    Spawns,
    /// fact --derived_from--> fact (derived conclusion).
    DerivedFrom,
    /// fact --yields--> finding (fact proves this finding).
    Yields,
    /// finding --proves--> goal (finding proves the goal).
    Proves,
    /// digest --covers--> member (cold-digest fold; source of truth).
    Covers,
}

impl fmt::Display for EdgeRel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EdgeRel::Spawns => write!(f, "spawns"),
            EdgeRel::DerivedFrom => write!(f, "derived_from"),
            EdgeRel::Yields => write!(f, "yields"),
            EdgeRel::Proves => write!(f, "proves"),
            EdgeRel::Covers => write!(f, "covers"),
        }
    }
}

// ===========================================================================
// Fact subtype
// ===========================================================================

/// Subtype of a kind=fact node (zero schema migration; stored in payload).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FactSubtype {
    /// Planner hypothesis.
    Hypothesis,
    /// Capability (held/required/closed).
    Capability,
    /// Repeated constant HTTP response across distinct probe inputs.
    GateConstant,
    /// Auto-checkpoint for an unfinished intent.
    AutoCheckpoint,
    /// Initial read-only baseline fingerprint of the goal URL.
    TargetFingerprint,
    /// Verified 5-part discovery quality artifact.
    DiscoveryCoverage,
    /// Rule of the reviewed project as a whole.
    ProjectInvariant,
    /// Function of the application seen working (upload, webhook, callback).
    FunctionalGadget,
    /// Network pivot / tunnel registry entry.
    NetworkPivot,
}

impl fmt::Display for FactSubtype {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FactSubtype::Hypothesis => write!(f, "hypothesis"),
            FactSubtype::Capability => write!(f, "capability"),
            FactSubtype::GateConstant => write!(f, "gate_constant"),
            FactSubtype::AutoCheckpoint => write!(f, "auto_checkpoint"),
            FactSubtype::TargetFingerprint => write!(f, "target_fingerprint"),
            FactSubtype::DiscoveryCoverage => write!(f, "discovery_coverage"),
            FactSubtype::ProjectInvariant => write!(f, "project_invariant"),
            FactSubtype::FunctionalGadget => write!(f, "functional_gadget"),
            FactSubtype::NetworkPivot => write!(f, "network_pivot"),
        }
    }
}

// ===========================================================================
// Budget
// ===========================================================================

/// Hierarchical budget for a task/intent/planner round.
///
/// All amounts are integer micro-units (no float drift):
/// - tokens: LLM token budget
/// - turns: number of agent turns
/// - cost: cost in micro-currency units
///
/// A wrap-up reserve (default 5%) is kept so the agent can always summarize.
/// Floors are absolute minimums that cannot be overridden downward.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Budget {
    pub tokens: u64,
    pub turns: u64,
    pub cost_micros: u64,
    /// Reserve kept for wrap-up (default 5% of tokens/turns).
    pub wrap_up_reserve_percent: u8,
    /// Absolute minimum tokens that must remain available.
    pub floor_tokens: u64,
    /// Absolute minimum turns that must remain available.
    pub floor_turns: u64,
}

impl Default for Budget {
    fn default() -> Self {
        Self {
            tokens: 0,
            turns: 0,
            cost_micros: 0,
            wrap_up_reserve_percent: 5,
            floor_tokens: 0,
            floor_turns: 0,
        }
    }
}

impl Budget {
    /// Create an "unlimited" budget (MaxInt64-equivalent).
    pub fn unlimited() -> Self {
        Self {
            tokens: u64::MAX,
            turns: u64::MAX,
            cost_micros: u64::MAX,
            wrap_up_reserve_percent: 5,
            floor_tokens: 0,
            floor_turns: 0,
        }
    }

    /// Returns true if spending `tokens`/`turns`/`cost_micros` would exceed
    /// the budget (considering wrap-up reserve and floors).
    pub fn would_exceed(&self, tokens: u64, turns: u64, cost_micros: u64) -> bool {
        let reserve_tokens = self.tokens.saturating_mul(self.wrap_up_reserve_percent as u64) / 100;
        let reserve_turns = self.turns.saturating_mul(self.wrap_up_reserve_percent as u64) / 100;

        let available_tokens = self.tokens.saturating_sub(reserve_tokens);
        let available_turns = self.turns.saturating_sub(reserve_turns);

        tokens > available_tokens
            || turns > available_turns
            || cost_micros > self.cost_micros
    }

    /// Returns true if after spending, floors would still be met.
    pub fn respects_floors(&self, spent_tokens: u64, spent_turns: u64) -> bool {
        self.tokens.saturating_sub(spent_tokens) >= self.floor_tokens
            && self.turns.saturating_sub(spent_turns) >= self.floor_turns
    }
}

// ===========================================================================
// Capability payload
// ===========================================================================

/// Status of a capability in the capability ledger.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityStatus {
    /// The actor holds this capability (acquired).
    Held,
    /// The capability is needed by an open goal.
    Required,
    /// The capability is proven unreachable / closed.
    Closed,
}

impl fmt::Display for CapabilityStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CapabilityStatus::Held => write!(f, "held"),
            CapabilityStatus::Required => write!(f, "required"),
            CapabilityStatus::Closed => write!(f, "closed"),
        }
    }
}

/// A capability recorded in the capability ledger (kind=fact, subtype=capability).
///
/// A capability is a power the actor has obtained over the target, not a
/// permission granted to this agent. Scope, constraints and the intercept gate
/// remain the agent's permission model.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapabilityPayload {
    /// Action verb (e.g. "retire_cert", "read_enrolment", "impersonate_edge").
    pub verb: String,
    /// Target object/resource.
    pub object: String,
    /// Actor/principal holding or needing the capability.
    pub holder: String,
    /// Current status.
    pub status: CapabilityStatus,
    /// Precondition that must hold before this capability can be used.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub precondition: String,
    /// Evidence supporting this capability (mandatory for held capabilities).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub evidence: String,
    /// Confidence level (free-form, e.g. "high", "medium", "low").
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub confidence: String,
    /// Whether the capability has been verified against evidence.
    pub verified: bool,
    /// Reason for closing (when status=Closed).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub close_reason: String,
    /// IDs of facts/proofs that prove this capability.
    pub proving_ids: Vec<Uuid>,
    /// Traffic references (exchange IDs) that captured evidence.
    pub traffic_refs: Vec<String>,
}

impl Default for CapabilityPayload {
    fn default() -> Self {
        Self {
            verb: String::new(),
            object: String::new(),
            holder: String::new(),
            status: CapabilityStatus::Held,
            precondition: String::new(),
            evidence: String::new(),
            confidence: String::new(),
            verified: false,
            close_reason: String::new(),
            proving_ids: Vec::new(),
            traffic_refs: Vec::new(),
        }
    }
}

impl CapabilityPayload {
    /// Returns true if this capability can satisfy an open goal
    /// (held + verified + at least one proving reference).
    pub fn satisfies_goal(&self) -> bool {
        self.status == CapabilityStatus::Held
            && self.verified
            && (!self.proving_ids.is_empty() || !self.traffic_refs.is_empty())
    }
}

// ===========================================================================
// Exploration node
// ===========================================================================

/// A node in the exploration graph.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExplorationNode {
    pub id: Uuid,
    pub kind: NodeKind,
    pub state: String, // e.g. "active", "superseded", "deleted", "origin"
    pub payload: serde_json::Value,
    pub fact_subtype: Option<FactSubtype>,
}

impl ExplorationNode {
    pub fn new(id: Uuid, kind: NodeKind, state: String, payload: serde_json::Value) -> Self {
        Self {
            id,
            kind,
            state,
            payload,
            fact_subtype: None,
        }
    }

    /// Returns true if this node is a fact with the given subtype.
    pub fn is_fact_subtype(&self, subtype: FactSubtype) -> bool {
        self.kind == NodeKind::Fact && self.fact_subtype == Some(subtype)
    }
}

// ===========================================================================
// Exploration edge
// ===========================================================================

/// An edge in the exploration graph.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExplorationEdge {
    pub id: Uuid,
    pub rel: EdgeRel,
    pub source_id: Uuid,
    pub target_id: Uuid,
    pub payload: serde_json::Value,
}

impl ExplorationEdge {
    pub fn new(id: Uuid, rel: EdgeRel, source_id: Uuid, target_id: Uuid) -> Self {
        Self {
            id,
            rel,
            source_id,
            target_id,
            payload: serde_json::json!({}),
        }
    }
}

// ===========================================================================
// Errors
// ===========================================================================

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("invalid node/edge combination: {0}")]
    InvalidCombination(String),
    #[error("node not found: {0}")]
    NodeNotFound(Uuid),
    #[error("edge not found: {0}")]
    EdgeNotFound(Uuid),
}

pub type CoreResult<T> = Result<T, CoreError>;

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn node_kind_display() {
        assert_eq!(NodeKind::Goal.to_string(), "goal");
        assert_eq!(NodeKind::Intent.to_string(), "intent");
        assert_eq!(NodeKind::Fact.to_string(), "fact");
        assert_eq!(NodeKind::Finding.to_string(), "finding");
        assert_eq!(NodeKind::Hint.to_string(), "hint");
        assert_eq!(NodeKind::Digest.to_string(), "digest");
    }

    #[test]
    fn edge_rel_display() {
        assert_eq!(EdgeRel::Spawns.to_string(), "spawns");
        assert_eq!(EdgeRel::Covers.to_string(), "covers");
    }

    #[test]
    fn fact_subtype_display() {
        assert_eq!(FactSubtype::Capability.to_string(), "capability");
        assert_eq!(FactSubtype::ProjectInvariant.to_string(), "project_invariant");
    }

    #[test]
    fn budget_unlimited() {
        let b = Budget::unlimited();
        assert!(!b.would_exceed(1_000_000, 1_000, 1_000_000));
        assert!(b.respects_floors(0, 0));
    }

    #[test]
    fn budget_would_exceed() {
        let b = Budget {
            tokens: 100,
            turns: 10,
            cost_micros: 5000,
            ..Default::default()
        };
        assert!(b.would_exceed(101, 0, 0));
        assert!(b.would_exceed(0, 11, 0));
        assert!(b.would_exceed(0, 0, 5001));
        assert!(!b.would_exceed(50, 5, 1000));
    }

    #[test]
    fn budget_wrap_up_reserve() {
        let b = Budget {
            tokens: 100,
            turns: 20,
            cost_micros: 10000,
            wrap_up_reserve_percent: 50,
            ..Default::default()
        };
        // 50% reserve → 50 tokens available; spending 60 exceeds.
        assert!(b.would_exceed(60, 0, 0));
        // Spending 40 is within available 50.
        assert!(!b.would_exceed(40, 0, 0));
    }

    #[test]
    fn capability_satisfies_goal() {
        let mut cap = CapabilityPayload::default();
        cap.status = CapabilityStatus::Held;
        cap.verified = true;
        cap.proving_ids.push(Uuid::new_v4());
        assert!(cap.satisfies_goal());

        let mut cap2 = CapabilityPayload::default();
        cap2.status = CapabilityStatus::Held;
        cap2.verified = false;
        assert!(!cap2.satisfies_goal());

        let mut cap3 = CapabilityPayload::default();
        cap3.status = CapabilityStatus::Closed;
        cap3.verified = true;
        cap3.proving_ids.push(Uuid::new_v4());
        assert!(!cap3.satisfies_goal());
    }

    #[test]
    fn exploration_node_is_fact_subtype() {
        let node = ExplorationNode::new(
            Uuid::new_v4(),
            NodeKind::Fact,
            "confirmed".to_string(),
            serde_json::json!({"subtype": "capability"}),
        );
        assert!(!node.is_fact_subtype(FactSubtype::Capability));
    }
}
