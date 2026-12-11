//! Deterministic, pure ACP permission and elicitation policy engine.
//!
//! Enforces invariants:
//! - C1: The returned `optionId` MUST exist in `options[]`.
//! - C2: Never decide based on `title` or option `name`.
//! - C4: Return `Cancelled` only when the turn is cancelled.
//! - Fail-closed: dependency failures (`B0`, `P0`, `R0`, `S0`, `S1`) yield `Ask`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::receipt::{canonical, sha256_hex};
use crate::spi::{BudgetState, TurnCounters};

/// All canonical `ToolKind` values defined by the ACP specification.
pub const SPEC_TOOL_KINDS: [&str; 10] = [
    "read",
    "edit",
    "delete",
    "move",
    "search",
    "execute",
    "think",
    "fetch",
    "switch_mode",
    "other",
];

/// Launch-time policy profile selected by the composition root (never from agent claims).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PolicyProfile {
    /// Shadow canary mode: forwards all requests untouched (`Ask`) while recording shadow verdicts.
    Observe,
    /// Read/search/think only in roots; all writes and execute commands are denied.
    Observer,
    /// Read/search/think/edit/move in roots allowed; execute/fetch/switch_mode ask.
    #[default]
    Developer,
    /// Read/edit/move in roots and bounded execute allowed.
    Operator,
}

/// Policy decision outcome for an intercepted ACP request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    /// Automatically select an `allow_once` option.
    Allow,
    /// Automatically select a `reject_once` option.
    Deny,
    /// Defer to the human/client UI without auto-selecting an option.
    Ask,
    /// Turn was cancelled; client must respond with `"cancelled"`.
    Cancelled,
}

/// Deterministic verdict produced by [`decide_with_context`], [`decide`], or [`decide_elicitation`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verdict {
    /// Decision outcome.
    pub decision: Decision,
    /// Selected `optionId` from `params["options"]`, when applicable.
    pub option_id: Option<String>,
    /// Stable rule identifier for auditability.
    pub rule_id: &'static str,
}

/// Backward-compatible alias for [`TurnCounters`].
pub type Budget = TurnCounters;

/// Runtime dependency context passed to [`decide_with_context`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecisionContext {
    /// Whether the turn has been cancelled (`$/cancel_request`).
    pub turn_cancelled: bool,
    /// Read-only budget snapshot from [`crate::spi::BudgetView`].
    pub budget_state: BudgetState,
    /// Whether the upstream circuit breaker is open or half-open.
    pub breaker_open: bool,
    /// Whether `PolicySource::snapshot()` succeeded.
    pub policy_available: bool,
}

impl Default for DecisionContext {
    fn default() -> Self {
        Self {
            turn_cancelled: false,
            budget_state: BudgetState::Available {
                ceiling_units: u64::MAX,
                spent_units: 0,
            },
            breaker_open: false,
            policy_available: true,
        }
    }
}

/// Policy configuration for the ACP policy gate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Policy {
    /// Launch-time profile (`observer`, `developer`, `operator`).
    #[serde(default)]
    pub profile: PolicyProfile,
    /// Allowed workspace root paths.
    pub root_set: Vec<String>,
    /// Maximum tool calls allowed per turn before budget denial.
    pub max_tool_calls_per_turn: u32,
    /// Maximum `execute` tool calls allowed per turn before budget denial.
    pub max_execute_per_turn: u32,
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            profile: PolicyProfile::Developer,
            root_set: Vec::new(),
            max_tool_calls_per_turn: 32,
            max_execute_per_turn: 4,
        }
    }
}

impl Policy {
    /// Creates a policy with the given allowed workspace roots and sensible defaults.
    #[must_use]
    pub fn with_roots(roots: Vec<String>) -> Self {
        Self {
            root_set: roots,
            ..Self::default()
        }
    }

    /// Returns `true` if `path` is inside one of `root_set` after lexical normalization.
    #[must_use]
    pub fn in_roots(&self, path: &str) -> bool {
        let norm_path = normalize_path(path);
        self.root_set.iter().any(|root| {
            let norm_root = normalize_path(root);
            let trimmed_root = norm_root.trim_end_matches('/');
            if trimmed_root.is_empty() {
                return false;
            }
            norm_path == trimmed_root || norm_path.starts_with(&format!("{trimmed_root}/"))
        })
    }

    /// Returns `true` if `path` matches a sensitive configuration, hook, or credential path.
    #[must_use]
    pub fn is_sensitive_path(&self, path: &str) -> bool {
        const SENSITIVE_FRAGMENTS: [&str; 6] = [
            "/.git/hooks/",
            "/.ssh/",
            "/settings.json",
            "/mcp.json",
            "/.claude/",
            "/.env",
        ];
        let norm = normalize_path(path).to_ascii_lowercase();
        SENSITIVE_FRAGMENTS.iter().any(|frag| norm.contains(frag))
            || norm.ends_with("/.env")
            || norm == ".env"
    }
}

/// Computes a collision-free verdict cache key binding all contextual axes.
#[must_use]
pub fn verdict_cache_key(
    profile: PolicyProfile,
    policy_hash: &str,
    request_hash: &str,
    counters: &TurnCounters,
    breaker_open: bool,
    turn_epoch: u64,
) -> String {
    let payload = json!({
        "profile": profile,
        "policyHash": policy_hash,
        "requestHash": request_hash,
        "toolCalls": counters.tool_calls,
        "execute": counters.execute,
        "breakerOpen": breaker_open,
        "turnEpoch": turn_epoch,
    });
    sha256_hex(&canonical(&payload))
}

/// Lexically normalizes `/` vs `\` and resolves `.` / `..` segments to prevent traversal.
fn normalize_path(raw: &str) -> String {
    let replaced = raw.replace('\\', "/");
    let mut prefix = String::new();
    let rest = if let Some(stripped) = replaced.strip_prefix('/') {
        prefix.push('/');
        stripped
    } else if replaced.len() >= 2 && replaced.as_bytes()[1] == b':' {
        prefix.push_str(&replaced[..2]);
        if replaced.as_bytes().get(2) == Some(&b'/') {
            prefix.push('/');
            &replaced[3..]
        } else {
            &replaced[2..]
        }
    } else {
        replaced.as_str()
    };

    let mut stack: Vec<&str> = Vec::new();
    for seg in rest.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                stack.pop();
            }
            other => stack.push(other),
        }
    }

    format!("{prefix}{}", stack.join("/"))
}

/// Evaluates an ACP `session/request_permission` payload deterministically with default context.
#[must_use]
pub fn decide(
    params: &Value,
    budget: &TurnCounters,
    turn_cancelled: bool,
    policy: &Policy,
) -> Verdict {
    let ctx = DecisionContext {
        turn_cancelled,
        ..DecisionContext::default()
    };
    decide_with_context(params, budget, &ctx, policy)
}

/// Evaluates an ACP `session/request_permission` payload with full fail-closed dependency context.
#[must_use]
pub fn decide_with_context(
    params: &Value,
    counters: &TurnCounters,
    ctx: &DecisionContext,
    policy: &Policy,
) -> Verdict {
    if ctx.turn_cancelled {
        return Verdict {
            decision: Decision::Cancelled,
            option_id: None,
            rule_id: "C4.turn_cancelled",
        };
    }

    if !ctx.policy_available {
        return Verdict {
            decision: Decision::Ask,
            option_id: None,
            rule_id: "P0.policy_unavailable",
        };
    }

    if ctx.breaker_open {
        return Verdict {
            decision: Decision::Ask,
            option_id: None,
            rule_id: "R0.breaker_open",
        };
    }

    match ctx.budget_state {
        BudgetState::Unavailable => {
            return Verdict {
                decision: Decision::Ask,
                option_id: None,
                rule_id: "B0.budget_unavailable",
            };
        }
        BudgetState::Available {
            ceiling_units,
            spent_units,
        } if spent_units >= ceiling_units => {
            return Verdict {
                decision: Decision::Ask,
                option_id: None,
                rule_id: "B0.budget_ceiling_reached",
            };
        }
        BudgetState::Available { .. } => {}
    }

    let tc = &params["toolCall"];
    let kind = tc["kind"].as_str().unwrap_or("");
    let paths: Vec<&str> = tc["locations"]
        .as_array()
        .map(|arr| arr.iter().filter_map(|loc| loc["path"].as_str()).collect())
        .unwrap_or_default();

    let opts = params["options"].as_array().cloned().unwrap_or_default();
    let pick = |kinds: &[&str]| -> Option<String> {
        for wanted in kinds {
            for opt in &opts {
                if opt["kind"].as_str() == Some(*wanted) {
                    return opt["optionId"].as_str().map(str::to_owned);
                }
            }
        }
        None
    };

    // 1) Per-turn budget checks.
    if counters.tool_calls >= policy.max_tool_calls_per_turn {
        return match pick(&["reject_once"]) {
            Some(opt) => Verdict {
                decision: Decision::Deny,
                option_id: Some(opt),
                rule_id: "B1.budget_tool_calls",
            },
            None => Verdict {
                decision: Decision::Ask,
                option_id: None,
                rule_id: "B1.no_reject_option",
            },
        };
    }

    if kind == "execute" && counters.execute >= policy.max_execute_per_turn {
        return match pick(&["reject_once"]) {
            Some(opt) => Verdict {
                decision: Decision::Deny,
                option_id: Some(opt),
                rule_id: "B2.budget_execute",
            },
            None => Verdict {
                decision: Decision::Ask,
                option_id: None,
                rule_id: "B2.no_reject_option",
            },
        };
    }

    // 2) Sensitive paths always override root allowlists and profiles.
    if paths.iter().any(|p| policy.is_sensitive_path(p)) {
        return match pick(&["reject_once"]) {
            Some(opt) => Verdict {
                decision: Decision::Deny,
                option_id: Some(opt),
                rule_id: "P1.sensitive_path",
            },
            None => Verdict {
                decision: Decision::Ask,
                option_id: None,
                rule_id: "P1.no_reject_option",
            },
        };
    }

    // 3) Exhaustive ToolKind classification (fixes F1: edit/move -> K4.write_in_roots)
    //    modulated by launch-time PolicyProfile.
    match kind {
        "delete" => match pick(&["reject_once"]) {
            Some(opt) => Verdict {
                decision: Decision::Deny,
                option_id: Some(opt),
                rule_id: "K1.deny_kind",
            },
            None => Verdict {
                decision: Decision::Ask,
                option_id: None,
                rule_id: "K1.no_reject_option",
            },
        },
        "edit" | "move" => {
            if policy.profile == PolicyProfile::Observer {
                return match pick(&["reject_once"]) {
                    Some(opt) => Verdict {
                        decision: Decision::Deny,
                        option_id: Some(opt),
                        rule_id: "K5.observer_deny",
                    },
                    None => Verdict {
                        decision: Decision::Ask,
                        option_id: None,
                        rule_id: "K5.no_reject_option",
                    },
                };
            }
            if paths.is_empty() || !paths.iter().all(|p| policy.in_roots(p)) {
                Verdict {
                    decision: Decision::Ask,
                    option_id: None,
                    rule_id: "P2.write_outside_roots",
                }
            } else {
                match pick(&["allow_once"]) {
                    Some(opt) => Verdict {
                        decision: Decision::Allow,
                        option_id: Some(opt),
                        rule_id: "K4.write_in_roots",
                    },
                    None => Verdict {
                        decision: Decision::Ask,
                        option_id: None,
                        rule_id: "K4.no_allow_once_option",
                    },
                }
            }
        }
        "execute" => match policy.profile {
            PolicyProfile::Observer => match pick(&["reject_once"]) {
                Some(opt) => Verdict {
                    decision: Decision::Deny,
                    option_id: Some(opt),
                    rule_id: "K6.observer_deny_execute",
                },
                None => Verdict {
                    decision: Decision::Ask,
                    option_id: None,
                    rule_id: "K6.no_reject_option",
                },
            },
            PolicyProfile::Observe | PolicyProfile::Developer => {
                let has_terminal_content = tc["content"].as_array().is_some_and(|arr| {
                    arr.iter()
                        .any(|item| item["type"].as_str() == Some("terminal"))
                });
                Verdict {
                    decision: Decision::Ask,
                    option_id: None,
                    rule_id: if paths.is_empty() && has_terminal_content {
                        "K2.missing_locations_ask"
                    } else {
                        "K2.ask_kind"
                    },
                }
            }
            PolicyProfile::Operator => match pick(&["allow_once"]) {
                Some(opt) => Verdict {
                    decision: Decision::Allow,
                    option_id: Some(opt),
                    rule_id: "K7.operator_execute_allow",
                },
                None => Verdict {
                    decision: Decision::Ask,
                    option_id: None,
                    rule_id: "K2.ask_kind",
                },
            },
        },
        "fetch" | "switch_mode" | "other" => Verdict {
            decision: Decision::Ask,
            option_id: None,
            rule_id: "K2.ask_kind",
        },
        "read" | "search" | "think" => {
            if !paths.is_empty() && !paths.iter().all(|p| policy.in_roots(p)) {
                Verdict {
                    decision: Decision::Ask,
                    option_id: None,
                    rule_id: "P3.read_outside_roots",
                }
            } else {
                match pick(&["allow_once"]) {
                    Some(opt) => Verdict {
                        decision: Decision::Allow,
                        option_id: Some(opt),
                        rule_id: "K3.allow_kind",
                    },
                    None => Verdict {
                        decision: Decision::Ask,
                        option_id: None,
                        rule_id: "K3.no_allow_once_option",
                    },
                }
            }
        }
        _ => Verdict {
            decision: Decision::Ask,
            option_id: None,
            rule_id: "D1.unknown_kind",
        },
    }
}

/// Evaluates an ACP `elicitation/create` payload deterministically.
#[must_use]
pub fn decide_elicitation(params: &Value, turn_cancelled: bool) -> Verdict {
    if turn_cancelled {
        return Verdict {
            decision: Decision::Cancelled,
            option_id: None,
            rule_id: "C4.turn_cancelled",
        };
    }

    let schema_props = params["requestedSchema"]["properties"].as_object();
    let has_secret_field = schema_props.is_some_and(|props| {
        props.keys().any(|k| {
            let lower = k.to_ascii_lowercase();
            lower.contains("password")
                || lower.contains("secret")
                || lower.contains("private_key")
                || lower.contains("api_key")
        })
    });

    if has_secret_field {
        Verdict {
            decision: Decision::Deny,
            option_id: None,
            rule_id: "E1.elicitation_deny",
        }
    } else {
        Verdict {
            decision: Decision::Ask,
            option_id: None,
            rule_id: "E1.elicitation_ask",
        }
    }
}
