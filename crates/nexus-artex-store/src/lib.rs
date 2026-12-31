// SPDX-License-Identifier: Apache-2.0

//! NexusZT ARTEX persistence layer.
//!
//! Store traits + [`MemoryStore`] (tests/dev) and [`SqliteStore`] stubs for the
//! clean-room ARTEX schema (18 tables).
//!
//! # Design constraints (mirroring `nexus-acp` discipline)
//!
//! - `forbid(unsafe_code)` — no FFI, no unsafe blocks.
//! - Fail-closed: any persistence failure yields an error, never silent
//!   degradation.
//! - All store traits are object-safe where possible so higher layers can
//!   swap backends (PostgreSQL via nx-platform, or SqliteStore for dev).
//! - Clean-room concept-level design: no ARTEX Go source copied.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use tracing::debug;
use uuid::Uuid;

// ===========================================================================
// Domain types (re-exported from nexus-artex-core where relevant)
// ===========================================================================

use nexus_artex_core::{Budget, CapabilityPayload, EdgeRel, FactSubtype, NodeKind};

// ===========================================================================
// Store errors
// ===========================================================================

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("not found: {0}")]
    NotFound(String),
    #[error("already exists: {0}")]
    AlreadyExists(String),
    #[error("constraint violation: {0}")]
    ConstraintViolation(String),
    #[error("store failure: {0}")]
    StoreFailure(String),
    #[error("migration failure: {0}")]
    MigrationFailure(String),
}

pub type StoreResult<T> = Result<T, StoreError>;

// ===========================================================================
// Domain structs (mirroring the 18-table clean-room schema)
// ===========================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtexTask {
    pub id: Uuid,
    pub goal: String,
    pub scope: String,
    pub created_at: u64,
    pub updated_at: u64,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtexGoal {
    pub id: Uuid,
    pub task_id: Uuid,
    pub text: String,
    pub vuln_class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtexExploration {
    pub id: Uuid,
    pub task_id: Uuid,
    pub root_node_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtexNode {
    pub id: Uuid,
    pub exploration_id: Uuid,
    pub kind: NodeKind,
    pub state: String,
    pub payload: serde_json::Value,
    pub fact_subtype: Option<FactSubtype>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtexEdge {
    pub id: Uuid,
    pub exploration_id: Uuid,
    pub rel: EdgeRel,
    pub source_id: Uuid,
    pub target_id: Uuid,
    pub payload: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtexIntent {
    pub id: Uuid,
    pub exploration_id: Uuid,
    pub goal_text: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtexFact {
    pub id: Uuid,
    pub exploration_id: Uuid,
    pub intent_id: Option<Uuid>,
    pub subtype: Option<FactSubtype>,
    pub payload: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtexAsset {
    pub id: Uuid,
    pub task_id: Uuid,
    pub kind: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtexExchange {
    pub id: Uuid,
    pub task_id: Uuid,
    pub request_hash: String,
    pub response_hash: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtexFinding {
    pub id: Uuid,
    pub task_id: Uuid,
    pub title: String,
    pub severity: String,
    pub status: String,
    pub receipt_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtexFindingTraffic {
    pub id: Uuid,
    pub finding_id: Uuid,
    pub exchange_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtexCapability {
    pub id: Uuid,
    pub task_id: Uuid,
    pub payload: CapabilityPayload,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtexInterceptRule {
    pub id: Uuid,
    pub task_id: Uuid,
    pub priority: u64,
    pub action: String,
    pub subject: String,
    pub context: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtexInterceptPending {
    pub id: Uuid,
    pub rule_id: Uuid,
    pub call_id: String,
    pub decision: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtexBudget {
    pub id: Uuid,
    pub task_id: Uuid,
    pub tokens: u64,
    pub turns: u64,
    pub cost_micros: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtexBudgetCharge {
    pub id: Uuid,
    pub budget_id: Uuid,
    pub tokens: u64,
    pub turns: u64,
    pub cost_micros: u64,
    pub charged_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtexLesson {
    pub id: Uuid,
    pub task_id: Uuid,
    pub title: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtexReceiptAnchor {
    pub id: Uuid,
    pub task_id: Uuid,
    pub receipt_hash: String,
    pub anchor_ref: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtexUser {
    pub id: Uuid,
    pub name: String,
    pub email: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtexSession {
    pub id: Uuid,
    pub user_id: Uuid,
    pub task_id: Option<Uuid>,
    pub created_at: u64,
}

// ===========================================================================
// Store traits
// ===========================================================================

#[async_trait::async_trait]
pub trait TaskStore: Send + Sync {
    async fn create_task(&self, task: &ArtexTask) -> StoreResult<Uuid>;
    async fn get_task(&self, id: Uuid) -> StoreResult<Option<ArtexTask>>;
    async fn list_tasks(&self) -> StoreResult<Vec<ArtexTask>>;
    async fn update_task(&self, task: &ArtexTask) -> StoreResult<()>;
}

#[async_trait::async_trait]
pub trait GoalStore: Send + Sync {
    async fn create_goal(&self, goal: &ArtexGoal) -> StoreResult<Uuid>;
    async fn get_goal(&self, id: Uuid) -> StoreResult<Option<ArtexGoal>>;
    async fn list_goals_for_task(&self, task_id: Uuid) -> StoreResult<Vec<ArtexGoal>>;
}

#[async_trait::async_trait]
pub trait ExplorationStore: Send + Sync {
    async fn create_exploration(&self, exp: &ArtexExploration) -> StoreResult<Uuid>;
    async fn get_exploration(&self, id: Uuid) -> StoreResult<Option<ArtexExploration>>;
}

#[async_trait::async_trait]
pub trait NodeStore: Send + Sync {
    async fn create_node(&self, node: &ArtexNode) -> StoreResult<Uuid>;
    async fn get_node(&self, id: Uuid) -> StoreResult<Option<ArtexNode>>;
    async fn list_nodes_for_exploration(&self, exp_id: Uuid) -> StoreResult<Vec<ArtexNode>>;
}

#[async_trait::async_trait]
pub trait EdgeStore: Send + Sync {
    async fn create_edge(&self, edge: &ArtexEdge) -> StoreResult<Uuid>;
    async fn get_edge(&self, id: Uuid) -> StoreResult<Option<ArtexEdge>>;
    async fn list_edges_for_exploration(&self, exp_id: Uuid) -> StoreResult<Vec<ArtexEdge>>;
}

#[async_trait::async_trait]
pub trait IntentStore: Send + Sync {
    async fn create_intent(&self, intent: &ArtexIntent) -> StoreResult<Uuid>;
    async fn get_intent(&self, id: Uuid) -> StoreResult<Option<ArtexIntent>>;
    async fn list_intents_for_exploration(&self, exp_id: Uuid) -> StoreResult<Vec<ArtexIntent>>;
}

#[async_trait::async_trait]
pub trait FactStore: Send + Sync {
    async fn create_fact(&self, fact: &ArtexFact) -> StoreResult<Uuid>;
    async fn get_fact(&self, id: Uuid) -> StoreResult<Option<ArtexFact>>;
    async fn list_facts_for_exploration(&self, exp_id: Uuid) -> StoreResult<Vec<ArtexFact>>;
}

#[async_trait::async_trait]
pub trait AssetStore: Send + Sync {
    async fn create_asset(&self, asset: &ArtexAsset) -> StoreResult<Uuid>;
    async fn list_assets_for_task(&self, task_id: Uuid) -> StoreResult<Vec<ArtexAsset>>;
}

#[async_trait::async_trait]
pub trait ExchangeStore: Send + Sync {
    async fn create_exchange(&self, ex: &ArtexExchange) -> StoreResult<Uuid>;
    async fn get_exchange(&self, id: Uuid) -> StoreResult<Option<ArtexExchange>>;
}

#[async_trait::async_trait]
pub trait FindingStore: Send + Sync {
    async fn create_finding(&self, finding: &ArtexFinding) -> StoreResult<Uuid>;
    async fn get_finding(&self, id: Uuid) -> StoreResult<Option<ArtexFinding>>;
    async fn list_findings_for_task(&self, task_id: Uuid) -> StoreResult<Vec<ArtexFinding>>;
}

#[async_trait::async_trait]
pub trait FindingTrafficStore: Send + Sync {
    async fn create_finding_traffic(&self, binding: &ArtexFindingTraffic) -> StoreResult<Uuid>;
    async fn list_traffic_for_finding(&self, finding_id: Uuid) -> StoreResult<Vec<ArtexFindingTraffic>>;
}

#[async_trait::async_trait]
pub trait CapabilityStore: Send + Sync {
    async fn create_capability(&self, cap: &ArtexCapability) -> StoreResult<Uuid>;
    async fn list_capabilities_for_task(&self, task_id: Uuid) -> StoreResult<Vec<ArtexCapability>>;
}

#[async_trait::async_trait]
pub trait InterceptRuleStore: Send + Sync {
    async fn create_rule(&self, rule: &ArtexInterceptRule) -> StoreResult<Uuid>;
    async fn list_rules_for_task(&self, task_id: Uuid) -> StoreResult<Vec<ArtexInterceptRule>>;
}

#[async_trait::async_trait]
pub trait InterceptPendingStore: Send + Sync {
    async fn create_pending(&self, pending: &ArtexInterceptPending) -> StoreResult<Uuid>;
    async fn get_pending(&self, id: Uuid) -> StoreResult<Option<ArtexInterceptPending>>;
    async fn decide_pending(&self, id: Uuid, decision: String) -> StoreResult<()>;
}

#[async_trait::async_trait]
pub trait BudgetStore: Send + Sync {
    async fn create_budget(&self, budget: &ArtexBudget) -> StoreResult<Uuid>;
    async fn get_budget(&self, id: Uuid) -> StoreResult<Option<ArtexBudget>>;
    async fn charge_budget(&self, charge: &ArtexBudgetCharge) -> StoreResult<Uuid>;
}

#[async_trait::async_trait]
pub trait LessonStore: Send + Sync {
    async fn create_lesson(&self, lesson: &ArtexLesson) -> StoreResult<Uuid>;
    async fn list_lessons_for_task(&self, task_id: Uuid) -> StoreResult<Vec<ArtexLesson>>;
}

#[async_trait::async_trait]
pub trait ReceiptAnchorStore: Send + Sync {
    async fn create_anchor(&self, anchor: &ArtexReceiptAnchor) -> StoreResult<Uuid>;
    async fn get_anchor_for_task(&self, task_id: Uuid) -> StoreResult<Option<ArtexReceiptAnchor>>;
}

#[async_trait::async_trait]
pub trait UserStore: Send + Sync {
    async fn create_user(&self, user: &ArtexUser) -> StoreResult<Uuid>;
    async fn get_user(&self, id: Uuid) -> StoreResult<Option<ArtexUser>>;
}

#[async_trait::async_trait]
pub trait SessionStore: Send + Sync {
    async fn create_session(&self, session: &ArtexSession) -> StoreResult<Uuid>;
    async fn get_session(&self, id: Uuid) -> StoreResult<Option<ArtexSession>>;
}

// ===========================================================================
// MemoryStore (in-memory, for tests/dev)
// ===========================================================================

#[derive(Debug, Default)]
pub struct MemoryStore {
    tasks: Mutex<BTreeMap<Uuid, ArtexTask>>,
    goals: Mutex<BTreeMap<Uuid, ArtexGoal>>,
    explorations: Mutex<BTreeMap<Uuid, ArtexExploration>>,
    nodes: Mutex<BTreeMap<Uuid, ArtexNode>>,
    edges: Mutex<BTreeMap<Uuid, ArtexEdge>>,
    intents: Mutex<BTreeMap<Uuid, ArtexIntent>>,
    facts: Mutex<BTreeMap<Uuid, ArtexFact>>,
    assets: Mutex<BTreeMap<Uuid, ArtexAsset>>,
    exchanges: Mutex<BTreeMap<Uuid, ArtexExchange>>,
    findings: Mutex<BTreeMap<Uuid, ArtexFinding>>,
    finding_traffic: Mutex<BTreeMap<Uuid, ArtexFindingTraffic>>,
    capabilities: Mutex<BTreeMap<Uuid, ArtexCapability>>,
    intercept_rules: Mutex<BTreeMap<Uuid, ArtexInterceptRule>>,
    intercept_pending: Mutex<BTreeMap<Uuid, ArtexInterceptPending>>,
    budgets: Mutex<BTreeMap<Uuid, ArtexBudget>>,
    budget_charges: Mutex<BTreeMap<Uuid, ArtexBudgetCharge>>,
    lessons: Mutex<BTreeMap<Uuid, ArtexLesson>>,
    receipt_anchors: Mutex<BTreeMap<Uuid, ArtexReceiptAnchor>>,
    users: Mutex<BTreeMap<Uuid, ArtexUser>>,
    sessions: Mutex<BTreeMap<Uuid, ArtexSession>>,
}

impl MemoryStore {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait::async_trait]
impl TaskStore for MemoryStore {
    async fn create_task(&self, task: &ArtexTask) -> StoreResult<Uuid> {
        let id = task.id;
        self.tasks.lock().unwrap().insert(id, task.clone());
        Ok(id)
    }
    async fn get_task(&self, id: Uuid) -> StoreResult<Option<ArtexTask>> {
        Ok(self.tasks.lock().unwrap().get(&id).cloned())
    }
    async fn list_tasks(&self) -> StoreResult<Vec<ArtexTask>> {
        Ok(self.tasks.lock().unwrap().values().cloned().collect())
    }
    async fn update_task(&self, task: &ArtexTask) -> StoreResult<()> {
        self.tasks.lock().unwrap().insert(task.id, task.clone());
        Ok(())
    }
}

#[async_trait::async_trait]
impl GoalStore for MemoryStore {
    async fn create_goal(&self, goal: &ArtexGoal) -> StoreResult<Uuid> {
        let id = goal.id;
        self.goals.lock().unwrap().insert(id, goal.clone());
        Ok(id)
    }
    async fn get_goal(&self, id: Uuid) -> StoreResult<Option<ArtexGoal>> {
        Ok(self.goals.lock().unwrap().get(&id).cloned())
    }
    async fn list_goals_for_task(&self, task_id: Uuid) -> StoreResult<Vec<ArtexGoal>> {
        Ok(self
            .goals
            .lock()
            .unwrap()
            .values()
            .filter(|g| g.task_id == task_id)
            .cloned()
            .collect())
    }
}

#[async_trait::async_trait]
impl ExplorationStore for MemoryStore {
    async fn create_exploration(&self, exp: &ArtexExploration) -> StoreResult<Uuid> {
        let id = exp.id;
        self.explorations.lock().unwrap().insert(id, exp.clone());
        Ok(id)
    }
    async fn get_exploration(&self, id: Uuid) -> StoreResult<Option<ArtexExploration>> {
        Ok(self.explorations.lock().unwrap().get(&id).cloned())
    }
}

#[async_trait::async_trait]
impl NodeStore for MemoryStore {
    async fn create_node(&self, node: &ArtexNode) -> StoreResult<Uuid> {
        let id = node.id;
        self.nodes.lock().unwrap().insert(id, node.clone());
        Ok(id)
    }
    async fn get_node(&self, id: Uuid) -> StoreResult<Option<ArtexNode>> {
        Ok(self.nodes.lock().unwrap().get(&id).cloned())
    }
    async fn list_nodes_for_exploration(&self, exp_id: Uuid) -> StoreResult<Vec<ArtexNode>> {
        Ok(self
            .nodes
            .lock()
            .unwrap()
            .values()
            .filter(|n| n.exploration_id == exp_id)
            .cloned()
            .collect())
    }
}

#[async_trait::async_trait]
impl EdgeStore for MemoryStore {
    async fn create_edge(&self, edge: &ArtexEdge) -> StoreResult<Uuid> {
        let id = edge.id;
        self.edges.lock().unwrap().insert(id, edge.clone());
        Ok(id)
    }
    async fn get_edge(&self, id: Uuid) -> StoreResult<Option<ArtexEdge>> {
        Ok(self.edges.lock().unwrap().get(&id).cloned())
    }
    async fn list_edges_for_exploration(&self, exp_id: Uuid) -> StoreResult<Vec<ArtexEdge>> {
        Ok(self
            .edges
            .lock()
            .unwrap()
            .values()
            .filter(|e| e.exploration_id == exp_id)
            .cloned()
            .collect())
    }
}

#[async_trait::async_trait]
impl IntentStore for MemoryStore {
    async fn create_intent(&self, intent: &ArtexIntent) -> StoreResult<Uuid> {
        let id = intent.id;
        self.intents.lock().unwrap().insert(id, intent.clone());
        Ok(id)
    }
    async fn get_intent(&self, id: Uuid) -> StoreResult<Option<ArtexIntent>> {
        Ok(self.intents.lock().unwrap().get(&id).cloned())
    }
    async fn list_intents_for_exploration(&self, exp_id: Uuid) -> StoreResult<Vec<ArtexIntent>> {
        Ok(self
            .intents
            .lock()
            .unwrap()
            .values()
            .filter(|i| i.exploration_id == exp_id)
            .cloned()
            .collect())
    }
}

#[async_trait::async_trait]
impl FactStore for MemoryStore {
    async fn create_fact(&self, fact: &ArtexFact) -> StoreResult<Uuid> {
        let id = fact.id;
        self.facts.lock().unwrap().insert(id, fact.clone());
        Ok(id)
    }
    async fn get_fact(&self, id: Uuid) -> StoreResult<Option<ArtexFact>> {
        Ok(self.facts.lock().unwrap().get(&id).cloned())
    }
    async fn list_facts_for_exploration(&self, exp_id: Uuid) -> StoreResult<Vec<ArtexFact>> {
        Ok(self
            .facts
            .lock()
            .unwrap()
            .values()
            .filter(|f| f.exploration_id == exp_id)
            .cloned()
            .collect())
    }
}

#[async_trait::async_trait]
impl AssetStore for MemoryStore {
    async fn create_asset(&self, asset: &ArtexAsset) -> StoreResult<Uuid> {
        let id = asset.id;
        self.assets.lock().unwrap().insert(id, asset.clone());
        Ok(id)
    }
    async fn list_assets_for_task(&self, task_id: Uuid) -> StoreResult<Vec<ArtexAsset>> {
        Ok(self
            .assets
            .lock()
            .unwrap()
            .values()
            .filter(|a| a.task_id == task_id)
            .cloned()
            .collect())
    }
}

#[async_trait::async_trait]
impl ExchangeStore for MemoryStore {
    async fn create_exchange(&self, ex: &ArtexExchange) -> StoreResult<Uuid> {
        let id = ex.id;
        self.exchanges.lock().unwrap().insert(id, ex.clone());
        Ok(id)
    }
    async fn get_exchange(&self, id: Uuid) -> StoreResult<Option<ArtexExchange>> {
        Ok(self.exchanges.lock().unwrap().get(&id).cloned())
    }
}

#[async_trait::async_trait]
impl FindingStore for MemoryStore {
    async fn create_finding(&self, finding: &ArtexFinding) -> StoreResult<Uuid> {
        let id = finding.id;
        self.findings.lock().unwrap().insert(id, finding.clone());
        Ok(id)
    }
    async fn get_finding(&self, id: Uuid) -> StoreResult<Option<ArtexFinding>> {
        Ok(self.findings.lock().unwrap().get(&id).cloned())
    }
    async fn list_findings_for_task(&self, task_id: Uuid) -> StoreResult<Vec<ArtexFinding>> {
        Ok(self
            .findings
            .lock()
            .unwrap()
            .values()
            .filter(|f| f.task_id == task_id)
            .cloned()
            .collect())
    }
}

#[async_trait::async_trait]
impl FindingTrafficStore for MemoryStore {
    async fn create_finding_traffic(&self, binding: &ArtexFindingTraffic) -> StoreResult<Uuid> {
        let id = binding.id;
        self.finding_traffic.lock().unwrap().insert(id, binding.clone());
        Ok(id)
    }
    async fn list_traffic_for_finding(&self, finding_id: Uuid) -> StoreResult<Vec<ArtexFindingTraffic>> {
        Ok(self
            .finding_traffic
            .lock()
            .unwrap()
            .values()
            .filter(|b| b.finding_id == finding_id)
            .cloned()
            .collect())
    }
}

#[async_trait::async_trait]
impl CapabilityStore for MemoryStore {
    async fn create_capability(&self, cap: &ArtexCapability) -> StoreResult<Uuid> {
        let id = cap.id;
        self.capabilities.lock().unwrap().insert(id, cap.clone());
        Ok(id)
    }
    async fn list_capabilities_for_task(&self, task_id: Uuid) -> StoreResult<Vec<ArtexCapability>> {
        Ok(self
            .capabilities
            .lock()
            .unwrap()
            .values()
            .filter(|c| c.task_id == task_id)
            .cloned()
            .collect())
    }
}

#[async_trait::async_trait]
impl InterceptRuleStore for MemoryStore {
    async fn create_rule(&self, rule: &ArtexInterceptRule) -> StoreResult<Uuid> {
        let id = rule.id;
        self.intercept_rules.lock().unwrap().insert(id, rule.clone());
        Ok(id)
    }
    async fn list_rules_for_task(&self, task_id: Uuid) -> StoreResult<Vec<ArtexInterceptRule>> {
        Ok(self
            .intercept_rules
            .lock()
            .unwrap()
            .values()
            .filter(|r| r.task_id == task_id)
            .cloned()
            .collect())
    }
}

#[async_trait::async_trait]
impl InterceptPendingStore for MemoryStore {
    async fn create_pending(&self, pending: &ArtexInterceptPending) -> StoreResult<Uuid> {
        let id = pending.id;
        self.intercept_pending.lock().unwrap().insert(id, pending.clone());
        Ok(id)
    }
    async fn get_pending(&self, id: Uuid) -> StoreResult<Option<ArtexInterceptPending>> {
        Ok(self.intercept_pending.lock().unwrap().get(&id).cloned())
    }
    async fn decide_pending(&self, id: Uuid, decision: String) -> StoreResult<()> {
        let mut map = self.intercept_pending.lock().unwrap();
        if let Some(p) = map.get_mut(&id) {
            p.decision = Some(decision);
            Ok(())
        } else {
            Err(StoreError::NotFound(id.to_string()))
        }
    }
}

#[async_trait::async_trait]
impl BudgetStore for MemoryStore {
    async fn create_budget(&self, budget: &ArtexBudget) -> StoreResult<Uuid> {
        let id = budget.id;
        self.budgets.lock().unwrap().insert(id, budget.clone());
        Ok(id)
    }
    async fn get_budget(&self, id: Uuid) -> StoreResult<Option<ArtexBudget>> {
        Ok(self.budgets.lock().unwrap().get(&id).cloned())
    }
    async fn charge_budget(&self, charge: &ArtexBudgetCharge) -> StoreResult<Uuid> {
        let id = charge.id;
        self.budget_charges.lock().unwrap().insert(id, charge.clone());
        Ok(id)
    }
}

#[async_trait::async_trait]
impl LessonStore for MemoryStore {
    async fn create_lesson(&self, lesson: &ArtexLesson) -> StoreResult<Uuid> {
        let id = lesson.id;
        self.lessons.lock().unwrap().insert(id, lesson.clone());
        Ok(id)
    }
    async fn list_lessons_for_task(&self, task_id: Uuid) -> StoreResult<Vec<ArtexLesson>> {
        Ok(self
            .lessons
            .lock()
            .unwrap()
            .values()
            .filter(|l| l.task_id == task_id)
            .cloned()
            .collect())
    }
}

#[async_trait::async_trait]
impl ReceiptAnchorStore for MemoryStore {
    async fn create_anchor(&self, anchor: &ArtexReceiptAnchor) -> StoreResult<Uuid> {
        let id = anchor.id;
        self.receipt_anchors.lock().unwrap().insert(id, anchor.clone());
        Ok(id)
    }
    async fn get_anchor_for_task(&self, task_id: Uuid) -> StoreResult<Option<ArtexReceiptAnchor>> {
        Ok(self
            .receipt_anchors
            .lock()
            .unwrap()
            .values()
            .find(|a| a.task_id == task_id)
            .cloned())
    }
}

#[async_trait::async_trait]
impl UserStore for MemoryStore {
    async fn create_user(&self, user: &ArtexUser) -> StoreResult<Uuid> {
        let id = user.id;
        self.users.lock().unwrap().insert(id, user.clone());
        Ok(id)
    }
    async fn get_user(&self, id: Uuid) -> StoreResult<Option<ArtexUser>> {
        Ok(self.users.lock().unwrap().get(&id).cloned())
    }
}

#[async_trait::async_trait]
impl SessionStore for MemoryStore {
    async fn create_session(&self, session: &ArtexSession) -> StoreResult<Uuid> {
        let id = session.id;
        self.sessions.lock().unwrap().insert(id, session.clone());
        Ok(id)
    }
    async fn get_session(&self, id: Uuid) -> StoreResult<Option<ArtexSession>> {
        Ok(self.sessions.lock().unwrap().get(&id).cloned())
    }
}

// ===========================================================================
// SqliteStore (stub)
// ===========================================================================

#[derive(Debug)]
pub struct SqliteStore {
    _db_path: String,
}

impl SqliteStore {
    pub fn new(_db_path: &str) -> StoreResult<Self> {
        Err(StoreError::StoreFailure(
            "SqliteStore not yet implemented; use MemoryStore for dev/tests".into(),
        ))
    }
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn task_crud() {
        let store = MemoryStore::new();
        let task = ArtexTask {
            id: Uuid::new_v4(),
            goal: "test goal".into(),
            scope: "example.com".into(),
            created_at: 1,
            updated_at: 1,
            status: "open".into(),
        };
        let id = store.create_task(&task).await.unwrap();
        let got = store.get_task(id).await.unwrap().unwrap();
        assert_eq!(got.goal, "test goal");
        let list = store.list_tasks().await.unwrap();
        assert_eq!(list.len(), 1);
    }

    #[tokio::test]
    async fn goal_for_task() {
        let store = MemoryStore::new();
        let task_id = Uuid::new_v4();
        store
            .create_task(&ArtexTask {
                id: task_id,
                goal: "g".into(),
                scope: "s".into(),
                created_at: 1,
                updated_at: 1,
                status: "open".into(),
            })
            .await
            .unwrap();
        let goal_id = Uuid::new_v4();
        store
            .create_goal(&ArtexGoal {
                id: goal_id,
                task_id,
                text: "goal text".into(),
                vuln_class: None,
            })
            .await
            .unwrap();
        let goals = store.list_goals_for_task(task_id).await.unwrap();
        assert_eq!(goals.len(), 1);
        assert_eq!(goals[0].text, "goal text");
    }

    #[tokio::test]
    async fn node_edge_link() {
        let store = MemoryStore::new();
        let exp_id = Uuid::new_v4();
        store
            .create_exploration(&ArtexExploration {
                id: exp_id,
                task_id: Uuid::new_v4(),
                root_node_id: None,
            })
            .await
            .unwrap();
        let node_id = Uuid::new_v4();
        store
            .create_node(&ArtexNode {
                id: node_id,
                exploration_id: exp_id,
                kind: NodeKind::Goal,
                state: "active".into(),
                payload: serde_json::json!({}),
                fact_subtype: None,
            })
            .await
            .unwrap();
        let edge_id = Uuid::new_v4();
        let target_id = Uuid::new_v4();
        store
            .create_edge(&ArtexEdge {
                id: edge_id,
                exploration_id: exp_id,
                rel: EdgeRel::Spawns,
                source_id: node_id,
                target_id,
                payload: serde_json::json!({}),
            })
            .await
            .unwrap();
        let nodes = store.list_nodes_for_exploration(exp_id).await.unwrap();
        assert_eq!(nodes.len(), 1);
        let edges = store.list_edges_for_exploration(exp_id).await.unwrap();
        assert_eq!(edges.len(), 1);
    }

    #[tokio::test]
    async fn finding_traffic_binding() {
        let store = MemoryStore::new();
        let finding_id = Uuid::new_v4();
        let exchange_id = Uuid::new_v4();
        store
            .create_finding(&ArtexFinding {
                id: finding_id,
                task_id: Uuid::new_v4(),
                title: "finding".into(),
                severity: "high".into(),
                status: "open".into(),
                receipt_id: None,
            })
            .await
            .unwrap();
        store
            .create_exchange(&ArtexExchange {
                id: exchange_id,
                task_id: Uuid::new_v4(),
                request_hash: "req".into(),
                response_hash: "resp".into(),
                timestamp: 1,
            })
            .await
            .unwrap();
        store
            .create_finding_traffic(&ArtexFindingTraffic {
                id: Uuid::new_v4(),
                finding_id,
                exchange_id,
            })
            .await
            .unwrap();
        let bindings = store.list_traffic_for_finding(finding_id).await.unwrap();
        assert_eq!(bindings.len(), 1);
        assert_eq!(bindings[0].exchange_id, exchange_id);
    }

    #[tokio::test]
    async fn sqlite_store_not_implemented() {
        let err = SqliteStore::new(":memory:").unwrap_err();
        assert!(matches!(err, StoreError::StoreFailure(_)));
    }
}
