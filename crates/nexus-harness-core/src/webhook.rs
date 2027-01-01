// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/webhook.md`, MIT).
//!
//! Fire-and-forget webhook rule runtime. Keeps no delivery queue, retry table,
//! deduplication store, or completion state. Every delivery is validated and
//! snapshotted before dispatching to matching rules with per-rule error
//! containment.

use std::collections::BTreeMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

/// Maximum JavaScript safe integer (`2^53 - 1`), enforced on `received_at`.
pub const MAX_SAFE_INTEGER: u64 = (1u64 << 53) - 1;

/// Authenticated external delivery handed to [`WebhookRuntime::dispatch`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VerifiedWebhookDelivery {
    pub kind: String,
    pub source: String,
    pub delivery_id: String,
    pub event: Value,
    pub received_at: u64,
}

impl VerifiedWebhookDelivery {
    /// Validates required fields and safe-integer timestamp semantics.
    pub fn validate(&self) -> Result<(), WebhookError> {
        if self.kind.trim().is_empty() {
            return Err(WebhookError::MalformedDelivery("kind must be non-empty".into()));
        }
        if self.source.trim().is_empty() {
            return Err(WebhookError::MalformedDelivery("source must be non-empty".into()));
        }
        if self.delivery_id.trim().is_empty() {
            return Err(WebhookError::MalformedDelivery(
                "delivery_id must be non-empty".into(),
            ));
        }
        if self.received_at > MAX_SAFE_INTEGER {
            return Err(WebhookError::MalformedDelivery(
                "received_at exceeds MAX_SAFE_INTEGER".into(),
            ));
        }
        if self.event.is_null() {
            return Err(WebhookError::MalformedDelivery("event must not be null".into()));
        }
        Ok(())
    }
}

/// Optional explicit provider/model override on a [`WebhookSessionRequest`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebhookModelSelection {
    pub provider: String,
    pub model: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_output_tokens: Option<u32>,
}

/// Session creation request returned by a webhook rule callback.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebhookSessionRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workspace_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workspace_path: Option<String>,
    pub title: String,
    pub prompt: String,
    pub agent_preset: String,
    pub permission_preset: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<WebhookModelSelection>,
}

impl WebhookSessionRequest {
    /// Enforces exact XOR workspace addressing plus required preset/prompt fields.
    pub fn validate(&self) -> Result<(), WebhookError> {
        let has_id = self
            .workspace_id
            .as_deref()
            .is_some_and(|v| !v.trim().is_empty());
        let has_path = self
            .workspace_path
            .as_deref()
            .is_some_and(|v| !v.trim().is_empty());
        match (has_id, has_path) {
            (true, false) => {}
            (false, true) => {
                let raw = self.workspace_path.as_deref().unwrap_or_default().trim();
                let is_unix_abs = raw.starts_with('/');
                let is_path_abs = Path::new(raw).is_absolute();
                if !is_unix_abs && !is_path_abs {
                    return Err(WebhookError::InvalidSessionRequest(
                        "workspace_path must be absolute".into(),
                    ));
                }
            }
            _ => {
                return Err(WebhookError::InvalidSessionRequest(
                    "exactly one of workspace_id or workspace_path is required".into(),
                ));
            }
        }
        if self.title.trim().is_empty() {
            return Err(WebhookError::InvalidSessionRequest(
                "title must be non-empty".into(),
            ));
        }
        if self.prompt.trim().is_empty() {
            return Err(WebhookError::InvalidSessionRequest(
                "prompt must be non-empty".into(),
            ));
        }
        if self.agent_preset.trim().is_empty() {
            return Err(WebhookError::InvalidSessionRequest(
                "agent_preset must be non-empty".into(),
            ));
        }
        if self.permission_preset.trim().is_empty() {
            return Err(WebhookError::InvalidSessionRequest(
                "permission_preset must be non-empty".into(),
            ));
        }
        if let Some(model) = &self.model {
            if model.provider.trim().is_empty() || model.model.trim().is_empty() {
                return Err(WebhookError::InvalidSessionRequest(
                    "model selection requires non-empty provider and model".into(),
                ));
            }
        }
        Ok(())
    }
}

/// Errors returned by webhook validation or registration.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum WebhookError {
    #[error("malformed webhook delivery: {0}")]
    MalformedDelivery(String),
    #[error("invalid webhook session request: {0}")]
    InvalidSessionRequest(String),
    #[error("duplicate webhook rule id: {0}")]
    DuplicateRule(String),
    #[error("webhook runtime is closing")]
    Closing,
}

/// Per-rule outcome from one fire-and-forget dispatch sweep.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebhookDispatchOutcome {
    pub rule_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_request: Option<WebhookSessionRequest>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Programmatic rule callback type.
pub type WebhookRuleFn =
    Arc<dyn Fn(&VerifiedWebhookDelivery) -> Result<Option<WebhookSessionRequest>, String> + Send + Sync>;

struct RegisteredRule {
    kind: String,
    run: WebhookRuleFn,
}

/// Fire-and-forget webhook rule registry and dispatcher.
///
/// Intentionally stores no delivery history, retry queue, or deduplication map.
#[derive(Default)]
pub struct WebhookRuntime {
    rules: BTreeMap<String, RegisteredRule>,
    closing: bool,
}

impl WebhookRuntime {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a unique rule for a provider `kind`.
    pub fn register(
        &mut self,
        id: impl Into<String>,
        kind: impl Into<String>,
        run: WebhookRuleFn,
    ) -> Result<(), WebhookError> {
        if self.closing {
            return Err(WebhookError::Closing);
        }
        let id = id.into();
        let kind = kind.into();
        if id.trim().is_empty() || kind.trim().is_empty() {
            return Err(WebhookError::MalformedDelivery(
                "rule id and kind must be non-empty".into(),
            ));
        }
        if self.rules.contains_key(&id) {
            return Err(WebhookError::DuplicateRule(id));
        }
        self.rules.insert(id, RegisteredRule { kind, run });
        Ok(())
    }

    /// Removes a rule before teardown completes so no subsequent delivery can enter it.
    pub fn unregister(&mut self, id: &str) -> bool {
        self.rules.remove(id).is_some()
    }

    /// Marks the runtime closing and removes all registered rules.
    pub fn close(&mut self) {
        self.closing = true;
        self.rules.clear();
    }

    /// Snapshots matching rules and dispatches with per-rule error and panic containment.
    pub fn dispatch(
        &self,
        delivery: &VerifiedWebhookDelivery,
    ) -> Result<Vec<WebhookDispatchOutcome>, WebhookError> {
        if self.closing {
            return Err(WebhookError::Closing);
        }
        delivery.validate()?;
        let snapshot = delivery.clone();
        let matching: Vec<(String, WebhookRuleFn)> = self
            .rules
            .iter()
            .filter(|(_, r)| r.kind == snapshot.kind)
            .map(|(id, r)| (id.clone(), Arc::clone(&r.run)))
            .collect();

        let mut outcomes = Vec::with_capacity(matching.len());
        for (rule_id, run) in matching {
            let result = catch_unwind(AssertUnwindSafe(|| run(&snapshot)));
            match result {
                Ok(Ok(Some(req))) => match req.validate() {
                    Ok(()) => outcomes.push(WebhookDispatchOutcome {
                        rule_id,
                        session_request: Some(req),
                        error: None,
                    }),
                    Err(err) => outcomes.push(WebhookDispatchOutcome {
                        rule_id,
                        session_request: None,
                        error: Some(err.to_string()),
                    }),
                },
                Ok(Ok(None)) => outcomes.push(WebhookDispatchOutcome {
                    rule_id,
                    session_request: None,
                    error: None,
                }),
                Ok(Err(err)) => outcomes.push(WebhookDispatchOutcome {
                    rule_id,
                    session_request: None,
                    error: Some(err),
                }),
                Err(_) => outcomes.push(WebhookDispatchOutcome {
                    rule_id,
                    session_request: None,
                    error: Some("webhook rule panicked".into()),
                }),
            }
        }
        Ok(outcomes)
    }

    #[must_use]
    pub fn rule_count(&self) -> usize {
        self.rules.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample_delivery() -> VerifiedWebhookDelivery {
        VerifiedWebhookDelivery {
            kind: "github".into(),
            source: "org/repo".into(),
            delivery_id: "dlv-1".into(),
            event: json!({"action": "opened", "number": 42}),
            received_at: 1_700_000_000_000,
        }
    }

    #[test]
    fn session_request_enforces_workspace_xor_and_absolute_path() {
        let both = WebhookSessionRequest {
            workspace_id: Some("ws-1".into()),
            workspace_path: Some("/repo".into()),
            title: "PR".into(),
            prompt: "Review".into(),
            agent_preset: "default".into(),
            permission_preset: "workspace-write".into(),
            model: None,
        };
        assert!(matches!(both.validate(), Err(WebhookError::InvalidSessionRequest(_))));

        let rel = WebhookSessionRequest {
            workspace_id: None,
            workspace_path: Some("relative/path".into()),
            ..both.clone()
        };
        assert!(matches!(rel.validate(), Err(WebhookError::InvalidSessionRequest(_))));

        let ok = WebhookSessionRequest {
            workspace_id: None,
            workspace_path: Some("/repo/project".into()),
            ..both
        };
        assert!(ok.validate().is_ok());
    }

    #[test]
    fn dispatch_contains_rule_errors_and_panics_and_unregisters_cleanly() {
        let mut rt = WebhookRuntime::new();
        rt.register(
            "r-fail",
            "github",
            Arc::new(|_| Err("boom".into())),
        )
        .unwrap();
        rt.register(
            "r-panic",
            "github",
            Arc::new(|_| panic!("unexpected")),
        )
        .unwrap();
        rt.register(
            "r-ok",
            "github",
            Arc::new(|d| {
                Ok(Some(WebhookSessionRequest {
                    workspace_id: Some("ws-main".into()),
                    workspace_path: None,
                    title: format!("Review {}", d.delivery_id),
                    prompt: "Audit diff".into(),
                    agent_preset: "security".into(),
                    permission_preset: "workspace-write".into(),
                    model: None,
                }))
            }),
        )
        .unwrap();

        let outcomes = rt.dispatch(&sample_delivery()).unwrap();
        assert_eq!(outcomes.len(), 3);
        let ok = outcomes.iter().find(|o| o.rule_id == "r-ok").unwrap();
        assert!(ok.session_request.is_some());
        assert!(ok.error.is_none());
        let fail = outcomes.iter().find(|o| o.rule_id == "r-fail").unwrap();
        assert_eq!(fail.error.as_deref(), Some("boom"));
        let pan = outcomes.iter().find(|o| o.rule_id == "r-panic").unwrap();
        assert_eq!(pan.error.as_deref(), Some("webhook rule panicked"));

        assert!(rt.unregister("r-fail"));
        assert_eq!(rt.rule_count(), 2);
        rt.close();
        assert_eq!(rt.dispatch(&sample_delivery()), Err(WebhookError::Closing));
    }
}
