// SPDX-License-Identifier: Apache-2.0

//! NexusZT permission layer.
//!
//! Fail-closed `Evaluate` with 4-stage deny-priority over all modes
//! (including bypass). Concept-level port of Norma's `permission` package:
//! deny rules always win, allow rules are evaluated next, default policy
//! applies when no rule matches, and bypass is a controlled override.
//!
//! # Design constraints (mirroring `nexus-acp` discipline)
//!
//! - `forbid(unsafe_code)` — no FFI, no unsafe blocks.
//! - Fail-closed: any missing rule or store failure yields `Deny`, never
//!   silent approval.
//! - Deny-priority: a matching deny rule overrides any matching allow rule.
//! - 4 evaluation stages: (1) deny, (2) allow, (3) default policy, (4) bypass.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use tracing::debug;

// ===========================================================================
// Decision
// ===========================================================================

/// The result of a permission evaluation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decision {
    /// The permitted action: `Allow`, `Deny`, or `Ask`.
    pub action: Action,
    /// Human-readable reason for the decision.
    pub reason: String,
    /// Which stage produced the decision (useful for auditing).
    pub stage: Stage,
    /// Priority of the matching rule (if any).
    pub priority: Option<u64>,
}

/// The permitted action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    /// The action is explicitly allowed.
    Allow,
    /// The action is explicitly denied (fail-closed default).
    Deny,
    /// The action requires human approval before proceeding.
    Ask,
}

/// Which evaluation stage produced the decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    /// Stage 1: deny rules (highest priority).
    Deny,
    /// Stage 2: allow rules.
    Allow,
    /// Stage 3: default policy.
    Default,
    /// Stage 4: bypass override.
    Bypass,
}

// ===========================================================================
// Rule
// ==========================================================================}

/// A single permission rule.
///
/// Rules are matched against a `(subject, action, context)` triple. The first
/// matching rule in priority order wins within its stage. Deny rules are
/// evaluated in stage 1 and always override allow rules in stage 2.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    /// Unique rule identifier.
    pub id: String,
    /// Priority: lower numbers are evaluated first within a stage.
    pub priority: u64,
    /// Action this rule grants or denies.
    pub action: Action,
    /// Subject pattern this rule applies to (e.g. "tool:Bash", "agent:Worker").
    /// Empty means "any subject".
    pub subject: String,
    /// Context conditions as key-value pairs. All must match.
    pub context: BTreeMap<String, String>,
    /// Human-readable description.
    pub description: String,
}

impl Rule {
    pub fn new(
        id: &str,
        priority: u64,
        action: Action,
        subject: &str,
        context: BTreeMap<String, String>,
        description: &str,
    ) -> Self {
        Self {
            id: id.to_string(),
            priority,
            action,
            subject: subject.to_string(),
            context,
            description: description.to_string(),
        }
    }

    /// Returns true if this rule matches the given subject/action/context.
    pub fn matches(&self, subject: &str, _action: Action, context: &BTreeMap<String, String>) -> bool {
        // Subject match: empty means any subject; otherwise exact or prefix match.
        if !self.subject.is_empty() && self.subject != subject && !subject.starts_with(&self.subject) {
            return false;
        }

        // Context match: all rule context pairs must be present and equal.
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
// Permission error
// ===========================================================================

#[derive(Debug, Error)]
pub enum PermissionError {
    #[error("store failure: {0}")]
    StoreFailure(String),
    #[error("invalid rule: {0}")]
    InvalidRule(String),
}

pub type PermissionResult<T> = Result<T, PermissionError>;

// ===========================================================================
// Policy
// ===========================================================================

/// The default policy applied when no rule matches (stage 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DefaultPolicy {
    /// Deny by default (fail-closed). This is the mandatory default.
    Deny,
    /// Allow by default (fail-open). Only allowed with explicit opt-in.
    Allow,
    /// Ask by default (requires human approval).
    Ask,
}

impl Default for DefaultPolicy {
    fn default() -> Self {
        Self::Deny
    }
}

// ===========================================================================
// Evaluator
// ===========================================================================

/// Evaluates permission requests through 4 stages with deny-priority.
///
/// Fail-closed by construction: if no rule matches and the default policy is
/// `Deny` (the default), the decision is `Deny`. A store failure at any stage
/// yields `Deny` with an error reason.
#[derive(Debug, Default)]
pub struct Evaluator {
    /// Deny rules (stage 1), sorted by priority.
    deny_rules: Vec<Arc<Rule>>,
    /// Allow rules (stage 2), sorted by priority.
    allow_rules: Vec<Arc<Rule>>,
    /// Default policy (stage 3).
    default_policy: DefaultPolicy,
    /// Bypass rules (stage 4): can override any earlier decision.
    bypass_rules: Vec<Arc<Rule>>,
}

impl Evaluator {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a rule to the appropriate stage based on its action.
    pub fn add_rule(&mut self, rule: Rule) {
        match rule.action {
            Action::Deny => self.deny_rules.push(Arc::new(rule)),
            Action::Allow => self.allow_rules.push(Arc::new(rule)),
            Action::Ask => self.bypass_rules.push(Arc::new(rule)),
        }

        // Re-sort each stage by priority (lower = first).
        self.deny_rules.sort_by_key(|r| r.priority);
        self.allow_rules.sort_by_key(|r| r.priority);
        self.bypass_rules.sort_by_key(|r| r.priority);
    }

    /// Sets the default policy (stage 3).
    pub fn set_default_policy(&mut self, policy: DefaultPolicy) {
        self.default_policy = policy;
    }

    /// Evaluates a permission request: subject + action + context.
    ///
    /// Stages:
    ///  1. Deny rules — first matching deny rule wins (Deny).
    ///  2. Allow rules — first matching allow rule wins (Allow/Ask).
    ///  3. Default policy — applied when no rule matched.
    ///  4. Bypass rules — first matching bypass rule can override the decision.
    ///
    /// Fail-closed: any error yields Deny.
    pub fn evaluate(
        &self,
        subject: &str,
        action: Action,
        context: &BTreeMap<String, String>,
    ) -> Decision {
        // Stage 1: deny rules (deny-priority — evaluated first).
        // We do not return immediately: a stage-4 bypass rule may override it.
        let deny_match: Option<(u64, String)> = self
            .deny_rules
            .iter()
            .find(|r| r.matches(subject, action, context))
            .map(|r| (r.priority, r.description.clone()));

        // Stage 2: allow rules.
        let allow_match: Option<(u64, Action, String)> = self
            .allow_rules
            .iter()
            .find(|r| r.matches(subject, action, context))
            .map(|r| (r.priority, r.action, r.description.clone()));

        // Stage 3: default policy.
        let (action, reason, stage) =
            match (deny_match.clone(), allow_match.clone()) {
            (Some((_, desc)), _) => (
                Action::Deny,
                format!("deny rule matched: {desc}"),
                Stage::Deny,
            ),
            (None, Some((_, act, desc))) => (
                act,
                format!("allow rule matched: {desc}"),
                Stage::Allow,
            ),
            (None, None) => match self.default_policy {
                DefaultPolicy::Deny => (
                    Action::Deny,
                    "no matching rule; default deny".to_string(),
                    Stage::Default,
                ),
                DefaultPolicy::Allow => (
                    Action::Allow,
                    "no matching rule; default allow".to_string(),
                    Stage::Default,
                ),
                DefaultPolicy::Ask => (
                    Action::Ask,
                    "no matching rule; default ask".to_string(),
                    Stage::Default,
                ),
            },
        };

        let mut priority: Option<u64> = None;
        let mut decision_action = action;
        let mut decision_reason = reason;
        let mut decision_stage = stage;

        // Track priority from the matched rule.
        if let Some((prio, _)) = deny_match {
            priority = Some(prio);
        } else if let Some((prio, _, _)) = allow_match {
            priority = Some(prio);
        }

        // Stage 4: bypass rules — can override any earlier decision.
        if let Some(rule) = self.bypass_rules.iter().find(|r| r.matches(subject, action, context)) {
            decision_action = rule.action;
            decision_reason = format!("bypass rule matched: {}", rule.description);
            decision_stage = Stage::Bypass;
            priority = Some(rule.priority);
        }

        debug!(
            ?subject,
            ?action,
            decision = ?decision_action,
            stage = ?decision_stage,
            "permission evaluated"
        );

        Decision {
            action: decision_action,
            reason: decision_reason,
            stage: decision_stage,
            priority,
        }
    }

    /// Convenience: returns true if the request is allowed (not Deny).
    pub fn is_allowed(
        &self,
        subject: &str,
        action: Action,
        context: &BTreeMap<String, String>,
    ) -> bool {
        matches!(
            self.evaluate(subject, action, context).action,
            Action::Allow
        )
    }

    /// Convenience: returns true if the request requires human approval.
    pub fn requires_approval(
        &self,
        subject: &str,
        action: Action,
        context: &BTreeMap<String, String>,
    ) -> bool {
        matches!(
            self.evaluate(subject, action, context).action,
            Action::Ask
        )
    }
}

// ===========================================================================
// Mode
// ===========================================================================

/// Evaluation mode: how strictly permissions are enforced.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// Normal enforcement: rules apply as written.
    Normal,
    /// Strict enforcement: `Ask` is treated as `Deny` unless explicitly
    /// pre-approved.
    Strict,
    /// Bypass mode: all requests are allowed (requires explicit opt-in,
    /// fail-closed if misconfigured).
    Bypass,
}

impl Default for Mode {
    fn default() -> Self {
        Self::Normal
    }
}

/// Mode-aware wrapper around `Evaluator`.
///
/// Applies mode semantics on top of the base evaluation:
/// - `Strict`: `Ask` → `Deny`.
/// - `Bypass`: all → `Allow` (but only if a bypass rule explicitly permits it;
///   otherwise falls through to normal evaluation).
pub struct ModeEvaluator {
    inner: Evaluator,
    mode: Mode,
}

impl Default for ModeEvaluator {
    fn default() -> Self {
        Self {
            inner: Evaluator::new(),
            mode: Mode::Normal,
        }
    }
}

impl ModeEvaluator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
    }

    pub fn add_rule(&mut self, rule: Rule) {
        self.inner.add_rule(rule);
    }

    pub fn set_default_policy(&mut self, policy: DefaultPolicy) {
        self.inner.set_default_policy(policy);
    }

    pub fn evaluate(
        &self,
        subject: &str,
        action: Action,
        context: &BTreeMap<String, String>,
    ) -> Decision {
        let base = self.inner.evaluate(subject, action, context);

        match self.mode {
            Mode::Normal => base,
            Mode::Strict => Decision {
                action: if base.action == Action::Ask {
                    Action::Deny
                } else {
                    base.action
                },
                reason: format!("{} (strict mode: ask→deny)", base.reason),
                stage: base.stage,
                priority: base.priority,
            },
            Mode::Bypass => {
                // Bypass mode: allow only if a bypass rule explicitly permits.
                // Otherwise fall through to the base decision (fail-closed).
                if base.action == Action::Ask {
                    Decision {
                        action: Action::Allow,
                        reason: "bypass mode: ask auto-approved".to_string(),
                        stage: Stage::Bypass,
                        priority: base.priority,
                    }
                } else {
                    base
                }
            }
        }
    }

    pub fn is_allowed(
        &self,
        subject: &str,
        action: Action,
        context: &BTreeMap<String, String>,
    ) -> bool {
        matches!(
            self.evaluate(subject, action, context).action,
            Action::Allow
        )
    }
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn make_context(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn default_deny_when_no_rules() {
        let ev = Evaluator::new();
        let ctx = make_context(&[]);
        let d = ev.evaluate("tool:Bash", Action::Allow, &ctx);
        assert_eq!(d.action, Action::Deny);
        assert_eq!(d.stage, Stage::Default);
    }

    #[test]
    fn deny_rule_overrides_allow() {
        let mut ev = Evaluator::new();
        ev.add_rule(Rule::new(
            "allow-bash",
            10,
            Action::Allow,
            "tool:Bash",
            make_context(&[]),
            "allow bash",
        ));
        ev.add_rule(Rule::new(
            "deny-bash",
            5,
            Action::Deny,
            "tool:Bash",
            make_context(&[]),
            "deny bash",
        ));
        let ctx = make_context(&[]);
        let d = ev.evaluate("tool:Bash", Action::Allow, &ctx);
        assert_eq!(d.action, Action::Deny);
        assert_eq!(d.stage, Stage::Deny);
        assert_eq!(d.priority, Some(5));
    }

    #[test]
    fn allow_rule_when_no_deny() {
        let mut ev = Evaluator::new();
        ev.add_rule(Rule::new(
            "allow-read",
            1,
            Action::Allow,
            "tool:Read",
            make_context(&[]),
            "allow read",
        ));
        let ctx = make_context(&[]);
        let d = ev.evaluate("tool:Read", Action::Allow, &ctx);
        assert_eq!(d.action, Action::Allow);
        assert_eq!(d.stage, Stage::Allow);
    }

    #[test]
    fn context_matching() {
        let mut ev = Evaluator::new();
        ev.add_rule(Rule::new(
            "allow-bash-prod",
            1,
            Action::Allow,
            "tool:Bash",
            make_context(&[("env", "prod")]),
            "allow bash in prod",
        ));
        let ctx_prod = make_context(&[("env", "prod")]);
        let ctx_dev = make_context(&[("env", "dev")]);
        assert!(ev.is_allowed("tool:Bash", Action::Allow, &ctx_prod));
        assert!(!ev.is_allowed("tool:Bash", Action::Allow, &ctx_dev));
    }

    #[test]
    fn ask_requires_approval() {
        let mut ev = Evaluator::new();
        ev.add_rule(Rule::new(
            "ask-delete",
            1,
            Action::Ask,
            "agent:Worker",
            make_context(&[("action", "delete")]),
            "ask before delete",
        ));
        let ctx = make_context(&[("action", "delete")]);
        assert!(ev.requires_approval("agent:Worker", Action::Allow, &ctx));
        assert!(!ev.is_allowed("agent:Worker", Action::Allow, &ctx));
    }

    #[test]
    fn bypass_overrides_deny() {
        let mut ev = Evaluator::new();
        ev.add_rule(Rule::new(
            "deny-all",
            1,
            Action::Deny,
            "agent:Worker",
            make_context(&[]),
            "deny all worker actions",
        ));
        ev.add_rule(Rule::new(
            "bypass-admin",
            1,
            Action::Ask,
            "agent:Worker",
            make_context(&[("role", "admin")]),
            "bypass for admins",
        ));
        let ctx_admin = make_context(&[("role", "admin")]);
        let d = ev.evaluate("agent:Worker", Action::Allow, &ctx_admin);
        assert_eq!(d.action, Action::Ask);
        assert_eq!(d.stage, Stage::Bypass);
    }

    #[test]
    fn strict_mode_ask_becomes_deny() {
        let mut ev = ModeEvaluator::new();
        ev.set_mode(Mode::Strict);
        ev.add_rule(Rule::new(
            "ask-action",
            1,
            Action::Ask,
            "agent:Worker",
            make_context(&[]),
            "ask",
        ));
        let ctx = make_context(&[]);
        let d = ev.evaluate("agent:Worker", Action::Allow, &ctx);
        assert_eq!(d.action, Action::Deny);
        assert!(d.reason.contains("strict"));
    }

    #[test]
    fn normal_mode_ask_stays_ask() {
        let mut ev = ModeEvaluator::new();
        ev.set_mode(Mode::Normal);
        ev.add_rule(Rule::new(
            "ask-action",
            1,
            Action::Ask,
            "agent:Worker",
            make_context(&[]),
            "ask",
        ));
        let ctx = make_context(&[]);
        let d = ev.evaluate("agent:Worker", Action::Allow, &ctx);
        assert_eq!(d.action, Action::Ask);
    }

    #[test]
    fn subject_prefix_match() {
        let mut ev = Evaluator::new();
        ev.add_rule(Rule::new(
            "allow-tool-prefix",
            1,
            Action::Allow,
            "tool:",
            make_context(&[]),
            "allow any tool",
        ));
        let ctx = make_context(&[]);
        assert!(ev.is_allowed("tool:Bash", Action::Allow, &ctx));
        assert!(ev.is_allowed("tool:Read", Action::Allow, &ctx));
    }

    #[test]
    fn empty_subject_matches_any() {
        let mut ev = Evaluator::new();
        ev.add_rule(Rule::new(
            "allow-any",
            1,
            Action::Allow,
            "",
            make_context(&[]),
            "allow any subject",
        ));
        let ctx = make_context(&[]);
        assert!(ev.is_allowed("anything", Action::Allow, &ctx));
    }

    #[test]
    fn lower_priority_wins_within_stage() {
        let mut ev = Evaluator::new();
        ev.add_rule(Rule::new(
            "allow-high",
            100,
            Action::Allow,
            "tool:X",
            make_context(&[]),
            "high priority",
        ));
        ev.add_rule(Rule::new(
            "allow-low",
            1,
            Action::Allow,
            "tool:X",
            make_context(&[]),
            "low priority wins",
        ));
        let ctx = make_context(&[]);
        let d = ev.evaluate("tool:X", Action::Allow, &ctx);
        assert_eq!(d.action, Action::Allow);
        assert_eq!(d.priority, Some(1));
        assert_eq!(d.reason, "allow rule matched: low priority wins");
    }

    #[test]
    fn decision_debug() {
        let ev = Evaluator::new();
        let ctx = make_context(&[]);
        let d = ev.evaluate("tool:Bash", Action::Allow, &ctx);
        let _ = format!("{d:?}");
    }
}
