// SPDX-License-Identifier: Apache-2.0
//! Clean-room deterministic HTTP traffic rewrite rule engine.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Target surface modified by a [`RewriteRule`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RewriteTarget {
    Header { name: String },
    Path,
    Body,
}

/// One deterministic literal replacement rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RewriteRule {
    pub id: String,
    pub enabled: bool,
    pub target: RewriteTarget,
    pub find: String,
    pub replace: String,
}

/// Minimal mutable HTTP message snapshot passed through [`RewriteEngine`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrafficMessage {
    pub path: String,
    pub headers: BTreeMap<String, String>,
    pub body: String,
}

/// Deterministic ordered rewrite pipeline.
#[derive(Debug, Clone, Default)]
pub struct RewriteEngine {
    rules: Vec<RewriteRule>,
}

impl RewriteEngine {
    #[must_use]
    pub fn new(rules: Vec<RewriteRule>) -> Self {
        Self { rules }
    }

    /// Apply enabled rules in order, returning the IDs of rules that matched.
    pub fn apply(&self, msg: &mut TrafficMessage) -> Vec<String> {
        let mut applied = Vec::new();
        for rule in &self.rules {
            if !rule.enabled || rule.find.is_empty() {
                continue;
            }
            let changed = match &rule.target {
                RewriteTarget::Path => {
                    if msg.path.contains(&rule.find) {
                        msg.path = msg.path.replace(&rule.find, &rule.replace);
                        true
                    } else {
                        false
                    }
                }
                RewriteTarget::Body => {
                    if msg.body.contains(&rule.find) {
                        msg.body = msg.body.replace(&rule.find, &rule.replace);
                        true
                    } else {
                        false
                    }
                }
                RewriteTarget::Header { name } => {
                    if let Some(val) = msg.headers.get_mut(name) {
                        if val.contains(&rule.find) {
                            *val = val.replace(&rule.find, &rule.replace);
                            true
                        } else {
                            false
                        }
                    } else {
                        false
                    }
                }
            };
            if changed {
                applied.push(rule.id.clone());
            }
        }
        applied
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrite_engine_applies_enabled_rules_and_skips_disabled() {
        let engine = RewriteEngine::new(vec![
            RewriteRule {
                id: "r1".into(),
                enabled: true,
                target: RewriteTarget::Path,
                find: "/v1/".into(),
                replace: "/v2/".into(),
            },
            RewriteRule {
                id: "r2".into(),
                enabled: false,
                target: RewriteTarget::Body,
                find: "secret".into(),
                replace: "[REDACTED]".into(),
            },
            RewriteRule {
                id: "r3".into(),
                enabled: true,
                target: RewriteTarget::Header {
                    name: "Authorization".into(),
                },
                find: "Bearer old".into(),
                replace: "Bearer new".into(),
            },
        ]);
        let mut headers = BTreeMap::new();
        headers.insert("Authorization".into(), "Bearer old".into());
        let mut msg = TrafficMessage {
            path: "/v1/items".into(),
            headers,
            body: "secret payload".into(),
        };
        let applied = engine.apply(&mut msg);
        assert_eq!(applied, vec!["r1", "r3"]);
        assert_eq!(msg.path, "/v2/items");
        assert_eq!(msg.body, "secret payload");
        assert_eq!(msg.headers["Authorization"], "Bearer new");
    }
}
