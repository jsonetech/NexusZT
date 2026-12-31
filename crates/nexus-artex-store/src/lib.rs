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
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

// ===========================================================================
// Domain types (re-exported from nexus-artex-core where relevant)
// ===========================================================================

use nexus_artex_core::{CapabilityPayload, EdgeRel, FactSubtype, NodeKind};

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
    async fn list_traffic_for_finding(
        &self,
        finding_id: Uuid,
    ) -> StoreResult<Vec<ArtexFindingTraffic>>;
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
        self.finding_traffic
            .lock()
            .unwrap()
            .insert(id, binding.clone());
        Ok(id)
    }
    async fn list_traffic_for_finding(
        &self,
        finding_id: Uuid,
    ) -> StoreResult<Vec<ArtexFindingTraffic>> {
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
        self.intercept_rules
            .lock()
            .unwrap()
            .insert(id, rule.clone());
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
        self.intercept_pending
            .lock()
            .unwrap()
            .insert(id, pending.clone());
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
        self.budget_charges
            .lock()
            .unwrap()
            .insert(id, charge.clone());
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
        self.receipt_anchors
            .lock()
            .unwrap()
            .insert(id, anchor.clone());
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
// SqliteStore (WAL + idempotent migrations, rusqlite 0.31 workspace pin)
// ===========================================================================

const SQLITE_SCHEMA_V1: &str = r#"
CREATE TABLE IF NOT EXISTS artex_schema_version (
    version INTEGER PRIMARY KEY
);
INSERT OR IGNORE INTO artex_schema_version (version) VALUES (1);

CREATE TABLE IF NOT EXISTS artex_tasks (
    id         TEXT PRIMARY KEY,
    goal       TEXT NOT NULL,
    scope      TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    status     TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS artex_goals (
    id         TEXT PRIMARY KEY,
    task_id    TEXT NOT NULL,
    text       TEXT NOT NULL,
    vuln_class TEXT NOT NULL,
    FOREIGN KEY(task_id) REFERENCES artex_tasks(id)
);

CREATE TABLE IF NOT EXISTS artex_findings (
    id         TEXT PRIMARY KEY,
    task_id    TEXT NOT NULL,
    title      TEXT NOT NULL,
    severity   TEXT NOT NULL,
    status     TEXT NOT NULL,
    receipt_id TEXT,
    FOREIGN KEY(task_id) REFERENCES artex_tasks(id)
);

CREATE TABLE IF NOT EXISTS artex_finding_traffic (
    id          TEXT PRIMARY KEY,
    finding_id  TEXT NOT NULL,
    exchange_id TEXT NOT NULL,
    FOREIGN KEY(finding_id) REFERENCES artex_findings(id)
);

CREATE TABLE IF NOT EXISTS artex_assets (
    id      TEXT PRIMARY KEY,
    task_id TEXT NOT NULL,
    kind    TEXT NOT NULL,
    value   TEXT NOT NULL,
    FOREIGN KEY(task_id) REFERENCES artex_tasks(id)
);

CREATE TABLE IF NOT EXISTS artex_exchanges (
    id            TEXT PRIMARY KEY,
    task_id       TEXT NOT NULL,
    request_hash  TEXT NOT NULL,
    response_hash TEXT NOT NULL,
    hash_prev     TEXT NOT NULL DEFAULT '',
    hash_self     TEXT NOT NULL DEFAULT '',
    timestamp     INTEGER NOT NULL DEFAULT 0,
    FOREIGN KEY(task_id) REFERENCES artex_tasks(id)
);
"#;

const SQLITE_SCHEMA_V2: &str = r#"
CREATE TABLE IF NOT EXISTS artex_explorations (
    id           TEXT PRIMARY KEY,
    task_id      TEXT NOT NULL,
    root_node_id TEXT,
    FOREIGN KEY(task_id) REFERENCES artex_tasks(id)
);

CREATE TABLE IF NOT EXISTS artex_nodes (
    id             TEXT PRIMARY KEY,
    exploration_id TEXT NOT NULL,
    kind           TEXT NOT NULL,
    state          TEXT NOT NULL,
    payload        TEXT NOT NULL,
    fact_subtype   TEXT,
    FOREIGN KEY(exploration_id) REFERENCES artex_explorations(id)
);

CREATE TABLE IF NOT EXISTS artex_edges (
    id             TEXT PRIMARY KEY,
    exploration_id TEXT NOT NULL,
    rel            TEXT NOT NULL,
    source_id      TEXT NOT NULL,
    target_id      TEXT NOT NULL,
    payload        TEXT NOT NULL,
    FOREIGN KEY(exploration_id) REFERENCES artex_explorations(id)
);

CREATE TABLE IF NOT EXISTS artex_intents (
    id             TEXT PRIMARY KEY,
    exploration_id TEXT NOT NULL,
    goal_text      TEXT NOT NULL,
    status         TEXT NOT NULL,
    FOREIGN KEY(exploration_id) REFERENCES artex_explorations(id)
);

CREATE TABLE IF NOT EXISTS artex_facts (
    id             TEXT PRIMARY KEY,
    exploration_id TEXT NOT NULL,
    intent_id      TEXT,
    subtype        TEXT,
    payload        TEXT NOT NULL,
    FOREIGN KEY(exploration_id) REFERENCES artex_explorations(id)
);

CREATE TABLE IF NOT EXISTS artex_capabilities (
    id      TEXT PRIMARY KEY,
    task_id TEXT NOT NULL,
    payload TEXT NOT NULL,
    FOREIGN KEY(task_id) REFERENCES artex_tasks(id)
);

INSERT OR IGNORE INTO artex_schema_version (version) VALUES (2);
"#;

const SQLITE_SCHEMA_V3: &str = r#"
CREATE TABLE IF NOT EXISTS artex_intercept_rules (
    id       TEXT PRIMARY KEY,
    task_id  TEXT NOT NULL,
    priority INTEGER NOT NULL,
    action   TEXT NOT NULL,
    subject  TEXT NOT NULL,
    context  TEXT NOT NULL,
    FOREIGN KEY(task_id) REFERENCES artex_tasks(id)
);

CREATE TABLE IF NOT EXISTS artex_intercept_pending (
    id       TEXT PRIMARY KEY,
    rule_id  TEXT NOT NULL,
    call_id  TEXT NOT NULL,
    decision TEXT,
    FOREIGN KEY(rule_id) REFERENCES artex_intercept_rules(id)
);

CREATE TABLE IF NOT EXISTS artex_budgets (
    id          TEXT PRIMARY KEY,
    task_id     TEXT NOT NULL,
    tokens      INTEGER NOT NULL,
    turns       INTEGER NOT NULL,
    cost_micros INTEGER NOT NULL,
    FOREIGN KEY(task_id) REFERENCES artex_tasks(id)
);

CREATE TABLE IF NOT EXISTS artex_budget_charges (
    id          TEXT PRIMARY KEY,
    budget_id   TEXT NOT NULL,
    tokens      INTEGER NOT NULL,
    turns       INTEGER NOT NULL,
    cost_micros INTEGER NOT NULL,
    charged_at  INTEGER NOT NULL,
    FOREIGN KEY(budget_id) REFERENCES artex_budgets(id)
);

CREATE TABLE IF NOT EXISTS artex_lessons (
    id      TEXT PRIMARY KEY,
    task_id TEXT NOT NULL,
    title   TEXT NOT NULL,
    content TEXT NOT NULL,
    FOREIGN KEY(task_id) REFERENCES artex_tasks(id)
);

CREATE TABLE IF NOT EXISTS artex_receipt_anchors (
    id           TEXT PRIMARY KEY,
    task_id      TEXT NOT NULL,
    receipt_hash TEXT NOT NULL,
    anchor_ref   TEXT NOT NULL,
    FOREIGN KEY(task_id) REFERENCES artex_tasks(id)
);

CREATE TABLE IF NOT EXISTS artex_users (
    id    TEXT PRIMARY KEY,
    name  TEXT NOT NULL,
    email TEXT
);

CREATE TABLE IF NOT EXISTS artex_sessions (
    id         TEXT PRIMARY KEY,
    user_id    TEXT NOT NULL,
    task_id    TEXT,
    created_at INTEGER NOT NULL,
    FOREIGN KEY(user_id) REFERENCES artex_users(id)
);

INSERT OR IGNORE INTO artex_schema_version (version) VALUES (3);
"#;

fn map_sqlite_err(err: rusqlite::Error) -> StoreError {
    StoreError::StoreFailure(err.to_string())
}

fn parse_uuid(s: &str) -> StoreResult<Uuid> {
    Uuid::parse_str(s).map_err(|e| StoreError::StoreFailure(format!("invalid uuid `{s}`: {e}")))
}

fn to_json_str<T: Serialize>(value: &T) -> StoreResult<String> {
    serde_json::to_string(value).map_err(|e| StoreError::StoreFailure(e.to_string()))
}

fn from_json_str<T: for<'de> Deserialize<'de>>(raw: &str) -> StoreResult<T> {
    serde_json::from_str(raw).map_err(|e| StoreError::StoreFailure(e.to_string()))
}

fn parse_opt_uuid(opt: Option<String>) -> StoreResult<Option<Uuid>> {
    opt.map(|s| parse_uuid(&s)).transpose()
}

#[derive(Debug)]
pub struct SqliteStore {
    conn: Mutex<rusqlite::Connection>,
}

impl SqliteStore {
    /// Open or create a file-backed SQLite store with WAL mode and foreign keys.
    pub fn new(db_path: &str) -> StoreResult<Self> {
        let conn = rusqlite::Connection::open(db_path).map_err(map_sqlite_err)?;
        Self::init_conn(conn)
    }

    /// Open an isolated in-memory SQLite store (for fast integration tests).
    pub fn in_memory() -> StoreResult<Self> {
        let conn = rusqlite::Connection::open_in_memory().map_err(map_sqlite_err)?;
        Self::init_conn(conn)
    }

    fn init_conn(conn: rusqlite::Connection) -> StoreResult<Self> {
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA foreign_keys = ON;
             PRAGMA busy_timeout = 5000;",
        )
        .map_err(map_sqlite_err)?;
        conn.execute_batch(SQLITE_SCHEMA_V1)
            .map_err(map_sqlite_err)?;
        Self::ensure_exchange_timestamp_col(&conn)?;
        conn.execute_batch(SQLITE_SCHEMA_V2)
            .map_err(map_sqlite_err)?;
        conn.execute_batch(SQLITE_SCHEMA_V3)
            .map_err(map_sqlite_err)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    fn ensure_exchange_timestamp_col(conn: &rusqlite::Connection) -> StoreResult<()> {
        let mut stmt = conn
            .prepare("PRAGMA table_info(artex_exchanges)")
            .map_err(map_sqlite_err)?;
        let mut rows = stmt.query([]).map_err(map_sqlite_err)?;
        let mut has_timestamp = false;
        while let Some(r) = rows.next().map_err(map_sqlite_err)? {
            let name: String = r.get(1).map_err(map_sqlite_err)?;
            if name == "timestamp" {
                has_timestamp = true;
                break;
            }
        }
        drop(rows);
        drop(stmt);
        if !has_timestamp {
            conn.execute(
                "ALTER TABLE artex_exchanges ADD COLUMN timestamp INTEGER NOT NULL DEFAULT 0",
                [],
            )
            .map_err(map_sqlite_err)?;
        }
        Ok(())
    }

    /// Return the current schema version integer.
    pub fn schema_version(&self) -> StoreResult<i64> {
        let conn = self.conn.lock().unwrap();
        conn.query_row("SELECT MAX(version) FROM artex_schema_version", [], |r| {
            r.get(0)
        })
        .map_err(map_sqlite_err)
    }
}

#[async_trait::async_trait]
impl TaskStore for SqliteStore {
    async fn create_task(&self, task: &ArtexTask) -> StoreResult<Uuid> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO artex_tasks (id, goal, scope, created_at, updated_at, status)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![
                task.id.to_string(),
                task.goal,
                task.scope,
                task.created_at as i64,
                task.updated_at as i64,
                task.status,
            ],
        )
        .map_err(map_sqlite_err)?;
        Ok(task.id)
    }

    async fn get_task(&self, id: Uuid) -> StoreResult<Option<ArtexTask>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT id, goal, scope, created_at, updated_at, status
                 FROM artex_tasks WHERE id = ?1",
            )
            .map_err(map_sqlite_err)?;
        let mut rows = stmt
            .query(rusqlite::params![id.to_string()])
            .map_err(map_sqlite_err)?;
        match rows.next().map_err(map_sqlite_err)? {
            Some(r) => {
                let id_s: String = r.get(0).map_err(map_sqlite_err)?;
                Ok(Some(ArtexTask {
                    id: parse_uuid(&id_s)?,
                    goal: r.get(1).map_err(map_sqlite_err)?,
                    scope: r.get(2).map_err(map_sqlite_err)?,
                    created_at: r.get::<_, i64>(3).map_err(map_sqlite_err)? as u64,
                    updated_at: r.get::<_, i64>(4).map_err(map_sqlite_err)? as u64,
                    status: r.get(5).map_err(map_sqlite_err)?,
                }))
            }
            None => Ok(None),
        }
    }

    async fn list_tasks(&self) -> StoreResult<Vec<ArtexTask>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT id, goal, scope, created_at, updated_at, status
                 FROM artex_tasks ORDER BY created_at ASC, id ASC",
            )
            .map_err(map_sqlite_err)?;
        let mut rows = stmt.query([]).map_err(map_sqlite_err)?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().map_err(map_sqlite_err)? {
            let id_s: String = r.get(0).map_err(map_sqlite_err)?;
            out.push(ArtexTask {
                id: parse_uuid(&id_s)?,
                goal: r.get(1).map_err(map_sqlite_err)?,
                scope: r.get(2).map_err(map_sqlite_err)?,
                created_at: r.get::<_, i64>(3).map_err(map_sqlite_err)? as u64,
                updated_at: r.get::<_, i64>(4).map_err(map_sqlite_err)? as u64,
                status: r.get(5).map_err(map_sqlite_err)?,
            });
        }
        Ok(out)
    }

    async fn update_task(&self, task: &ArtexTask) -> StoreResult<()> {
        let conn = self.conn.lock().unwrap();
        let changed = conn
            .execute(
                "UPDATE artex_tasks SET goal=?2, scope=?3, updated_at=?4, status=?5 WHERE id=?1",
                rusqlite::params![
                    task.id.to_string(),
                    task.goal,
                    task.scope,
                    task.updated_at as i64,
                    task.status,
                ],
            )
            .map_err(map_sqlite_err)?;
        if changed == 0 {
            return Err(StoreError::NotFound(format!("task {}", task.id)));
        }
        Ok(())
    }
}

#[async_trait::async_trait]
impl GoalStore for SqliteStore {
    async fn create_goal(&self, goal: &ArtexGoal) -> StoreResult<Uuid> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO artex_goals (id, task_id, text, vuln_class) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![
                goal.id.to_string(),
                goal.task_id.to_string(),
                goal.text,
                goal.vuln_class,
            ],
        )
        .map_err(map_sqlite_err)?;
        Ok(goal.id)
    }

    async fn get_goal(&self, id: Uuid) -> StoreResult<Option<ArtexGoal>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare("SELECT id, task_id, text, vuln_class FROM artex_goals WHERE id = ?1")
            .map_err(map_sqlite_err)?;
        let mut rows = stmt
            .query(rusqlite::params![id.to_string()])
            .map_err(map_sqlite_err)?;
        match rows.next().map_err(map_sqlite_err)? {
            Some(r) => Ok(Some(ArtexGoal {
                id: parse_uuid(&r.get::<_, String>(0).map_err(map_sqlite_err)?)?,
                task_id: parse_uuid(&r.get::<_, String>(1).map_err(map_sqlite_err)?)?,
                text: r.get(2).map_err(map_sqlite_err)?,
                vuln_class: r.get(3).map_err(map_sqlite_err)?,
            })),
            None => Ok(None),
        }
    }

    async fn list_goals_for_task(&self, task_id: Uuid) -> StoreResult<Vec<ArtexGoal>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT id, task_id, text, vuln_class FROM artex_goals WHERE task_id = ?1 ORDER BY id ASC",
            )
            .map_err(map_sqlite_err)?;
        let mut rows = stmt
            .query(rusqlite::params![task_id.to_string()])
            .map_err(map_sqlite_err)?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().map_err(map_sqlite_err)? {
            out.push(ArtexGoal {
                id: parse_uuid(&r.get::<_, String>(0).map_err(map_sqlite_err)?)?,
                task_id: parse_uuid(&r.get::<_, String>(1).map_err(map_sqlite_err)?)?,
                text: r.get(2).map_err(map_sqlite_err)?,
                vuln_class: r.get(3).map_err(map_sqlite_err)?,
            });
        }
        Ok(out)
    }
}

#[async_trait::async_trait]
impl FindingStore for SqliteStore {
    async fn create_finding(&self, finding: &ArtexFinding) -> StoreResult<Uuid> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO artex_findings (id, task_id, title, severity, status, receipt_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![
                finding.id.to_string(),
                finding.task_id.to_string(),
                finding.title,
                finding.severity,
                finding.status,
                finding.receipt_id.map(|u| u.to_string()),
            ],
        )
        .map_err(map_sqlite_err)?;
        Ok(finding.id)
    }

    async fn get_finding(&self, id: Uuid) -> StoreResult<Option<ArtexFinding>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT id, task_id, title, severity, status, receipt_id
                 FROM artex_findings WHERE id = ?1",
            )
            .map_err(map_sqlite_err)?;
        let mut rows = stmt
            .query(rusqlite::params![id.to_string()])
            .map_err(map_sqlite_err)?;
        match rows.next().map_err(map_sqlite_err)? {
            Some(r) => {
                let rec: Option<String> = r.get(5).map_err(map_sqlite_err)?;
                Ok(Some(ArtexFinding {
                    id: parse_uuid(&r.get::<_, String>(0).map_err(map_sqlite_err)?)?,
                    task_id: parse_uuid(&r.get::<_, String>(1).map_err(map_sqlite_err)?)?,
                    title: r.get(2).map_err(map_sqlite_err)?,
                    severity: r.get(3).map_err(map_sqlite_err)?,
                    status: r.get(4).map_err(map_sqlite_err)?,
                    receipt_id: rec.map(|s| parse_uuid(&s)).transpose()?,
                }))
            }
            None => Ok(None),
        }
    }

    async fn list_findings_for_task(&self, task_id: Uuid) -> StoreResult<Vec<ArtexFinding>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT id, task_id, title, severity, status, receipt_id
                 FROM artex_findings WHERE task_id = ?1 ORDER BY id ASC",
            )
            .map_err(map_sqlite_err)?;
        let mut rows = stmt
            .query(rusqlite::params![task_id.to_string()])
            .map_err(map_sqlite_err)?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().map_err(map_sqlite_err)? {
            let rec: Option<String> = r.get(5).map_err(map_sqlite_err)?;
            out.push(ArtexFinding {
                id: parse_uuid(&r.get::<_, String>(0).map_err(map_sqlite_err)?)?,
                task_id: parse_uuid(&r.get::<_, String>(1).map_err(map_sqlite_err)?)?,
                title: r.get(2).map_err(map_sqlite_err)?,
                severity: r.get(3).map_err(map_sqlite_err)?,
                status: r.get(4).map_err(map_sqlite_err)?,
                receipt_id: rec.map(|s| parse_uuid(&s)).transpose()?,
            });
        }
        Ok(out)
    }
}

#[async_trait::async_trait]
impl FindingTrafficStore for SqliteStore {
    async fn create_finding_traffic(&self, binding: &ArtexFindingTraffic) -> StoreResult<Uuid> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO artex_finding_traffic (id, finding_id, exchange_id) VALUES (?1, ?2, ?3)",
            rusqlite::params![
                binding.id.to_string(),
                binding.finding_id.to_string(),
                binding.exchange_id.to_string(),
            ],
        )
        .map_err(map_sqlite_err)?;
        Ok(binding.id)
    }

    async fn list_traffic_for_finding(
        &self,
        finding_id: Uuid,
    ) -> StoreResult<Vec<ArtexFindingTraffic>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT id, finding_id, exchange_id FROM artex_finding_traffic WHERE finding_id = ?1 ORDER BY id ASC",
            )
            .map_err(map_sqlite_err)?;
        let mut rows = stmt
            .query(rusqlite::params![finding_id.to_string()])
            .map_err(map_sqlite_err)?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().map_err(map_sqlite_err)? {
            out.push(ArtexFindingTraffic {
                id: parse_uuid(&r.get::<_, String>(0).map_err(map_sqlite_err)?)?,
                finding_id: parse_uuid(&r.get::<_, String>(1).map_err(map_sqlite_err)?)?,
                exchange_id: parse_uuid(&r.get::<_, String>(2).map_err(map_sqlite_err)?)?,
            });
        }
        Ok(out)
    }
}

#[async_trait::async_trait]
impl ExplorationStore for SqliteStore {
    async fn create_exploration(&self, exp: &ArtexExploration) -> StoreResult<Uuid> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO artex_explorations (id, task_id, root_node_id) VALUES (?1, ?2, ?3)",
            rusqlite::params![
                exp.id.to_string(),
                exp.task_id.to_string(),
                exp.root_node_id.map(|u| u.to_string()),
            ],
        )
        .map_err(map_sqlite_err)?;
        Ok(exp.id)
    }

    async fn get_exploration(&self, id: Uuid) -> StoreResult<Option<ArtexExploration>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare("SELECT id, task_id, root_node_id FROM artex_explorations WHERE id = ?1")
            .map_err(map_sqlite_err)?;
        let mut rows = stmt
            .query(rusqlite::params![id.to_string()])
            .map_err(map_sqlite_err)?;
        match rows.next().map_err(map_sqlite_err)? {
            Some(r) => Ok(Some(ArtexExploration {
                id: parse_uuid(&r.get::<_, String>(0).map_err(map_sqlite_err)?)?,
                task_id: parse_uuid(&r.get::<_, String>(1).map_err(map_sqlite_err)?)?,
                root_node_id: parse_opt_uuid(r.get(2).map_err(map_sqlite_err)?)?,
            })),
            None => Ok(None),
        }
    }
}

#[async_trait::async_trait]
impl NodeStore for SqliteStore {
    async fn create_node(&self, node: &ArtexNode) -> StoreResult<Uuid> {
        let conn = self.conn.lock().unwrap();
        let kind_s = to_json_str(&node.kind)?;
        let payload_s = to_json_str(&node.payload)?;
        let subtype_s = node.fact_subtype.as_ref().map(to_json_str).transpose()?;
        conn.execute(
            "INSERT INTO artex_nodes (id, exploration_id, kind, state, payload, fact_subtype)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![
                node.id.to_string(),
                node.exploration_id.to_string(),
                kind_s,
                node.state,
                payload_s,
                subtype_s,
            ],
        )
        .map_err(map_sqlite_err)?;
        Ok(node.id)
    }

    async fn get_node(&self, id: Uuid) -> StoreResult<Option<ArtexNode>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT id, exploration_id, kind, state, payload, fact_subtype
                 FROM artex_nodes WHERE id = ?1",
            )
            .map_err(map_sqlite_err)?;
        let mut rows = stmt
            .query(rusqlite::params![id.to_string()])
            .map_err(map_sqlite_err)?;
        match rows.next().map_err(map_sqlite_err)? {
            Some(r) => {
                let subtype_raw: Option<String> = r.get(5).map_err(map_sqlite_err)?;
                Ok(Some(ArtexNode {
                    id: parse_uuid(&r.get::<_, String>(0).map_err(map_sqlite_err)?)?,
                    exploration_id: parse_uuid(&r.get::<_, String>(1).map_err(map_sqlite_err)?)?,
                    kind: from_json_str(&r.get::<_, String>(2).map_err(map_sqlite_err)?)?,
                    state: r.get(3).map_err(map_sqlite_err)?,
                    payload: from_json_str(&r.get::<_, String>(4).map_err(map_sqlite_err)?)?,
                    fact_subtype: subtype_raw.map(|s| from_json_str(&s)).transpose()?,
                }))
            }
            None => Ok(None),
        }
    }

    async fn list_nodes_for_exploration(&self, exp_id: Uuid) -> StoreResult<Vec<ArtexNode>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT id, exploration_id, kind, state, payload, fact_subtype
                 FROM artex_nodes WHERE exploration_id = ?1 ORDER BY id ASC",
            )
            .map_err(map_sqlite_err)?;
        let mut rows = stmt
            .query(rusqlite::params![exp_id.to_string()])
            .map_err(map_sqlite_err)?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().map_err(map_sqlite_err)? {
            let subtype_raw: Option<String> = r.get(5).map_err(map_sqlite_err)?;
            out.push(ArtexNode {
                id: parse_uuid(&r.get::<_, String>(0).map_err(map_sqlite_err)?)?,
                exploration_id: parse_uuid(&r.get::<_, String>(1).map_err(map_sqlite_err)?)?,
                kind: from_json_str(&r.get::<_, String>(2).map_err(map_sqlite_err)?)?,
                state: r.get(3).map_err(map_sqlite_err)?,
                payload: from_json_str(&r.get::<_, String>(4).map_err(map_sqlite_err)?)?,
                fact_subtype: subtype_raw.map(|s| from_json_str(&s)).transpose()?,
            });
        }
        Ok(out)
    }
}

#[async_trait::async_trait]
impl EdgeStore for SqliteStore {
    async fn create_edge(&self, edge: &ArtexEdge) -> StoreResult<Uuid> {
        let conn = self.conn.lock().unwrap();
        let rel_s = to_json_str(&edge.rel)?;
        let payload_s = to_json_str(&edge.payload)?;
        conn.execute(
            "INSERT INTO artex_edges (id, exploration_id, rel, source_id, target_id, payload)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![
                edge.id.to_string(),
                edge.exploration_id.to_string(),
                rel_s,
                edge.source_id.to_string(),
                edge.target_id.to_string(),
                payload_s,
            ],
        )
        .map_err(map_sqlite_err)?;
        Ok(edge.id)
    }

    async fn get_edge(&self, id: Uuid) -> StoreResult<Option<ArtexEdge>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT id, exploration_id, rel, source_id, target_id, payload
                 FROM artex_edges WHERE id = ?1",
            )
            .map_err(map_sqlite_err)?;
        let mut rows = stmt
            .query(rusqlite::params![id.to_string()])
            .map_err(map_sqlite_err)?;
        match rows.next().map_err(map_sqlite_err)? {
            Some(r) => Ok(Some(ArtexEdge {
                id: parse_uuid(&r.get::<_, String>(0).map_err(map_sqlite_err)?)?,
                exploration_id: parse_uuid(&r.get::<_, String>(1).map_err(map_sqlite_err)?)?,
                rel: from_json_str(&r.get::<_, String>(2).map_err(map_sqlite_err)?)?,
                source_id: parse_uuid(&r.get::<_, String>(3).map_err(map_sqlite_err)?)?,
                target_id: parse_uuid(&r.get::<_, String>(4).map_err(map_sqlite_err)?)?,
                payload: from_json_str(&r.get::<_, String>(5).map_err(map_sqlite_err)?)?,
            })),
            None => Ok(None),
        }
    }

    async fn list_edges_for_exploration(&self, exp_id: Uuid) -> StoreResult<Vec<ArtexEdge>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT id, exploration_id, rel, source_id, target_id, payload
                 FROM artex_edges WHERE exploration_id = ?1 ORDER BY id ASC",
            )
            .map_err(map_sqlite_err)?;
        let mut rows = stmt
            .query(rusqlite::params![exp_id.to_string()])
            .map_err(map_sqlite_err)?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().map_err(map_sqlite_err)? {
            out.push(ArtexEdge {
                id: parse_uuid(&r.get::<_, String>(0).map_err(map_sqlite_err)?)?,
                exploration_id: parse_uuid(&r.get::<_, String>(1).map_err(map_sqlite_err)?)?,
                rel: from_json_str(&r.get::<_, String>(2).map_err(map_sqlite_err)?)?,
                source_id: parse_uuid(&r.get::<_, String>(3).map_err(map_sqlite_err)?)?,
                target_id: parse_uuid(&r.get::<_, String>(4).map_err(map_sqlite_err)?)?,
                payload: from_json_str(&r.get::<_, String>(5).map_err(map_sqlite_err)?)?,
            });
        }
        Ok(out)
    }
}

#[async_trait::async_trait]
impl IntentStore for SqliteStore {
    async fn create_intent(&self, intent: &ArtexIntent) -> StoreResult<Uuid> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO artex_intents (id, exploration_id, goal_text, status)
             VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![
                intent.id.to_string(),
                intent.exploration_id.to_string(),
                intent.goal_text,
                intent.status,
            ],
        )
        .map_err(map_sqlite_err)?;
        Ok(intent.id)
    }

    async fn get_intent(&self, id: Uuid) -> StoreResult<Option<ArtexIntent>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT id, exploration_id, goal_text, status FROM artex_intents WHERE id = ?1",
            )
            .map_err(map_sqlite_err)?;
        let mut rows = stmt
            .query(rusqlite::params![id.to_string()])
            .map_err(map_sqlite_err)?;
        match rows.next().map_err(map_sqlite_err)? {
            Some(r) => Ok(Some(ArtexIntent {
                id: parse_uuid(&r.get::<_, String>(0).map_err(map_sqlite_err)?)?,
                exploration_id: parse_uuid(&r.get::<_, String>(1).map_err(map_sqlite_err)?)?,
                goal_text: r.get(2).map_err(map_sqlite_err)?,
                status: r.get(3).map_err(map_sqlite_err)?,
            })),
            None => Ok(None),
        }
    }

    async fn list_intents_for_exploration(&self, exp_id: Uuid) -> StoreResult<Vec<ArtexIntent>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT id, exploration_id, goal_text, status
                 FROM artex_intents WHERE exploration_id = ?1 ORDER BY id ASC",
            )
            .map_err(map_sqlite_err)?;
        let mut rows = stmt
            .query(rusqlite::params![exp_id.to_string()])
            .map_err(map_sqlite_err)?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().map_err(map_sqlite_err)? {
            out.push(ArtexIntent {
                id: parse_uuid(&r.get::<_, String>(0).map_err(map_sqlite_err)?)?,
                exploration_id: parse_uuid(&r.get::<_, String>(1).map_err(map_sqlite_err)?)?,
                goal_text: r.get(2).map_err(map_sqlite_err)?,
                status: r.get(3).map_err(map_sqlite_err)?,
            });
        }
        Ok(out)
    }
}

#[async_trait::async_trait]
impl FactStore for SqliteStore {
    async fn create_fact(&self, fact: &ArtexFact) -> StoreResult<Uuid> {
        let conn = self.conn.lock().unwrap();
        let subtype_s = fact.subtype.as_ref().map(to_json_str).transpose()?;
        let payload_s = to_json_str(&fact.payload)?;
        conn.execute(
            "INSERT INTO artex_facts (id, exploration_id, intent_id, subtype, payload)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![
                fact.id.to_string(),
                fact.exploration_id.to_string(),
                fact.intent_id.map(|u| u.to_string()),
                subtype_s,
                payload_s,
            ],
        )
        .map_err(map_sqlite_err)?;
        Ok(fact.id)
    }

    async fn get_fact(&self, id: Uuid) -> StoreResult<Option<ArtexFact>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT id, exploration_id, intent_id, subtype, payload
                 FROM artex_facts WHERE id = ?1",
            )
            .map_err(map_sqlite_err)?;
        let mut rows = stmt
            .query(rusqlite::params![id.to_string()])
            .map_err(map_sqlite_err)?;
        match rows.next().map_err(map_sqlite_err)? {
            Some(r) => {
                let subtype_raw: Option<String> = r.get(3).map_err(map_sqlite_err)?;
                Ok(Some(ArtexFact {
                    id: parse_uuid(&r.get::<_, String>(0).map_err(map_sqlite_err)?)?,
                    exploration_id: parse_uuid(&r.get::<_, String>(1).map_err(map_sqlite_err)?)?,
                    intent_id: parse_opt_uuid(r.get(2).map_err(map_sqlite_err)?)?,
                    subtype: subtype_raw.map(|s| from_json_str(&s)).transpose()?,
                    payload: from_json_str(&r.get::<_, String>(4).map_err(map_sqlite_err)?)?,
                }))
            }
            None => Ok(None),
        }
    }

    async fn list_facts_for_exploration(&self, exp_id: Uuid) -> StoreResult<Vec<ArtexFact>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT id, exploration_id, intent_id, subtype, payload
                 FROM artex_facts WHERE exploration_id = ?1 ORDER BY id ASC",
            )
            .map_err(map_sqlite_err)?;
        let mut rows = stmt
            .query(rusqlite::params![exp_id.to_string()])
            .map_err(map_sqlite_err)?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().map_err(map_sqlite_err)? {
            let subtype_raw: Option<String> = r.get(3).map_err(map_sqlite_err)?;
            out.push(ArtexFact {
                id: parse_uuid(&r.get::<_, String>(0).map_err(map_sqlite_err)?)?,
                exploration_id: parse_uuid(&r.get::<_, String>(1).map_err(map_sqlite_err)?)?,
                intent_id: parse_opt_uuid(r.get(2).map_err(map_sqlite_err)?)?,
                subtype: subtype_raw.map(|s| from_json_str(&s)).transpose()?,
                payload: from_json_str(&r.get::<_, String>(4).map_err(map_sqlite_err)?)?,
            });
        }
        Ok(out)
    }
}

#[async_trait::async_trait]
impl AssetStore for SqliteStore {
    async fn create_asset(&self, asset: &ArtexAsset) -> StoreResult<Uuid> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO artex_assets (id, task_id, kind, value) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![
                asset.id.to_string(),
                asset.task_id.to_string(),
                asset.kind,
                asset.value,
            ],
        )
        .map_err(map_sqlite_err)?;
        Ok(asset.id)
    }

    async fn list_assets_for_task(&self, task_id: Uuid) -> StoreResult<Vec<ArtexAsset>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT id, task_id, kind, value FROM artex_assets WHERE task_id = ?1 ORDER BY id ASC",
            )
            .map_err(map_sqlite_err)?;
        let mut rows = stmt
            .query(rusqlite::params![task_id.to_string()])
            .map_err(map_sqlite_err)?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().map_err(map_sqlite_err)? {
            out.push(ArtexAsset {
                id: parse_uuid(&r.get::<_, String>(0).map_err(map_sqlite_err)?)?,
                task_id: parse_uuid(&r.get::<_, String>(1).map_err(map_sqlite_err)?)?,
                kind: r.get(2).map_err(map_sqlite_err)?,
                value: r.get(3).map_err(map_sqlite_err)?,
            });
        }
        Ok(out)
    }
}

#[async_trait::async_trait]
impl ExchangeStore for SqliteStore {
    async fn create_exchange(&self, ex: &ArtexExchange) -> StoreResult<Uuid> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO artex_exchanges (id, task_id, request_hash, response_hash, hash_prev, hash_self, timestamp)
             VALUES (?1, ?2, ?3, ?4, '', '', ?5)",
            rusqlite::params![
                ex.id.to_string(),
                ex.task_id.to_string(),
                ex.request_hash,
                ex.response_hash,
                ex.timestamp as i64,
            ],
        )
        .map_err(map_sqlite_err)?;
        Ok(ex.id)
    }

    async fn get_exchange(&self, id: Uuid) -> StoreResult<Option<ArtexExchange>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT id, task_id, request_hash, response_hash, timestamp
                 FROM artex_exchanges WHERE id = ?1",
            )
            .map_err(map_sqlite_err)?;
        let mut rows = stmt
            .query(rusqlite::params![id.to_string()])
            .map_err(map_sqlite_err)?;
        match rows.next().map_err(map_sqlite_err)? {
            Some(r) => Ok(Some(ArtexExchange {
                id: parse_uuid(&r.get::<_, String>(0).map_err(map_sqlite_err)?)?,
                task_id: parse_uuid(&r.get::<_, String>(1).map_err(map_sqlite_err)?)?,
                request_hash: r.get(2).map_err(map_sqlite_err)?,
                response_hash: r.get(3).map_err(map_sqlite_err)?,
                timestamp: r.get::<_, i64>(4).map_err(map_sqlite_err)? as u64,
            })),
            None => Ok(None),
        }
    }
}

#[async_trait::async_trait]
impl CapabilityStore for SqliteStore {
    async fn create_capability(&self, cap: &ArtexCapability) -> StoreResult<Uuid> {
        let conn = self.conn.lock().unwrap();
        let payload_s = to_json_str(&cap.payload)?;
        conn.execute(
            "INSERT INTO artex_capabilities (id, task_id, payload) VALUES (?1, ?2, ?3)",
            rusqlite::params![cap.id.to_string(), cap.task_id.to_string(), payload_s],
        )
        .map_err(map_sqlite_err)?;
        Ok(cap.id)
    }

    async fn list_capabilities_for_task(&self, task_id: Uuid) -> StoreResult<Vec<ArtexCapability>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT id, task_id, payload FROM artex_capabilities WHERE task_id = ?1 ORDER BY id ASC",
            )
            .map_err(map_sqlite_err)?;
        let mut rows = stmt
            .query(rusqlite::params![task_id.to_string()])
            .map_err(map_sqlite_err)?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().map_err(map_sqlite_err)? {
            out.push(ArtexCapability {
                id: parse_uuid(&r.get::<_, String>(0).map_err(map_sqlite_err)?)?,
                task_id: parse_uuid(&r.get::<_, String>(1).map_err(map_sqlite_err)?)?,
                payload: from_json_str(&r.get::<_, String>(2).map_err(map_sqlite_err)?)?,
            });
        }
        Ok(out)
    }
}

#[async_trait::async_trait]
impl InterceptRuleStore for SqliteStore {
    async fn create_rule(&self, rule: &ArtexInterceptRule) -> StoreResult<Uuid> {
        let conn = self.conn.lock().unwrap();
        let context_s = to_json_str(&rule.context)?;
        conn.execute(
            "INSERT INTO artex_intercept_rules (id, task_id, priority, action, subject, context)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![
                rule.id.to_string(),
                rule.task_id.to_string(),
                rule.priority as i64,
                rule.action,
                rule.subject,
                context_s,
            ],
        )
        .map_err(map_sqlite_err)?;
        Ok(rule.id)
    }

    async fn list_rules_for_task(&self, task_id: Uuid) -> StoreResult<Vec<ArtexInterceptRule>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT id, task_id, priority, action, subject, context
                 FROM artex_intercept_rules WHERE task_id = ?1 ORDER BY priority ASC, id ASC",
            )
            .map_err(map_sqlite_err)?;
        let mut rows = stmt
            .query(rusqlite::params![task_id.to_string()])
            .map_err(map_sqlite_err)?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().map_err(map_sqlite_err)? {
            out.push(ArtexInterceptRule {
                id: parse_uuid(&r.get::<_, String>(0).map_err(map_sqlite_err)?)?,
                task_id: parse_uuid(&r.get::<_, String>(1).map_err(map_sqlite_err)?)?,
                priority: r.get::<_, i64>(2).map_err(map_sqlite_err)? as u64,
                action: r.get(3).map_err(map_sqlite_err)?,
                subject: r.get(4).map_err(map_sqlite_err)?,
                context: from_json_str(&r.get::<_, String>(5).map_err(map_sqlite_err)?)?,
            });
        }
        Ok(out)
    }
}

#[async_trait::async_trait]
impl InterceptPendingStore for SqliteStore {
    async fn create_pending(&self, pending: &ArtexInterceptPending) -> StoreResult<Uuid> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO artex_intercept_pending (id, rule_id, call_id, decision)
             VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![
                pending.id.to_string(),
                pending.rule_id.to_string(),
                pending.call_id,
                pending.decision,
            ],
        )
        .map_err(map_sqlite_err)?;
        Ok(pending.id)
    }

    async fn get_pending(&self, id: Uuid) -> StoreResult<Option<ArtexInterceptPending>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT id, rule_id, call_id, decision
                 FROM artex_intercept_pending WHERE id = ?1",
            )
            .map_err(map_sqlite_err)?;
        let mut rows = stmt
            .query(rusqlite::params![id.to_string()])
            .map_err(map_sqlite_err)?;
        match rows.next().map_err(map_sqlite_err)? {
            Some(r) => Ok(Some(ArtexInterceptPending {
                id: parse_uuid(&r.get::<_, String>(0).map_err(map_sqlite_err)?)?,
                rule_id: parse_uuid(&r.get::<_, String>(1).map_err(map_sqlite_err)?)?,
                call_id: r.get(2).map_err(map_sqlite_err)?,
                decision: r.get(3).map_err(map_sqlite_err)?,
            })),
            None => Ok(None),
        }
    }

    async fn decide_pending(&self, id: Uuid, decision: String) -> StoreResult<()> {
        let conn = self.conn.lock().unwrap();
        let changed = conn
            .execute(
                "UPDATE artex_intercept_pending SET decision = ?2 WHERE id = ?1",
                rusqlite::params![id.to_string(), decision],
            )
            .map_err(map_sqlite_err)?;
        if changed == 0 {
            return Err(StoreError::NotFound(format!("intercept_pending {id}")));
        }
        Ok(())
    }
}

#[async_trait::async_trait]
impl BudgetStore for SqliteStore {
    async fn create_budget(&self, budget: &ArtexBudget) -> StoreResult<Uuid> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO artex_budgets (id, task_id, tokens, turns, cost_micros)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![
                budget.id.to_string(),
                budget.task_id.to_string(),
                budget.tokens as i64,
                budget.turns as i64,
                budget.cost_micros as i64,
            ],
        )
        .map_err(map_sqlite_err)?;
        Ok(budget.id)
    }

    async fn get_budget(&self, id: Uuid) -> StoreResult<Option<ArtexBudget>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT id, task_id, tokens, turns, cost_micros
                 FROM artex_budgets WHERE id = ?1",
            )
            .map_err(map_sqlite_err)?;
        let mut rows = stmt
            .query(rusqlite::params![id.to_string()])
            .map_err(map_sqlite_err)?;
        match rows.next().map_err(map_sqlite_err)? {
            Some(r) => Ok(Some(ArtexBudget {
                id: parse_uuid(&r.get::<_, String>(0).map_err(map_sqlite_err)?)?,
                task_id: parse_uuid(&r.get::<_, String>(1).map_err(map_sqlite_err)?)?,
                tokens: r.get::<_, i64>(2).map_err(map_sqlite_err)? as u64,
                turns: r.get::<_, i64>(3).map_err(map_sqlite_err)? as u64,
                cost_micros: r.get::<_, i64>(4).map_err(map_sqlite_err)? as u64,
            })),
            None => Ok(None),
        }
    }

    async fn charge_budget(&self, charge: &ArtexBudgetCharge) -> StoreResult<Uuid> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO artex_budget_charges (id, budget_id, tokens, turns, cost_micros, charged_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![
                charge.id.to_string(),
                charge.budget_id.to_string(),
                charge.tokens as i64,
                charge.turns as i64,
                charge.cost_micros as i64,
                charge.charged_at as i64,
            ],
        )
        .map_err(map_sqlite_err)?;
        Ok(charge.id)
    }
}

#[async_trait::async_trait]
impl LessonStore for SqliteStore {
    async fn create_lesson(&self, lesson: &ArtexLesson) -> StoreResult<Uuid> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO artex_lessons (id, task_id, title, content) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![
                lesson.id.to_string(),
                lesson.task_id.to_string(),
                lesson.title,
                lesson.content,
            ],
        )
        .map_err(map_sqlite_err)?;
        Ok(lesson.id)
    }

    async fn list_lessons_for_task(&self, task_id: Uuid) -> StoreResult<Vec<ArtexLesson>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT id, task_id, title, content
                 FROM artex_lessons WHERE task_id = ?1 ORDER BY id ASC",
            )
            .map_err(map_sqlite_err)?;
        let mut rows = stmt
            .query(rusqlite::params![task_id.to_string()])
            .map_err(map_sqlite_err)?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().map_err(map_sqlite_err)? {
            out.push(ArtexLesson {
                id: parse_uuid(&r.get::<_, String>(0).map_err(map_sqlite_err)?)?,
                task_id: parse_uuid(&r.get::<_, String>(1).map_err(map_sqlite_err)?)?,
                title: r.get(2).map_err(map_sqlite_err)?,
                content: r.get(3).map_err(map_sqlite_err)?,
            });
        }
        Ok(out)
    }
}

#[async_trait::async_trait]
impl ReceiptAnchorStore for SqliteStore {
    async fn create_anchor(&self, anchor: &ArtexReceiptAnchor) -> StoreResult<Uuid> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO artex_receipt_anchors (id, task_id, receipt_hash, anchor_ref)
             VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![
                anchor.id.to_string(),
                anchor.task_id.to_string(),
                anchor.receipt_hash,
                anchor.anchor_ref,
            ],
        )
        .map_err(map_sqlite_err)?;
        Ok(anchor.id)
    }

    async fn get_anchor_for_task(&self, task_id: Uuid) -> StoreResult<Option<ArtexReceiptAnchor>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT id, task_id, receipt_hash, anchor_ref
                 FROM artex_receipt_anchors WHERE task_id = ?1 ORDER BY id ASC LIMIT 1",
            )
            .map_err(map_sqlite_err)?;
        let mut rows = stmt
            .query(rusqlite::params![task_id.to_string()])
            .map_err(map_sqlite_err)?;
        match rows.next().map_err(map_sqlite_err)? {
            Some(r) => Ok(Some(ArtexReceiptAnchor {
                id: parse_uuid(&r.get::<_, String>(0).map_err(map_sqlite_err)?)?,
                task_id: parse_uuid(&r.get::<_, String>(1).map_err(map_sqlite_err)?)?,
                receipt_hash: r.get(2).map_err(map_sqlite_err)?,
                anchor_ref: r.get(3).map_err(map_sqlite_err)?,
            })),
            None => Ok(None),
        }
    }
}

#[async_trait::async_trait]
impl UserStore for SqliteStore {
    async fn create_user(&self, user: &ArtexUser) -> StoreResult<Uuid> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO artex_users (id, name, email) VALUES (?1, ?2, ?3)",
            rusqlite::params![user.id.to_string(), user.name, user.email],
        )
        .map_err(map_sqlite_err)?;
        Ok(user.id)
    }

    async fn get_user(&self, id: Uuid) -> StoreResult<Option<ArtexUser>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare("SELECT id, name, email FROM artex_users WHERE id = ?1")
            .map_err(map_sqlite_err)?;
        let mut rows = stmt
            .query(rusqlite::params![id.to_string()])
            .map_err(map_sqlite_err)?;
        match rows.next().map_err(map_sqlite_err)? {
            Some(r) => Ok(Some(ArtexUser {
                id: parse_uuid(&r.get::<_, String>(0).map_err(map_sqlite_err)?)?,
                name: r.get(1).map_err(map_sqlite_err)?,
                email: r.get(2).map_err(map_sqlite_err)?,
            })),
            None => Ok(None),
        }
    }
}

#[async_trait::async_trait]
impl SessionStore for SqliteStore {
    async fn create_session(&self, session: &ArtexSession) -> StoreResult<Uuid> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO artex_sessions (id, user_id, task_id, created_at)
             VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![
                session.id.to_string(),
                session.user_id.to_string(),
                session.task_id.map(|u| u.to_string()),
                session.created_at as i64,
            ],
        )
        .map_err(map_sqlite_err)?;
        Ok(session.id)
    }

    async fn get_session(&self, id: Uuid) -> StoreResult<Option<ArtexSession>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare("SELECT id, user_id, task_id, created_at FROM artex_sessions WHERE id = ?1")
            .map_err(map_sqlite_err)?;
        let mut rows = stmt
            .query(rusqlite::params![id.to_string()])
            .map_err(map_sqlite_err)?;
        match rows.next().map_err(map_sqlite_err)? {
            Some(r) => Ok(Some(ArtexSession {
                id: parse_uuid(&r.get::<_, String>(0).map_err(map_sqlite_err)?)?,
                user_id: parse_uuid(&r.get::<_, String>(1).map_err(map_sqlite_err)?)?,
                task_id: parse_opt_uuid(r.get(2).map_err(map_sqlite_err)?)?,
                created_at: r.get::<_, i64>(3).map_err(map_sqlite_err)? as u64,
            })),
            None => Ok(None),
        }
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
    async fn sqlite_store_in_memory_opens_and_migrates() {
        let store = SqliteStore::in_memory().unwrap();
        assert_eq!(store.schema_version().unwrap(), 3);
    }
}
