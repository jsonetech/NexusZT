//! Raw-layer ACP Proxy (`agent-client-protocol` v5).
//!
//! Intercepts `session/request_permission` and `elicitation/create` requests
//! from the successor `Agent`, evaluates them deterministically via [`PolicyGate`],
//! emits Ed25519-signed audit receipts, and either auto-responds (`Allow`/`Deny`/`Cancelled`)
//! or passes through untouched (`Ask` and all other ACP methods).

#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use agent_client_protocol::util::MatchDispatchFrom;
use agent_client_protocol::{
    is_cancel_request_notification, Agent, Conductor, ConnectionTo, Dispatch, HandleDispatchFrom,
    Handled, Proxy, Stdio, UntypedMessage,
};
use nexus_crypto::Ed25519ReceiptSigner;
use serde_json::{json, Value};

use crate::policy::{decide, decide_elicitation, Budget, Decision, Policy, Verdict};
use crate::receipt::{
    build as build_receipt, canonical, sha256_hex, sign_receipt, ReceiptStore, SignedReceipt,
};

/// ACP method name for tool permission requests.
pub const METHOD_REQUEST_PERMISSION: &str = "session/request_permission";
/// ACP method name for elicitation requests.
pub const METHOD_ELICITATION_CREATE: &str = "elicitation/create";

/// Configuration for the ACP Policy Gate Proxy.
#[derive(Debug, Clone, Default)]
pub struct ProxyConfig {
    /// Policy rules enforced on incoming permission/elicitation requests.
    pub policy: Policy,
    /// Optional path to append signed JSONL audit receipts.
    pub receipt_log_path: Option<PathBuf>,
}

/// Stateful ACP policy gate handler.
pub struct PolicyGate {
    /// Active policy rules.
    pub policy: Policy,
    /// Canonical SHA-256 hex digest of the serialized policy.
    pub policy_hash: String,
    /// Ed25519 receipt signer.
    pub signer: Ed25519ReceiptSigner,
    /// Optional append-only receipt store.
    pub store: Option<ReceiptStore>,
    /// Per-turn budget state.
    pub budget: Arc<Mutex<Budget>>,
    /// Whether the current turn has received a `$/cancel_request`.
    pub turn_cancelled: Arc<Mutex<bool>>,
}

impl PolicyGate {
    /// Constructs a new [`PolicyGate`] from `config` and `signer`.
    #[must_use]
    pub fn new(config: ProxyConfig, signer: Ed25519ReceiptSigner) -> Self {
        let policy_val = serde_json::to_value(&config.policy).unwrap_or_default();
        let policy_hash = sha256_hex(&canonical(&policy_val));
        let store = config.receipt_log_path.map(ReceiptStore::new);
        Self {
            policy: config.policy,
            policy_hash,
            signer,
            store,
            budget: Arc::new(Mutex::new(Budget::default())),
            turn_cancelled: Arc::new(Mutex::new(false)),
        }
    }

    /// Evaluates an intercepted ACP request, updates budget counters, and signs/persists a receipt.
    #[must_use]
    pub fn evaluate_and_record(
        &self,
        method: &str,
        params: &Value,
        ts: &str,
    ) -> (Verdict, SignedReceipt) {
        let cancelled = self
            .turn_cancelled
            .lock()
            .map(|guard| *guard)
            .unwrap_or(false);

        let mut budget_guard = self
            .budget
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        let verdict = if method == METHOD_ELICITATION_CREATE {
            decide_elicitation(params, cancelled)
        } else {
            decide(params, &budget_guard, cancelled, &self.policy)
        };

        let receipt_payload = build_receipt(params, &verdict, &self.policy_hash, &budget_guard, ts);
        let signed = sign_receipt(&self.signer, receipt_payload);

        if method == METHOD_REQUEST_PERMISSION && verdict.decision != Decision::Cancelled {
            budget_guard.tool_calls = budget_guard.tool_calls.saturating_add(1);
            if params["toolCall"]["kind"].as_str() == Some("execute") {
                budget_guard.execute = budget_guard.execute.saturating_add(1);
            }
        }

        if let Some(store) = &self.store {
            if let Err(err) = store.append(&signed) {
                tracing::warn!(error = %err, "failed to persist ACP signed receipt");
            }
        }

        (verdict, signed)
    }

    /// Resets per-turn budget and cancellation state (e.g., on a new `session/prompt`).
    pub fn reset_turn(&self) {
        if let Ok(mut b) = self.budget.lock() {
            *b = Budget::default();
        }
        if let Ok(mut c) = self.turn_cancelled.lock() {
            *c = false;
        }
    }
}

/// Forwards an unhandled dispatch to the successor agent without modifying its payload.
///
/// Isolated in a single helper to keep `agent-client-protocol` v5 forwarding
/// semantics explicit and easy to maintain.
///
/// # Errors
///
/// Returns [`agent_client_protocol::Error`] if forwarding to the successor fails.
pub async fn forward_to_successor(
    cx: &ConnectionTo<Conductor>,
    message: Dispatch,
) -> Result<(), agent_client_protocol::Error> {
    cx.send_proxied_message_to(Agent, message)
}

impl HandleDispatchFrom<Conductor> for PolicyGate {
    async fn handle_dispatch_from(
        &mut self,
        message: Dispatch,
        cx: ConnectionTo<Conductor>,
    ) -> Result<Handled<Dispatch>, agent_client_protocol::Error> {
        if let Dispatch::Notification(ref notif) = message {
            if is_cancel_request_notification(notif) {
                if let Ok(mut cancelled) = self.turn_cancelled.lock() {
                    *cancelled = true;
                }
                // Let Proxy.v1() handle hop-local cancellation semantics.
                return Ok(Handled::No {
                    message,
                    retry: false,
                });
            }
        }

        if let Dispatch::Request(ref req, _) = message {
            if req.method() == "session/prompt" {
                self.reset_turn();
            }
        }

        MatchDispatchFrom::new(message, &cx)
            .if_request_from(Agent, async |req: UntypedMessage, responder| {
                let method = req.method();
                if method != METHOD_REQUEST_PERMISSION && method != METHOD_ELICITATION_CREATE {
                    return Ok(Handled::No {
                        message: (req, responder),
                        retry: false,
                    });
                }

                let ts = now_unix_secs_string();
                let (verdict, _signed) = self.evaluate_and_record(method, req.params(), &ts);

                match verdict.decision {
                    Decision::Allow | Decision::Deny => {
                        if let Some(option_id) = verdict.option_id {
                            let response = json!({
                                "outcome": {
                                    "outcome": "selected",
                                    "optionId": option_id,
                                }
                            });
                            responder.respond(response)?;
                            return Ok(Handled::Yes);
                        }
                        Ok(Handled::No {
                            message: (req, responder),
                            retry: false,
                        })
                    }
                    Decision::Cancelled => {
                        let response = json!({
                            "outcome": {
                                "outcome": "cancelled"
                            }
                        });
                        responder.respond(response)?;
                        Ok(Handled::Yes)
                    }
                    Decision::Ask => Ok(Handled::No {
                        message: (req, responder),
                        retry: false,
                    }),
                }
            })
            .await
            .done()
    }

    fn describe_chain(&self) -> impl std::fmt::Debug {
        "nexus-acp/policy-gate"
    }
}

fn now_unix_secs_string() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    secs.to_string()
}

/// Runs the ACP Policy Gate Proxy over stdio until the connection closes.
///
/// # Errors
///
/// Returns an error if the stdio transport or ACP runtime fails.
pub async fn run_stdio_proxy(
    config: ProxyConfig,
    signer: Ed25519ReceiptSigner,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let gate = PolicyGate::new(config, signer);
    Proxy
        .v1()
        .with_handler(gate)
        .connect_to(Stdio::new())
        .await?;
    Ok(())
}
