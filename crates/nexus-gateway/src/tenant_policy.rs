//! Per-tenant verification policy engine for tool-call enforcement.
//!
//! Each tenant owns a `policy.toml` that maps roles to allowed actions and
//! each action to a receipt kind, TSA/DoubleSigner requirements, and amount
//! thresholds. The engine evaluates an [`AgentIntent`] against the tenant's
//! policy and returns an [`InterceptResult`]: authorized, blocked, or pending
//! human oversight.
//!
//! This is the policy layer the Fase 1 Tool Interceptor (14-step `intercept()`)
//! consults before executing any tool call. It is pure Rust: no I/O beyond
//! loading `policy.toml`, no clock, no network.

use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// A verified tenant action intent, produced by the Tool Interceptor before
/// any tool call is executed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentIntent {
    /// Globally unique intent identifier.
    pub intent_id: Uuid,
    /// Tenant the intent belongs to.
    pub tenant_id: String,
    /// Agent identity issuing the call.
    pub agent_id: String,
    /// Type of action being attempted (e.g. "trade", "diagnose", "browse").
    pub action_type: String,
    /// Tool name being invoked.
    pub tool_name: String,
    /// Tool arguments (JSON).
    pub args: serde_json::Value,
    /// Tool call context (JSON).
    pub context: serde_json::Value,
    /// Unix seconds at which the intent was created.
    pub timestamp: u64,
    /// Classified risk tier (aligned with ZeroTrust validRiskTiers).
    pub risk_tier: RiskTier,
    /// Whether the action requires human oversight before execution.
    pub requires_human_oversight: bool,
}

/// Risk tier classification, aligned with ZeroTrust `validRiskTiers`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash)]
#[serde(rename_all = "snake_case")]
pub enum RiskTier {
    Prohibited,
    HighRiskAnnexI,
    /// Explicit rename: serde's `snake_case` would produce `high_risk_annex_i_i_i`.
    #[serde(rename = "high_risk_annex_iii")]
    HighRiskAnnexIII,
    LimitedArt50,
    Minimal,
}

/// Canonical default `policy.toml` for a tenant, using only the risk-tier
/// strings accepted by [`RiskTier`] and ZeroTrust `validRiskTiers`.
///
/// The Owner role may act at every non-prohibited risk tier on the standard
/// actions; `prohibited` is always blocked by the engine regardless of policy.
#[must_use]
pub fn default_policy_toml(tenant_id: &str) -> String {
    // Escape TOML basic-string metacharacters so the generator cannot emit an
    // invalid document for an unexpected tenant id.
    let escaped = tenant_id.replace('\\', "\\\\").replace('"', "\\\"");
    format!(
        r#"version = 1
tenant_id = "{escaped}"

[roles.owner]
allowed_actions = ["trade", "diagnose", "browse", "click"]
risk_tiers = ["minimal", "limited_art50", "high_risk_annex_i", "high_risk_annex_iii"]
requires_human_oversight = false

[actions.trade]
receipt_kind = 9
requires_tsa = true
requires_double_signer = true
max_amount_bps = 5000
human_oversight_threshold_bps = 3000

[actions.diagnose]
receipt_kind = 9
requires_tsa = false
requires_double_signer = false

[actions.browse]
receipt_kind = 8
requires_tsa = false
requires_double_signer = false

[actions.click]
receipt_kind = 8
requires_tsa = false
requires_double_signer = false
"#
    )
}

/// Result of evaluating an intent against a tenant policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InterceptResult {
    /// The tool call is authorized: proceed with signing and execution.
    Authorized {
        /// Receipt id assigned to this intent.
        receipt_id: Uuid,
        /// Receipt kind code (8..=13) to seal under.
        receipt_kind: u8,
        /// Merkle leaf index, once anchored (None until anchored).
        merkle_leaf_index: Option<u64>,
    },
    /// The tool call is blocked: do not execute.
    Blocked {
        /// Why the intent was refused.
        reason: BlockReason,
        /// Receipt id recorded for the blocked attempt (audit trail).
        receipt_id: Uuid,
    },
    /// The tool call requires human oversight before execution.
    PendingHumanOversight {
        /// Receipt id of the main intent.
        receipt_id: Uuid,
        /// Receipt id of the HumanOversight (Kind 10) interrupt.
        human_oversight_receipt_id: Uuid,
        /// Unix seconds at which the oversight window expires.
        expires_at: u64,
    },
}

/// Why an intent was blocked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlockReason {
    ProhibitedRiskTier,
    NoVerifyPolicyFound,
    RoleNotAuthorized,
    ActionNotAllowedForRole,
    NacCoreUnavailable,
    SignatureFailed,
}

/// One role's policy within a tenant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RolePolicy {
    /// Action types this role may perform.
    pub allowed_actions: Vec<String>,
    /// Risk tiers this role is allowed to act at.
    pub risk_tiers: Vec<RiskTier>,
    /// Whether this role requires human oversight for high-risk actions.
    pub requires_human_oversight: bool,
}

/// One action's policy within a tenant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionPolicy {
    /// Receipt kind code (8..=13) to seal this action under.
    pub receipt_kind: u8,
    /// Whether a TSA RFC 3161 timestamp is required.
    pub requires_tsa: bool,
    /// Whether a DoubleSigner (Ed25519 + ML-DSA-65) signature is required.
    pub requires_double_signer: bool,
    /// Maximum amount in basis points (0..=10_000), if any.
    pub max_amount_bps: Option<u32>,
    /// Human oversight threshold in basis points, if any.
    pub human_oversight_threshold_bps: Option<u32>,
}

/// The complete verification policy for one tenant, loaded from `policy.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TenantVerifyPolicy {
    /// Policy document version.
    pub version: u32,
    /// Tenant this policy belongs to.
    pub tenant_id: String,
    /// Roles and their permissions, keyed by role name (e.g. "deployer", "provider").
    pub roles: HashMap<String, RolePolicy>,
    /// Actions and their enforcement rules, keyed by action type.
    pub actions: HashMap<String, ActionPolicy>,
    /// Optional log verification key for anchor chain validation.
    pub log_vkey: Option<String>,
}

/// Errors from policy loading and evaluation.
#[derive(Debug, Error)]
pub enum PolicyError {
    /// No policy exists for the given tenant.
    #[error("tenant policy not found for tenant {0}")]
    NoVerifyPolicyFound(String),
    /// The role is not defined in the tenant's policy.
    #[error("role {0} not authorized in tenant {1}")]
    RoleNotAuthorized(String, String),
    /// The action is not allowed for the given role in the tenant.
    #[error("action {0} not allowed for role {1} in tenant {2}")]
    ActionNotAllowedForRole(String, String, String),
    /// Policy file I/O failure.
    #[error("policy file I/O: {0}")]
    Io(#[from] std::io::Error),
    /// Policy TOML parse failure.
    #[error("policy parse error: {0}")]
    Parse(String),
}

/// The engine that evaluates tenant policies.
///
/// Holds all loaded tenant policies in memory. Lookups are by tenant id.
pub struct TenantPolicyEngine {
    policies: HashMap<String, TenantVerifyPolicy>,
}

impl TenantPolicyEngine {
    /// Loads all tenant policies from `dir`, expecting `<tenant-id>/policy.toml`
    /// for each subdirectory.
    ///
    /// Returns an empty engine if `dir` does not exist.
    pub fn load_from_dir(dir: &Path) -> Result<Self, PolicyError> {
        let mut policies = HashMap::new();
        if !dir.is_dir() {
            return Ok(Self { policies });
        }
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                let tenant_id = entry.file_name().to_string_lossy().to_string();
                let policy_path = path.join("policy.toml");
                if policy_path.is_file() {
                    let content = std::fs::read_to_string(&policy_path)?;
                    let policy: TenantVerifyPolicy = toml::from_str(&content).map_err(|e| {
                        PolicyError::Parse(format!("{}: {}", policy_path.display(), e))
                    })?;
                    policies.insert(tenant_id, policy);
                }
            }
        }
        Ok(Self { policies })
    }

    /// Evaluates an [`AgentIntent`] against the tenant's policy.
    ///
    /// Returns `Ok(InterceptResult)` with the decision, or `Err` if the
    /// evaluation itself cannot proceed (e.g. malformed policy).
    pub fn evaluate(&self, intent: &AgentIntent) -> Result<InterceptResult, PolicyError> {
        // Step 1: Prohibited risk tier -> block immediately (fail-closed).
        if intent.risk_tier == RiskTier::Prohibited {
            return Ok(InterceptResult::Blocked {
                reason: BlockReason::ProhibitedRiskTier,
                receipt_id: intent.intent_id,
            });
        }

        // Step 2: Tenant policy must exist.
        let policy = self
            .policies
            .get(&intent.tenant_id)
            .ok_or_else(|| PolicyError::NoVerifyPolicyFound(intent.tenant_id.clone()))?;

        // Step 3: The agent's role must be authorized in this tenant.
        // The agent_id doubles as the role key in the policy (e.g. "deployer").
        let role_policy = policy.roles.get(&intent.agent_id).ok_or_else(|| {
            PolicyError::RoleNotAuthorized(intent.agent_id.clone(), intent.tenant_id.clone())
        })?;

        // Step 4: The action must be allowed for this role.
        if !role_policy.allowed_actions.contains(&intent.action_type) {
            return Ok(InterceptResult::Blocked {
                reason: BlockReason::ActionNotAllowedForRole,
                receipt_id: intent.intent_id,
            });
        }

        // Step 5: The risk tier must be permitted for this role.
        if !role_policy.risk_tiers.contains(&intent.risk_tier) {
            return Ok(InterceptResult::Blocked {
                reason: BlockReason::ActionNotAllowedForRole,
                receipt_id: intent.intent_id,
            });
        }

        // Step 6: Look up the action's enforcement rules.
        let action_policy = policy.actions.get(&intent.action_type).ok_or_else(|| {
            PolicyError::ActionNotAllowedForRole(
                intent.action_type.clone(),
                intent.agent_id.clone(),
                intent.tenant_id.clone(),
            )
        })?;

        // Step 7: Determine receipt kind.
        let receipt_kind = action_policy.receipt_kind;

        // Step 8: Human oversight required?
        let needs_oversight = intent.requires_human_oversight
            || role_policy.requires_human_oversight
            || action_policy.human_oversight_threshold_bps.is_some();

        if needs_oversight {
            let human_oversight_receipt_id = Uuid::new_v4();
            let expires_at = intent.timestamp + 3600; // 1 hour default window
            return Ok(InterceptResult::PendingHumanOversight {
                receipt_id: intent.intent_id,
                human_oversight_receipt_id,
                expires_at,
            });
        }

        Ok(InterceptResult::Authorized {
            receipt_id: intent.intent_id,
            receipt_kind,
            merkle_leaf_index: None,
        })
    }

    /// Returns the receipt kind for a given action, or `None` if unknown.
    pub fn receipt_kind_for(
        &self,
        tenant_id: &str,
        action_type: &str,
    ) -> Result<Option<u8>, PolicyError> {
        let policy = self
            .policies
            .get(tenant_id)
            .ok_or_else(|| PolicyError::NoVerifyPolicyFound(tenant_id.to_owned()))?;
        Ok(policy.actions.get(action_type).map(|a| a.receipt_kind))
    }

    /// Returns `true` if the tenant has a loaded policy.
    pub fn has_policy(&self, tenant_id: &str) -> bool {
        self.policies.contains_key(tenant_id)
    }

    /// Returns the number of loaded tenant policies.
    pub fn policy_count(&self) -> usize {
        self.policies.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn sample_policy() -> TenantVerifyPolicy {
        let mut roles = HashMap::new();
        roles.insert(
            "deployer".to_owned(),
            RolePolicy {
                allowed_actions: vec!["trade".to_owned(), "diagnose".to_owned()],
                risk_tiers: vec![
                    RiskTier::Minimal,
                    RiskTier::LimitedArt50,
                    RiskTier::HighRiskAnnexI,
                ],
                requires_human_oversight: false,
            },
        );
        roles.insert(
            "provider".to_owned(),
            RolePolicy {
                allowed_actions: vec!["browse".to_owned(), "click".to_owned()],
                risk_tiers: vec![RiskTier::Minimal, RiskTier::LimitedArt50],
                requires_human_oversight: true,
            },
        );

        let mut actions = HashMap::new();
        actions.insert(
            "trade".to_owned(),
            ActionPolicy {
                receipt_kind: 9,
                requires_tsa: true,
                requires_double_signer: true,
                max_amount_bps: Some(5000),
                human_oversight_threshold_bps: Some(3000),
            },
        );
        actions.insert(
            "diagnose".to_owned(),
            ActionPolicy {
                receipt_kind: 9,
                requires_tsa: false,
                requires_double_signer: false,
                max_amount_bps: None,
                human_oversight_threshold_bps: None,
            },
        );
        actions.insert(
            "browse".to_owned(),
            ActionPolicy {
                receipt_kind: 8,
                requires_tsa: false,
                requires_double_signer: false,
                max_amount_bps: None,
                human_oversight_threshold_bps: None,
            },
        );
        actions.insert(
            "click".to_owned(),
            ActionPolicy {
                receipt_kind: 8,
                requires_tsa: false,
                requires_double_signer: false,
                max_amount_bps: None,
                human_oversight_threshold_bps: None,
            },
        );

        TenantVerifyPolicy {
            version: 1,
            tenant_id: "acme".to_owned(),
            roles,
            actions,
            log_vkey: None,
        }
    }

    fn sample_intent(
        tenant_id: &str,
        agent_id: &str,
        action_type: &str,
        risk_tier: RiskTier,
    ) -> AgentIntent {
        AgentIntent {
            intent_id: Uuid::new_v4(),
            tenant_id: tenant_id.to_owned(),
            agent_id: agent_id.to_owned(),
            action_type: action_type.to_owned(),
            tool_name: "test_tool".to_owned(),
            args: serde_json::json!({}),
            context: serde_json::json!({}),
            timestamp: 1_767_225_600,
            risk_tier,
            requires_human_oversight: false,
        }
    }

    #[test]
    fn authorized_minimal_action_returns_authorized() {
        let engine = TenantPolicyEngine {
            policies: HashMap::from([("acme".to_owned(), sample_policy())]),
        };
        let intent = sample_intent("acme", "deployer", "diagnose", RiskTier::Minimal);
        let result = engine.evaluate(&intent).expect("evaluate");
        match result {
            InterceptResult::Authorized { receipt_kind, .. } => {
                assert_eq!(receipt_kind, 9);
            }
            other => panic!("expected Authorized, got {other:?}"),
        }
    }

    #[test]
    fn prohibited_risk_tier_is_blocked_immediately() {
        let engine = TenantPolicyEngine {
            policies: HashMap::from([("acme".to_owned(), sample_policy())]),
        };
        let intent = sample_intent("acme", "deployer", "trade", RiskTier::Prohibited);
        let result = engine.evaluate(&intent).expect("evaluate");
        match result {
            InterceptResult::Blocked { reason, .. } => {
                assert_eq!(reason, BlockReason::ProhibitedRiskTier);
            }
            other => panic!("expected Blocked, got {other:?}"),
        }
    }

    #[test]
    fn unknown_tenant_is_blocked() {
        let engine = TenantPolicyEngine {
            policies: HashMap::from([("acme".to_owned(), sample_policy())]),
        };
        let intent = sample_intent("unknown", "deployer", "trade", RiskTier::Minimal);
        let err = engine.evaluate(&intent).expect_err("should fail");
        assert!(matches!(err, PolicyError::NoVerifyPolicyFound(_)));
    }

    #[test]
    fn unauthorized_role_is_blocked() {
        let engine = TenantPolicyEngine {
            policies: HashMap::from([("acme".to_owned(), sample_policy())]),
        };
        let intent = sample_intent("acme", "provider", "trade", RiskTier::Minimal);
        let result = engine.evaluate(&intent).expect("evaluate");
        match result {
            InterceptResult::Blocked { reason, .. } => {
                assert_eq!(reason, BlockReason::ActionNotAllowedForRole);
            }
            other => panic!("expected Blocked, got {other:?}"),
        }
    }

    #[test]
    fn human_oversight_returns_pending() {
        let engine = TenantPolicyEngine {
            policies: HashMap::from([("acme".to_owned(), sample_policy())]),
        };
        let mut intent = sample_intent("acme", "provider", "browse", RiskTier::LimitedArt50);
        intent.requires_human_oversight = true;
        let result = engine.evaluate(&intent).expect("evaluate");
        match result {
            InterceptResult::PendingHumanOversight { expires_at, .. } => {
                assert!(expires_at > intent.timestamp);
            }
            other => panic!("expected PendingHumanOversight, got {other:?}"),
        }
    }

    #[test]
    fn action_not_allowed_for_role_is_blocked() {
        let engine = TenantPolicyEngine {
            policies: HashMap::from([("acme".to_owned(), sample_policy())]),
        };
        // provider cannot trade
        let intent = sample_intent("acme", "provider", "trade", RiskTier::Minimal);
        let result = engine.evaluate(&intent).expect("evaluate");
        match result {
            InterceptResult::Blocked { reason, .. } => {
                assert_eq!(reason, BlockReason::ActionNotAllowedForRole);
            }
            other => panic!("expected Blocked, got {other:?}"),
        }
    }

    #[test]
    fn risk_tier_not_permitted_for_role_is_blocked() {
        let engine = TenantPolicyEngine {
            policies: HashMap::from([("acme".to_owned(), sample_policy())]),
        };
        // provider cannot act at HighRiskAnnexI
        let intent = sample_intent("acme", "provider", "browse", RiskTier::HighRiskAnnexI);
        let result = engine.evaluate(&intent).expect("evaluate");
        match result {
            InterceptResult::Blocked { reason, .. } => {
                assert_eq!(reason, BlockReason::ActionNotAllowedForRole);
            }
            other => panic!("expected Blocked, got {other:?}"),
        }
    }

    #[test]
    fn receipt_kind_for_returns_correct_code() {
        let engine = TenantPolicyEngine {
            policies: HashMap::from([("acme".to_owned(), sample_policy())]),
        };
        assert_eq!(
            engine.receipt_kind_for("acme", "trade").expect("ok"),
            Some(9)
        );
        assert_eq!(
            engine.receipt_kind_for("acme", "browse").expect("ok"),
            Some(8)
        );
        assert_eq!(
            engine.receipt_kind_for("acme", "unknown").expect("ok"),
            None
        );
    }

    #[test]
    fn empty_dir_yields_empty_engine() {
        let dir = std::env::temp_dir().join(format!("nexus-policy-empty-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create temp dir");
        let engine = TenantPolicyEngine::load_from_dir(&dir).expect("load");
        assert_eq!(engine.policy_count(), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn default_policy_toml_parses_and_loads_from_dir() {
        let content = default_policy_toml("tenant-a");
        let policy: TenantVerifyPolicy = toml::from_str(&content).expect("parse default policy");
        assert_eq!(policy.tenant_id, "tenant-a");
        assert_eq!(policy.version, 1);
        let owner = policy.roles.get("owner").expect("owner role");
        assert_eq!(
            owner.risk_tiers,
            vec![
                RiskTier::Minimal,
                RiskTier::LimitedArt50,
                RiskTier::HighRiskAnnexI,
                RiskTier::HighRiskAnnexIII,
            ]
        );
        assert!(policy.actions.contains_key("trade"));
        assert!(policy.actions.contains_key("diagnose"));
        assert!(policy.actions.contains_key("browse"));
        assert!(policy.actions.contains_key("click"));
        assert!(policy.log_vkey.is_none());

        // The startup path in bootstrap.rs loads <state_dir>/tenants/*/policy.toml
        // and aborts on a parse error: the generated file must load cleanly.
        let dir = tempfile::tempdir().expect("tempdir");
        let tenant_dir = dir.path().join("tenant-a");
        std::fs::create_dir_all(&tenant_dir).expect("create tenant dir");
        std::fs::write(tenant_dir.join("policy.toml"), &content).expect("write policy");
        let engine = TenantPolicyEngine::load_from_dir(dir.path()).expect("load_from_dir");
        assert_eq!(engine.policy_count(), 1);
        assert!(engine.has_policy("tenant-a"));
        assert_eq!(
            engine.receipt_kind_for("tenant-a", "trade").expect("ok"),
            Some(9)
        );
        assert_eq!(
            serde_json::to_string(&RiskTier::HighRiskAnnexIII).expect("serialize"),
            "\"high_risk_annex_iii\""
        );
    }

    #[test]
    fn invalid_risk_tier_names_fail_closed() {
        let content = default_policy_toml("tenant-a");
        for invalid in ["limited_art_50", "high_risk_annex_i_i_i"] {
            let canonical = if invalid == "limited_art_50" {
                "limited_art50"
            } else {
                "high_risk_annex_iii"
            };
            let broken = content.replace(canonical, invalid);
            assert_ne!(
                broken, content,
                "expected canonical tier {canonical} to be present"
            );
            assert!(
                toml::from_str::<TenantVerifyPolicy>(&broken).is_err(),
                "{invalid} must fail deserialization"
            );
            assert!(
                serde_json::from_str::<RiskTier>(&format!("\"{invalid}\"")).is_err(),
                "{invalid} must fail direct deserialization"
            );
        }
    }
}
