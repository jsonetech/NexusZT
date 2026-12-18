// SPDX-License-Identifier: Apache-2.0
//! Deterministic, pure ACP permission and elicitation policy engine.
//!
//! Enforces invariants:
//! - C1: The returned `optionId` MUST exist in `options[]`.
//! - C2: Never decide based on `title` or option `name`.
//! - C4: Return `Cancelled` only when the turn is cancelled.
//! - Fail-closed: dependency failures (`B0`, `P0`, `R0`, `S0`, `S1`) yield `Ask`.
//! - A call is only ever auto-allowed for files it names: a read or search that does not
//!   say what it touches (`P4`) is asked about, because neither the roots nor the sensitive
//!   paths can be applied to it.
//!
//! The engine decides on what the agent *reports* (`kind`, `locations`) and never touches the
//! file system. Two things follow that the composition root has to cover: symbolic links
//! (see [`crate::guard_links`]) and an agent that reports a different `kind` or path than the
//! one it then uses, which no permission policy can see; a sandbox is the answer to that one.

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
    ///
    /// Lexical means no file system access, so a symbolic link inside a root that points
    /// elsewhere is not seen here; [`crate::guard_links`] covers that where the engine is used.
    #[must_use]
    pub fn in_roots(&self, path: &str) -> bool {
        !self.below_roots(path).is_empty()
    }

    /// For each root that lexically contains `path`: the normalized root and the part of the
    /// path below it (empty when the path is the root itself).
    pub(crate) fn below_roots(&self, path: &str) -> Vec<(String, String)> {
        let norm_path = normalize_path(path);
        self.root_set
            .iter()
            .filter_map(|root| {
                let norm_root = normalize_path(root);
                let trimmed_root = norm_root.trim_end_matches('/');
                if trimmed_root.is_empty() {
                    return None;
                }
                if norm_path == trimmed_root {
                    return Some((trimmed_root.to_owned(), String::new()));
                }
                norm_path
                    .strip_prefix(&format!("{trimmed_root}/"))
                    .map(|rest| (trimmed_root.to_owned(), rest.to_owned()))
            })
            .collect()
    }

    /// Returns `true` if `path` names credentials, key material, or a file that makes this
    /// machine run commands without anyone reviewing them. Such a path is refused even inside
    /// a root, and whatever the profile.
    ///
    /// Matching is on whole path segments, case-insensitive, after `.` / `..` are resolved:
    /// * directories `.ssh`, `.aws`, `.gnupg`, `.kube`, `.azure`, `.claude`, `.husky`,
    ///   `.config/gcloud`, `.config/gh`, and in a `.git` directory `hooks`, `config` and
    ///   `config.worktree`;
    /// * files `.npmrc`, `.yarnrc(.yml)`, `.pypirc`, `.netrc`, `_netrc`, `.pgpass`, `.htpasswd`,
    ///   `.git-credentials`, `.gitconfig`, `.dockercfg`, `.docker/config.json`, `.mcp.json`,
    ///   `credentials(.json)`, `secrets.(json|yml|yaml)` and the SSH key names `id_*`;
    /// * names starting with `.env`, `settings.json` or `mcp.json`;
    /// * key files by extension: `pem`, `key`, `p12`, `pfx`, `jks`, `keystore`, `kdbx`, `ppk`.
    ///
    /// Windows opens `name.`, `name ` and `name::$DATA` as `name`, so those suffixes are
    /// ignored. Not covered: CI workflows, shell start-up files, and anything the list does not
    /// name; a path that is not sensitive here is still held to the roots.
    #[must_use]
    pub fn is_sensitive_path(&self, path: &str) -> bool {
        segments_are_sensitive(&sensitive_segments(path))
    }
}

/// Directory names that hold credentials, or configuration that runs commands.
const SENSITIVE_DIRS: [&str; 7] = [
    ".ssh", ".aws", ".gnupg", ".kube", ".azure", ".claude", ".husky",
];

/// File names that hold credentials, or configuration that runs commands (the last segment only).
const SENSITIVE_NAMES: [&str; 21] = [
    ".npmrc",
    ".yarnrc",
    ".yarnrc.yml",
    ".pypirc",
    ".netrc",
    "_netrc",
    ".pgpass",
    ".htpasswd",
    ".git-credentials",
    ".gitconfig",
    ".dockercfg",
    ".mcp.json",
    "credentials",
    "credentials.json",
    "secrets.json",
    "secrets.yml",
    "secrets.yaml",
    "id_rsa",
    "id_dsa",
    "id_ecdsa",
    "id_ed25519",
];

/// A name that starts like this is sensitive (`.env.local`, `settings.json5`, ...).
const SENSITIVE_PREFIXES: [&str; 3] = [".env", "settings.json", "mcp.json"];

/// A directory followed directly by a name.
const SENSITIVE_PAIRS: [[&str; 2]; 3] = [
    [".docker", "config.json"],
    [".config", "gcloud"],
    [".config", "gh"],
];

/// Extensions of private key and keystore files.
const SENSITIVE_EXTENSIONS: [&str; 8] =
    ["pem", "key", "p12", "pfx", "jks", "keystore", "kdbx", "ppk"];

/// The path as lowercase segments with `.` / `..` resolved, and with what Windows ignores when it
/// opens a file removed: a stream (`name:stream`) and trailing dots and spaces.
fn sensitive_segments(path: &str) -> Vec<String> {
    normalize_path(path)
        .to_ascii_lowercase()
        .split('/')
        .map(|seg| {
            let name = seg.split(':').next().unwrap_or(seg);
            name.trim_end_matches(['.', ' ']).to_owned()
        })
        .filter(|seg| !seg.is_empty())
        .collect()
}

fn segments_are_sensitive(segs: &[String]) -> bool {
    for (i, seg) in segs.iter().enumerate() {
        let seg = seg.as_str();
        // A file name counts only as the last segment: `src/credentials/mod.rs` is code.
        let is_last = i + 1 == segs.len();
        if SENSITIVE_DIRS.contains(&seg)
            || (is_last && SENSITIVE_NAMES.contains(&seg))
            || SENSITIVE_PREFIXES.iter().any(|p| seg.starts_with(p))
        {
            return true;
        }
        if seg == ".git" {
            let inside = &segs[i + 1..];
            if inside.iter().any(|s| s == "hooks")
                || inside
                    .last()
                    .is_some_and(|s| s == "config" || s == "config.worktree")
            {
                return true;
            }
        }
        if let Some(next) = segs.get(i + 1) {
            if SENSITIVE_PAIRS.iter().any(|[a, b]| seg == *a && next == b) {
                return true;
            }
        }
    }
    segs.last()
        .and_then(|name| name.rsplit_once('.'))
        .is_some_and(|(_, ext)| SENSITIVE_EXTENSIONS.contains(&ext))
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

/// The files a tool call says it touches.
struct Locations<'a> {
    /// Every `locations[].path` that is a string.
    paths: Vec<&'a str>,
    /// `locations` is missing, is not a list, or has an entry without a string `path`: part of
    /// what the call touches is not known.
    incomplete: bool,
}

fn locations_of(tool_call: &Value) -> Locations<'_> {
    match tool_call["locations"].as_array() {
        None => Locations {
            paths: Vec::new(),
            incomplete: true,
        },
        Some(entries) => {
            let paths: Vec<&str> = entries
                .iter()
                .filter_map(|loc| loc["path"].as_str())
                .collect();
            Locations {
                incomplete: paths.len() != entries.len(),
                paths,
            }
        }
    }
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
    let Locations { paths, incomplete } = locations_of(tc);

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
            if paths.is_empty() || incomplete || !paths.iter().all(|p| policy.in_roots(p)) {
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
            if kind != "think" && (paths.is_empty() || incomplete) {
                // Without the files there is nothing to hold to the roots or to check against
                // the sensitive paths: the agent would only have to leave `locations` out.
                // Thinking touches no file.
                Verdict {
                    decision: Decision::Ask,
                    option_id: None,
                    rule_id: "P4.locations_missing",
                }
            } else if !paths.is_empty() && !paths.iter().all(|p| policy.in_roots(p)) {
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

    let has_secret_field = params["requestedSchema"]["properties"]
        .as_object()
        .is_some_and(|props| asks_for_secret(props, 0));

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

/// Words that make a form field a request for a credential, matched against the field name with
/// everything but letters and digits removed and lowercased (so `apiKey`, `api-key` and
/// `API_KEY` are one word). A name that merely ends in `token` counts too (`accessToken`), but
/// `max_tokens` does not.
const SECRET_FIELD_WORDS: [&str; 13] = [
    "password",
    "passwd",
    "passphrase",
    "passcode",
    "secret",
    "privatekey",
    "apikey",
    "accesskey",
    "sshkey",
    "signingkey",
    "credential",
    "authorization",
    "bearer",
];

/// A form nests at most this deep before it is refused outright.
const MAX_SCHEMA_DEPTH: u8 = 8;

/// Whether any field asks for a credential: by name, or by what the schema itself says
/// (`format: "password"`, `writeOnly: true`). The titles and descriptions an agent wrote are
/// not read: like a tool call's title, they are the agent's own words (C2).
///
/// A form is a flat list of fields. One that nests deeper than [`MAX_SCHEMA_DEPTH`] is not read
/// to the bottom and is not given the benefit of the doubt either: it counts as asking.
fn asks_for_secret(props: &serde_json::Map<String, Value>, depth: u8) -> bool {
    props.iter().any(|(name, schema)| {
        let by_schema = schema["format"]
            .as_str()
            .is_some_and(|f| f.eq_ignore_ascii_case("password"))
            || schema["writeOnly"].as_bool() == Some(true);
        let squashed: String = name
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .map(|c| c.to_ascii_lowercase())
            .collect();
        let by_name =
            squashed.ends_with("token") || SECRET_FIELD_WORDS.iter().any(|w| squashed.contains(w));
        by_schema
            || by_name
            || match schema["properties"].as_object() {
                None => false,
                Some(inner) => depth >= MAX_SCHEMA_DEPTH || asks_for_secret(inner, depth + 1),
            }
    })
}
