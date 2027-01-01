// SPDX-License-Identifier: Apache-2.0
//! Clean-room pure-Rust loop-hygiene guard family inspired by
//! `deepseek-ai/deepseek-harness` (`packages/guard`, MIT):
//! - [`RepeatToolGuard`]: advisory detector for repeated identical tool calls.
//! - [`TimeoutPolicy`]: per-tool-call deadline clamping and timeout evaluation.

use std::fmt::Write as _;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Configuration for [`RepeatToolGuard`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepeatToolConfig {
    /// Emit a reminder once the same call repeats this many times in a row.
    pub threshold: usize,
    /// Optional hard stop count after which the guard escalates to `Stop`.
    pub escalate_at: Option<usize>,
}

impl Default for RepeatToolConfig {
    fn default() -> Self {
        Self {
            threshold: 3,
            escalate_at: Some(6),
        }
    }
}

/// Outcome returned when a tool call is inspected by [`RepeatToolGuard`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum RepeatOutcome {
    Allow,
    Remind { count: usize, message: String },
    Escalate { count: usize, message: String },
}

/// Tracks consecutive identical `(tool_name, args_sha256)` invocations.
#[derive(Debug, Clone)]
pub struct RepeatToolGuard {
    config: RepeatToolConfig,
    last_signature: Option<String>,
    streak: usize,
}

fn call_signature(tool_name: &str, canonical_args: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(tool_name.as_bytes());
    hasher.update(b"\0");
    hasher.update(canonical_args.as_bytes());
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for b in digest {
        let _ = write!(hex, "{b:02x}");
    }
    hex
}

impl RepeatToolGuard {
    pub fn new(config: RepeatToolConfig) -> Self {
        Self {
            config,
            last_signature: None,
            streak: 0,
        }
    }

    pub fn config(&self) -> RepeatToolConfig {
        self.config
    }

    pub fn observe(&mut self, tool_name: &str, canonical_args: &str) -> RepeatOutcome {
        let sig = call_signature(tool_name, canonical_args);
        if self.last_signature.as_deref() == Some(sig.as_str()) {
            self.streak = self.streak.saturating_add(1);
        } else {
            self.last_signature = Some(sig);
            self.streak = 1;
        }
        if let Some(limit) = self.config.escalate_at {
            if limit > 0 && self.streak >= limit {
                return RepeatOutcome::Escalate {
                    count: self.streak,
                    message: format!(
                        "tool '{tool_name}' repeated {} times with identical arguments; stop retrying and change approach or finish",
                        self.streak
                    ),
                };
            }
        }
        if self.config.threshold > 0 && self.streak >= self.config.threshold {
            return RepeatOutcome::Remind {
                count: self.streak,
                message: format!(
                    "tool '{tool_name}' has been called {} times in a row with identical arguments; consider a different approach",
                    self.streak
                ),
            };
        }
        RepeatOutcome::Allow
    }

    pub fn reset(&mut self) {
        self.last_signature = None;
        self.streak = 0;
    }

    pub fn streak(&self) -> usize {
        self.streak
    }
}

/// Per-tool-call timeout policy enforced before and during execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeoutPolicy {
    pub default_timeout_ms: u64,
    pub max_timeout_ms: u64,
}

impl Default for TimeoutPolicy {
    fn default() -> Self {
        Self {
            default_timeout_ms: 30_000,
            max_timeout_ms: 300_000,
        }
    }
}

/// Result of resolving or checking a tool call deadline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum TimeoutDecision {
    WithinLimit { effective_ms: u64 },
    Clamped { requested_ms: u64, effective_ms: u64 },
    TimedOut { limit_ms: u64, elapsed_ms: u64, message: String },
}

impl TimeoutPolicy {
    pub fn resolve(&self, declared_timeout_ms: Option<u64>) -> TimeoutDecision {
        let req = declared_timeout_ms.unwrap_or(self.default_timeout_ms);
        if req == 0 {
            return TimeoutDecision::Clamped {
                requested_ms: 0,
                effective_ms: self.default_timeout_ms.min(self.max_timeout_ms),
            };
        }
        if req > self.max_timeout_ms {
            TimeoutDecision::Clamped {
                requested_ms: req,
                effective_ms: self.max_timeout_ms,
            }
        } else {
            TimeoutDecision::WithinLimit { effective_ms: req }
        }
    }

    pub fn check_elapsed(&self, tool_name: &str, limit_ms: u64, elapsed_ms: u64) -> TimeoutDecision {
        let cap = limit_ms.min(self.max_timeout_ms);
        if elapsed_ms >= cap {
            TimeoutDecision::TimedOut {
                limit_ms: cap,
                elapsed_ms,
                message: format!(
                    "tool '{tool_name}' timed out after {elapsed_ms}ms (limit {cap}ms)"
                ),
            }
        } else {
            TimeoutDecision::WithinLimit { effective_ms: cap }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeat_tool_guard_reminds_escalates_and_resets_on_change() {
        let mut guard = RepeatToolGuard::new(RepeatToolConfig {
            threshold: 2,
            escalate_at: Some(4),
        });
        assert_eq!(guard.observe("read_file", r#"{"p":"a"}"#), RepeatOutcome::Allow);
        assert!(matches!(
            guard.observe("read_file", r#"{"p":"a"}"#),
            RepeatOutcome::Remind { count: 2, .. }
        ));
        assert!(matches!(
            guard.observe("read_file", r#"{"p":"a"}"#),
            RepeatOutcome::Remind { count: 3, .. }
        ));
        assert!(matches!(
            guard.observe("read_file", r#"{"p":"a"}"#),
            RepeatOutcome::Escalate { count: 4, .. }
        ));
        assert_eq!(guard.observe("read_file", r#"{"p":"b"}"#), RepeatOutcome::Allow);
        assert_eq!(guard.streak(), 1);
    }

    #[test]
    fn timeout_policy_clamps_and_reports_timeout() {
        let policy = TimeoutPolicy {
            default_timeout_ms: 10_000,
            max_timeout_ms: 60_000,
        };
        assert_eq!(
            policy.resolve(Some(5_000)),
            TimeoutDecision::WithinLimit { effective_ms: 5_000 }
        );
        assert_eq!(
            policy.resolve(Some(120_000)),
            TimeoutDecision::Clamped {
                requested_ms: 120_000,
                effective_ms: 60_000,
            }
        );
        assert!(matches!(
            policy.check_elapsed("shell", 10_000, 10_500),
            TimeoutDecision::TimedOut { limit_ms: 10_000, elapsed_ms: 10_500, .. }
        ));
    }
}
