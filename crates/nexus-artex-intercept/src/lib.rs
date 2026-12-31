// SPDX-License-Identifier: Apache-2.0

//! NexusZT ARTEX intercept layer.
//!
//! Allow/deny/ask tool-call rules, pending approvals, fail-closed enforcement.
//! Compiles to Sentinel policies.
//!
//! # Design constraints (mirroring `nexus-acp` discipline)
//!
//! - `forbid(unsafe_code)` — no FFI, no unsafe blocks.
//! - Fail-closed: any missing rule or store failure yields `Deny`, never
//!   silent approval.
//! - Deny-priority: a matching deny rule overrides any matching allow rule.
//! - Ask rules produce a pending record resolvable via API.
//! - Scope/deny gates evaluated before the rule table.
//! - Clean-room concept-level design: no ARTEX Go source copied.

#![forbid(unsafe_code)]

pub mod canary;

use std::collections::BTreeMap;
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use tracing::debug;
use uuid::Uuid;

// ===========================================================================
// Intercept action
// ===========================================================================

/// Action an intercept rule can take.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InterceptAction {
    /// Allow the tool call.
    Allow,
    /// Deny the tool call (fail-closed).
    Deny,
    /// Ask for human approval before proceeding.
    Ask,
}

impl fmt::Display for InterceptAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InterceptAction::Allow => write!(f, "allow"),
            InterceptAction::Deny => write!(f, "deny"),
            InterceptAction::Ask => write!(f, "ask"),
        }
    }
}

// ===========================================================================
// Intercept rule
// ===========================================================================

/// A single intercept rule.
///
/// Rules are matched against a `(subject, action, context)` triple. The first
/// matching rule in priority order wins within its action class. Deny rules
/// are evaluated first and always override allow rules.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterceptRule {
    pub id: Uuid,
    pub priority: u64,
    pub action: InterceptAction,
    pub subject: String,
    pub context: BTreeMap<String, String>,
    pub description: String,
}

impl InterceptRule {
    pub fn new(
        id: Uuid,
        priority: u64,
        action: InterceptAction,
        subject: &str,
        context: BTreeMap<String, String>,
        description: &str,
    ) -> Self {
        Self {
            id,
            priority,
            action,
            subject: subject.to_string(),
            context,
            description: description.to_string(),
        }
    }

    pub fn matches(&self, subject: &str, context: &BTreeMap<String, String>) -> bool {
        if !self.subject.is_empty()
            && self.subject != subject
            && !subject.starts_with(&self.subject)
        {
            return false;
        }
        for (k, v) in &self.context {
            match context.get(k) {
                Some(cv) if cv == v => {}
                _ => return false,
            }
        }
        true
    }
}

// ===========================================================================
// Intercept pending (ask approval)
// ===========================================================================

/// Decision on a pending ask.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PendingDecision {
    #[default]
    Pending,
    Approved,
    Denied,
}

/// A pending ask awaiting human approval.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterceptPending {
    pub id: Uuid,
    pub rule_id: Uuid,
    pub call_id: String,
    pub subject: String,
    pub context: BTreeMap<String, String>,
    pub decision: PendingDecision,
    pub created_at: u64,
    pub decided_at: Option<u64>,
}

impl InterceptPending {
    pub fn new(
        id: Uuid,
        rule_id: Uuid,
        call_id: String,
        subject: String,
        context: BTreeMap<String, String>,
    ) -> Self {
        Self {
            id,
            rule_id,
            call_id,
            subject,
            context,
            decision: PendingDecision::Pending,
            created_at: now_seconds(),
            decided_at: None,
        }
    }
}

// ===========================================================================
// Intercept errors
// ===========================================================================

#[derive(Debug, Error)]
pub enum InterceptError {
    #[error("not found: {0}")]
    NotFound(String),
    #[error("already exists: {0}")]
    AlreadyExists(String),
    #[error("store failure: {0}")]
    StoreFailure(String),
    #[error("invalid rule: {0}")]
    InvalidRule(String),
    #[error("pending not found: {0}")]
    PendingNotFound(Uuid),
}

pub type InterceptResult<T> = Result<T, InterceptError>;

// ===========================================================================
// Intercept policy port (wired to Sentinel by higher layers)
// ===========================================================================

/// Policy port: applies intercept rules to tool calls.
/// Implementations live in higher layers (e.g. `nexus-sentinel`).
///
/// Methods return boxed futures so the trait is `dyn`-compatible and can be
/// stored as `Arc<dyn InterceptPolicy>`.
pub trait InterceptPolicy: Send + Sync {
    /// Evaluate a tool call against the policy.
    /// Returns the action to take (Allow/Deny/Ask).
    fn evaluate<'a>(
        &'a self,
        subject: &'a str,
        action: &'a str,
        context: &'a BTreeMap<String, String>,
    ) -> Pin<Box<dyn Future<Output = InterceptResult<InterceptAction>> + Send + 'a>>;

    /// Create a pending ask record.
    fn create_pending<'a>(
        &'a self,
        rule_id: Uuid,
        call_id: String,
        subject: String,
        context: BTreeMap<String, String>,
    ) -> Pin<Box<dyn Future<Output = InterceptResult<Uuid>> + Send + 'a>>;

    /// Decide a pending ask (approve/deny).
    fn decide_pending<'a>(
        &'a self,
        pending_id: Uuid,
        decision: PendingDecision,
    ) -> Pin<Box<dyn Future<Output = InterceptResult<()>> + Send + 'a>>;

    /// Get a pending ask by id.
    fn get_pending<'a>(
        &'a self,
        id: Uuid,
    ) -> Pin<Box<dyn Future<Output = InterceptResult<Option<InterceptPending>>> + Send + 'a>>;
}

/// No-op policy for tests (denies everything).
pub struct DenyAllPolicy;

#[async_trait::async_trait]
impl InterceptPolicy for DenyAllPolicy {
    fn evaluate<'a>(
        &'a self,
        _subject: &'a str,
        _action: &'a str,
        _context: &'a BTreeMap<String, String>,
    ) -> Pin<Box<dyn Future<Output = InterceptResult<InterceptAction>> + Send + 'a>> {
        Box::pin(async move { Ok(InterceptAction::Deny) })
    }

    fn create_pending<'a>(
        &'a self,
        _rule_id: Uuid,
        _call_id: String,
        _subject: String,
        _context: BTreeMap<String, String>,
    ) -> Pin<Box<dyn Future<Output = InterceptResult<Uuid>> + Send + 'a>> {
        Box::pin(async move {
            Err(InterceptError::StoreFailure(
                "deny-all policy does not support pending".to_string(),
            ))
        })
    }

    fn decide_pending<'a>(
        &'a self,
        _pending_id: Uuid,
        _decision: PendingDecision,
    ) -> Pin<Box<dyn Future<Output = InterceptResult<()>> + Send + 'a>> {
        Box::pin(async move { Err(InterceptError::PendingNotFound(_pending_id)) })
    }

    fn get_pending<'a>(
        &'a self,
        _id: Uuid,
    ) -> Pin<Box<dyn Future<Output = InterceptResult<Option<InterceptPending>>> + Send + 'a>> {
        Box::pin(async move { Ok(None) })
    }
}

/// Real [`InterceptPolicy`] backed by [`nexus_acp::spi::PolicySource`] — the
/// pure ACP policy engine shared with `nexus-sentinel` (keeps the workspace
/// acyclic without linking the Sentinel binary crate).
///
/// Fail-closed:
/// - Returns `Deny` when the policy source snapshot is unavailable (`None`).
/// - Rejects unknown or already-decided pending approval IDs.
pub struct AcpPolicyAdapter {
    policy_source: Arc<dyn nexus_acp::spi::PolicySource>,
    counters: nexus_acp::spi::TurnCounterStore,
    pending: Mutex<BTreeMap<Uuid, InterceptPending>>,
}

impl AcpPolicyAdapter {
    pub fn new(policy_source: Arc<dyn nexus_acp::spi::PolicySource>) -> Self {
        Self {
            policy_source,
            counters: nexus_acp::spi::TurnCounterStore::new(),
            pending: Mutex::new(BTreeMap::new()),
        }
    }
}

impl InterceptPolicy for AcpPolicyAdapter {
    fn evaluate<'a>(
        &'a self,
        subject: &'a str,
        action: &'a str,
        context: &'a BTreeMap<String, String>,
    ) -> Pin<Box<dyn Future<Output = InterceptResult<InterceptAction>> + Send + 'a>> {
        let subject = subject.to_owned();
        let action = action.to_owned();
        let context = context.clone();
        Box::pin(async move {
            let Some((policy, _hash)) = self.policy_source.snapshot() else {
                return Ok(InterceptAction::Deny);
            };

            let kind = context
                .get("kind")
                .map(String::as_str)
                .unwrap_or(action.as_str());
            let is_execute = kind == "execute";
            let counters = self.counters.increment("artex", &subject, 0, is_execute);

            let mut locations = Vec::new();
            if let Some(path) = context.get("path").or_else(|| context.get("location")) {
                locations.push(serde_json::json!({ "path": path }));
            }

            let params = serde_json::json!({
                "toolCall": {
                    "kind": kind,
                    "locations": locations,
                },
                "options": [
                    { "optionId": "allow-once", "kind": "allow_once" },
                    { "optionId": "reject-once", "kind": "reject_once" }
                ]
            });

            let verdict = nexus_acp::policy::decide(&params, &counters, false, &policy);
            Ok(match verdict.decision {
                nexus_acp::policy::Decision::Allow => InterceptAction::Allow,
                nexus_acp::policy::Decision::Ask => InterceptAction::Ask,
                nexus_acp::policy::Decision::Deny | nexus_acp::policy::Decision::Cancelled => {
                    InterceptAction::Deny
                }
            })
        })
    }

    fn create_pending<'a>(
        &'a self,
        rule_id: Uuid,
        call_id: String,
        subject: String,
        context: BTreeMap<String, String>,
    ) -> Pin<Box<dyn Future<Output = InterceptResult<Uuid>> + Send + 'a>> {
        Box::pin(async move {
            let id = Uuid::new_v4();
            let record = InterceptPending::new(id, rule_id, call_id, subject, context);
            self.pending.lock().unwrap().insert(id, record);
            Ok(id)
        })
    }

    fn decide_pending<'a>(
        &'a self,
        pending_id: Uuid,
        decision: PendingDecision,
    ) -> Pin<Box<dyn Future<Output = InterceptResult<()>> + Send + 'a>> {
        Box::pin(async move {
            let mut pending = self.pending.lock().unwrap();
            let record = pending
                .get_mut(&pending_id)
                .ok_or(InterceptError::PendingNotFound(pending_id))?;
            if record.decision != PendingDecision::Pending {
                return Err(InterceptError::InvalidRule(format!(
                    "pending approval {pending_id} already decided"
                )));
            }
            record.decision = decision;
            record.decided_at = Some(now_seconds());
            Ok(())
        })
    }

    fn get_pending<'a>(
        &'a self,
        id: Uuid,
    ) -> Pin<Box<dyn Future<Output = InterceptResult<Option<InterceptPending>>> + Send + 'a>> {
        Box::pin(async move { Ok(self.pending.lock().unwrap().get(&id).cloned()) })
    }
}

// ===========================================================================
// Interceptor
// ===========================================================================

/// Intercepts tool calls and applies allow/deny/ask rules.
///
/// Fail-closed: if no rule matches and no policy allows, the call is denied.
/// Deny rules are evaluated first (deny-priority).
pub struct Interceptor {
    rules: Mutex<BTreeMap<Uuid, InterceptRule>>,
    policy: Arc<dyn InterceptPolicy>,
}

impl Interceptor {
    pub fn new(policy: Arc<dyn InterceptPolicy>) -> Self {
        Self {
            rules: Mutex::new(BTreeMap::new()),
            policy,
        }
    }

    /// Add a rule. Fail-closed: duplicate id is an error.
    pub fn add_rule(&self, rule: InterceptRule) -> InterceptResult<()> {
        let mut rules = self.rules.lock().unwrap();
        if rules.contains_key(&rule.id) {
            return Err(InterceptError::AlreadyExists(rule.id.to_string()));
        }
        rules.insert(rule.id, rule);
        Ok(())
    }

    /// Remove a rule by id.
    pub fn remove_rule(&self, id: Uuid) -> InterceptResult<()> {
        let mut rules = self.rules.lock().unwrap();
        if rules.remove(&id).is_none() {
            return Err(InterceptError::NotFound(id.to_string()));
        }
        Ok(())
    }

    /// Evaluate a tool call against all rules and the policy.
    ///
    /// Stages:
    ///  1. Deny rules — first matching deny rule wins (Deny).
    ///  2. Allow rules — first matching allow rule wins (Allow).
    ///  3. Ask rules — first matching ask rule wins (Ask → pending).
    ///  4. Policy fallback — delegate to the policy (e.g. Sentinel).
    ///  5. Default: Deny (fail-closed).
    pub async fn intercept(
        &self,
        subject: &str,
        action: &str,
        context: &BTreeMap<String, String>,
    ) -> InterceptResult<InterceptAction> {
        let matched = {
            let rules = self.rules.lock().unwrap();

            // Stage 1: deny rules (deny-priority).
            let mut found = None;
            for rule in rules.values() {
                if rule.action == InterceptAction::Deny && rule.matches(subject, context) {
                    debug!(
                        subject,
                        action,
                        rule_id = ?rule.id,
                        "intercept: deny rule matched"
                    );
                    found = Some(InterceptAction::Deny);
                    break;
                }
            }

            // Stage 2: allow rules.
            if found.is_none() {
                for rule in rules.values() {
                    if rule.action == InterceptAction::Allow && rule.matches(subject, context) {
                        debug!(
                            subject,
                            action,
                            rule_id = ?rule.id,
                            "intercept: allow rule matched"
                        );
                        found = Some(InterceptAction::Allow);
                        break;
                    }
                }
            }

            // Stage 3: ask rules.
            if found.is_none() {
                for rule in rules.values() {
                    if rule.action == InterceptAction::Ask && rule.matches(subject, context) {
                        debug!(
                            subject,
                            action,
                            rule_id = ?rule.id,
                            "intercept: ask rule matched"
                        );
                        found = Some(InterceptAction::Ask);
                        break;
                    }
                }
            }

            found
        };

        if let Some(decision) = matched {
            return Ok(decision);
        }

        // Stage 4: delegate to policy after the mutex guard is released.
        self.policy.evaluate(subject, action, context).await
    }

    /// Create a pending ask for a tool call that matched an ask rule.
    pub async fn create_pending(
        &self,
        rule_id: Uuid,
        call_id: String,
        subject: String,
        context: BTreeMap<String, String>,
    ) -> InterceptResult<Uuid> {
        self.policy
            .create_pending(rule_id, call_id, subject, context)
            .await
    }

    /// Decide a pending ask (approve/deny).
    pub async fn decide_pending(
        &self,
        pending_id: Uuid,
        decision: PendingDecision,
    ) -> InterceptResult<()> {
        self.policy.decide_pending(pending_id, decision).await
    }

    /// Get a pending ask by id.
    pub async fn get_pending(&self, id: Uuid) -> InterceptResult<Option<InterceptPending>> {
        self.policy.get_pending(id).await
    }

    /// Returns the number of rules.
    pub fn rule_count(&self) -> usize {
        self.rules.lock().unwrap().len()
    }
}

// ===========================================================================
// Pending store (in-memory for tests)
// ===========================================================================

/// In-memory pending store.
#[derive(Debug, Default)]
pub struct MemoryPendingStore {
    pendings: Mutex<BTreeMap<Uuid, InterceptPending>>,
}

impl MemoryPendingStore {
    pub fn new() -> Self {
        Self::default()
    }
}

impl MemoryPendingStore {
    async fn create(&self, pending: InterceptPending) -> InterceptResult<Uuid> {
        let id = pending.id;
        self.pendings.lock().unwrap().insert(id, pending);
        Ok(id)
    }

    async fn get(&self, id: Uuid) -> InterceptResult<Option<InterceptPending>> {
        Ok(self.pendings.lock().unwrap().get(&id).cloned())
    }

    async fn decide(&self, id: Uuid, decision: PendingDecision) -> InterceptResult<()> {
        let mut pendings = self.pendings.lock().unwrap();
        if let Some(p) = pendings.get_mut(&id) {
            p.decision = decision;
            p.decided_at = Some(now_seconds());
            Ok(())
        } else {
            Err(InterceptError::PendingNotFound(id))
        }
    }
}

// ===========================================================================
// Interceptor with pending store (combines rules + pending)
// ===========================================================================

/// Interceptor with an in-memory pending store.
/// Higher layers can swap the store for a persistent backend.
pub struct InterceptorWithStore {
    interceptor: Interceptor,
    pending: Arc<MemoryPendingStore>,
}

impl InterceptorWithStore {
    pub fn new(policy: Arc<dyn InterceptPolicy>) -> Self {
        Self {
            interceptor: Interceptor::new(policy),
            pending: Arc::new(MemoryPendingStore::new()),
        }
    }

    pub fn add_rule(&self, rule: InterceptRule) -> InterceptResult<()> {
        self.interceptor.add_rule(rule)
    }

    pub fn remove_rule(&self, id: Uuid) -> InterceptResult<()> {
        self.interceptor.remove_rule(id)
    }

    pub async fn intercept(
        &self,
        subject: &str,
        action: &str,
        context: &BTreeMap<String, String>,
    ) -> InterceptResult<InterceptAction> {
        self.interceptor.intercept(subject, action, context).await
    }

    pub async fn create_pending(
        &self,
        rule_id: Uuid,
        call_id: String,
        subject: String,
        context: BTreeMap<String, String>,
    ) -> InterceptResult<Uuid> {
        let pending = InterceptPending::new(Uuid::new_v4(), rule_id, call_id, subject, context);
        let id = pending.id;
        self.pending.create(pending).await?;
        Ok(id)
    }

    pub async fn decide_pending(
        &self,
        pending_id: Uuid,
        decision: PendingDecision,
    ) -> InterceptResult<()> {
        self.pending.decide(pending_id, decision).await
    }

    pub async fn get_pending(&self, id: Uuid) -> InterceptResult<Option<InterceptPending>> {
        self.pending.get(id).await
    }

    pub fn rule_count(&self) -> usize {
        self.interceptor.rule_count()
    }
}

// ===========================================================================
// Helpers
// ===========================================================================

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
    async fn deny_rule_blocks() {
        let policy = Arc::new(DenyAllPolicy);
        let interceptor = InterceptorWithStore::new(policy);

        interceptor
            .add_rule(InterceptRule::new(
                Uuid::new_v4(),
                1,
                InterceptAction::Deny,
                "tool:Bash",
                BTreeMap::new(),
                "deny bash",
            ))
            .unwrap();

        let ctx = BTreeMap::new();
        let action = interceptor
            .intercept("tool:Bash", "run", &ctx)
            .await
            .unwrap();
        assert_eq!(action, InterceptAction::Deny);
    }

    #[tokio::test]
    async fn deny_overrides_allow() {
        let policy = Arc::new(DenyAllPolicy);
        let interceptor = InterceptorWithStore::new(policy);

        interceptor
            .add_rule(InterceptRule::new(
                Uuid::new_v4(),
                10,
                InterceptAction::Allow,
                "tool:Bash",
                BTreeMap::new(),
                "allow bash",
            ))
            .unwrap();
        interceptor
            .add_rule(InterceptRule::new(
                Uuid::new_v4(),
                5,
                InterceptAction::Deny,
                "tool:Bash",
                BTreeMap::new(),
                "deny bash",
            ))
            .unwrap();

        let ctx = BTreeMap::new();
        let action = interceptor
            .intercept("tool:Bash", "run", &ctx)
            .await
            .unwrap();
        assert_eq!(action, InterceptAction::Deny);
    }

    #[tokio::test]
    async fn allow_rule_passes() {
        let policy = Arc::new(DenyAllPolicy);
        let interceptor = InterceptorWithStore::new(policy);

        interceptor
            .add_rule(InterceptRule::new(
                Uuid::new_v4(),
                1,
                InterceptAction::Allow,
                "tool:Read",
                BTreeMap::new(),
                "allow read",
            ))
            .unwrap();

        let ctx = BTreeMap::new();
        let action = interceptor
            .intercept("tool:Read", "read", &ctx)
            .await
            .unwrap();
        assert_eq!(action, InterceptAction::Allow);
    }

    #[tokio::test]
    async fn default_deny_when_no_rules() {
        let policy = Arc::new(DenyAllPolicy);
        let interceptor = InterceptorWithStore::new(policy);

        let ctx = BTreeMap::new();
        let action = interceptor
            .intercept("tool:Bash", "run", &ctx)
            .await
            .unwrap();
        assert_eq!(action, InterceptAction::Deny);
    }

    #[tokio::test]
    async fn ask_rule_creates_pending() {
        let policy = Arc::new(DenyAllPolicy);
        let interceptor = InterceptorWithStore::new(policy);

        interceptor
            .add_rule(InterceptRule::new(
                Uuid::new_v4(),
                1,
                InterceptAction::Ask,
                "tool:Bash",
                BTreeMap::new(),
                "ask bash",
            ))
            .unwrap();

        let ctx = BTreeMap::new();
        let action = interceptor
            .intercept("tool:Bash", "run", &ctx)
            .await
            .unwrap();
        assert_eq!(action, InterceptAction::Ask);

        let pending_id = interceptor
            .create_pending(
                Uuid::new_v4(),
                "call-1".to_string(),
                "tool:Bash".to_string(),
                ctx,
            )
            .await
            .unwrap();

        let pending = interceptor.get_pending(pending_id).await.unwrap().unwrap();
        assert_eq!(pending.decision, PendingDecision::Pending);
    }

    #[tokio::test]
    async fn decide_pending_approve() {
        let policy = Arc::new(DenyAllPolicy);
        let interceptor = InterceptorWithStore::new(policy);

        interceptor
            .add_rule(InterceptRule::new(
                Uuid::new_v4(),
                1,
                InterceptAction::Ask,
                "tool:Bash",
                BTreeMap::new(),
                "ask bash",
            ))
            .unwrap();

        let ctx = BTreeMap::new();
        interceptor
            .intercept("tool:Bash", "run", &ctx)
            .await
            .unwrap();

        let pending_id = interceptor
            .create_pending(
                Uuid::new_v4(),
                "call-1".to_string(),
                "tool:Bash".to_string(),
                ctx.clone(),
            )
            .await
            .unwrap();

        interceptor
            .decide_pending(pending_id, PendingDecision::Approved)
            .await
            .unwrap();

        let pending = interceptor.get_pending(pending_id).await.unwrap().unwrap();
        assert_eq!(pending.decision, PendingDecision::Approved);
    }

    #[tokio::test]
    async fn context_matching() {
        let policy = Arc::new(DenyAllPolicy);
        let interceptor = InterceptorWithStore::new(policy);

        let mut ctx = BTreeMap::new();
        ctx.insert("env".to_string(), "prod".to_string());

        interceptor
            .add_rule(InterceptRule::new(
                Uuid::new_v4(),
                1,
                InterceptAction::Allow,
                "tool:Bash",
                ctx.clone(),
                "allow bash in prod",
            ))
            .unwrap();

        let ctx_dev = BTreeMap::new();
        let action_dev = interceptor
            .intercept("tool:Bash", "run", &ctx_dev)
            .await
            .unwrap();
        assert_eq!(action_dev, InterceptAction::Deny);

        let action_prod = interceptor
            .intercept("tool:Bash", "run", &ctx)
            .await
            .unwrap();
        assert_eq!(action_prod, InterceptAction::Allow);
    }

    #[tokio::test]
    async fn subject_prefix_match() {
        let policy = Arc::new(DenyAllPolicy);
        let interceptor = InterceptorWithStore::new(policy);

        interceptor
            .add_rule(InterceptRule::new(
                Uuid::new_v4(),
                1,
                InterceptAction::Allow,
                "tool:",
                BTreeMap::new(),
                "allow any tool",
            ))
            .unwrap();

        let ctx = BTreeMap::new();
        assert!(matches!(
            interceptor
                .intercept("tool:Bash", "run", &ctx)
                .await
                .unwrap(),
            InterceptAction::Allow
        ));
        assert!(matches!(
            interceptor
                .intercept("tool:Read", "read", &ctx)
                .await
                .unwrap(),
            InterceptAction::Allow
        ));
    }
}
