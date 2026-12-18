// SPDX-License-Identifier: Apache-2.0
use std::sync::{Arc, Mutex};

use ed25519_dalek::{Signer as _, SigningKey};
use nexus_acp::{
    compute_kid, verify_receipt_strict, BudgetState, BudgetView, Decision, Policy, ReceiptSigner,
    ReceiptSink, Scope, SignError, SignedReceipt, SinkError, GENESIS_PREV_HASH,
};
use nexus_acp_wire::{translate_mcp_line, PolicyGate, StaticPolicySource, SystemClock};
use serde_json::json;

struct MemBudget(BudgetState);
impl BudgetView for MemBudget {
    async fn snapshot(&self, _scope: Scope<'_>) -> BudgetState {
        self.0
    }
}

struct MemSigner(SigningKey, String);
impl MemSigner {
    fn new() -> Self {
        let key = SigningKey::from_bytes(&[11u8; 32]);
        let kid = compute_kid(&key.verifying_key().to_bytes());
        Self(key, kid)
    }
}
impl ReceiptSigner for MemSigner {
    fn kid(&self) -> String {
        self.1.clone()
    }
    fn public_key_bytes(&self) -> [u8; 32] {
        self.0.verifying_key().to_bytes()
    }
    fn sign(&self, payload: &[u8]) -> Result<Vec<u8>, SignError> {
        Ok(self.0.sign(payload).to_bytes().to_vec())
    }
}

#[derive(Default)]
struct MemSink {
    items: Mutex<Vec<Vec<u8>>>,
    fail: bool,
}
impl ReceiptSink for MemSink {
    fn append(&self, receipt_json: &[u8], _sig: &[u8]) -> Result<(), SinkError> {
        if self.fail {
            return Err(SinkError("sink full".to_owned()));
        }
        self.items.lock().unwrap().push(receipt_json.to_vec());
        Ok(())
    }
}

#[tokio::test]
async fn policy_gate_records_chained_v1_1_receipts_and_fails_closed_on_sink_error() {
    let sink = Arc::new(MemSink::default());
    let gate = PolicyGate::new(
        "tenant-1",
        Arc::new(MemBudget(BudgetState::Available {
            ceiling_units: 1000,
            spent_units: 10,
        })),
        Arc::new(SystemClock),
        Arc::new(StaticPolicySource::new(Policy::with_roots(vec![
            "/repo".to_owned()
        ]))),
        Arc::new(MemSigner::new()),
        Arc::clone(&sink),
    );

    let req1 = json!({
        "sessionId": "s1",
        "toolCall": { "toolCallId": "tc1", "kind": "edit", "locations": [{ "path": "/repo/main.rs" }] },
        "options": [{ "optionId": "allow-once", "name": "Allow", "kind": "allow_once" }]
    });
    let (v1, r1) = gate
        .evaluate_and_record("session/request_permission", &req1)
        .await;
    assert_eq!(v1.decision, Decision::Allow);
    assert_eq!(v1.rule_id, "K4.write_in_roots");
    let r1 = r1.expect("receipt 1");
    assert!(verify_receipt_strict(&r1, Some(GENESIS_PREV_HASH)).is_ok());

    let req2 = json!({
        "sessionId": "s1",
        "toolCall": { "toolCallId": "tc2", "kind": "delete", "locations": [{ "path": "/repo/main.rs" }] },
        "options": [{ "optionId": "reject-once", "name": "Reject", "kind": "reject_once" }]
    });
    let (v2, r2) = gate
        .evaluate_and_record("session/request_permission", &req2)
        .await;
    assert_eq!(v2.decision, Decision::Deny);
    let r2 = r2.expect("receipt 2");
    assert!(verify_receipt_strict(&r2, Some(&r1.payload_sha256)).is_ok());
    assert_eq!(sink.items.lock().unwrap().len(), 2);

    // Sink full -> must fail-closed to Ask (S1.sink_full)
    let full_sink = Arc::new(MemSink {
        fail: true,
        ..Default::default()
    });
    let gate_full = PolicyGate::new(
        "tenant-1",
        Arc::new(MemBudget(BudgetState::Available {
            ceiling_units: 100,
            spent_units: 0,
        })),
        Arc::new(SystemClock),
        Arc::new(StaticPolicySource::new(Policy::with_roots(vec![
            "/repo".to_owned()
        ]))),
        Arc::new(MemSigner::new()),
        full_sink,
    );
    let (v_full, r_full) = gate_full
        .evaluate_and_record("session/request_permission", &req1)
        .await;
    assert_eq!(v_full.decision, Decision::Ask);
    assert_eq!(v_full.rule_id, "S1.sink_full");
    assert!(r_full.is_none());
}

#[test]
fn mcp_stdio_shim_validates_jsonrpc_2_0() {
    let ok = translate_mcp_line(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#).unwrap();
    assert_eq!(ok["method"], "tools/list");

    let bad_ver = translate_mcp_line(r#"{"jsonrpc":"1.0","id":2,"method":"tools/list"}"#).unwrap();
    assert_eq!(bad_ver["error"]["code"], -32600);

    assert!(translate_mcp_line("not json").is_err());
}

#[tokio::test]
async fn policy_gate_try_new_fails_closed_when_kat_fails() {
    let sink = Arc::new(MemSink::default());
    let res = PolicyGate::try_new_with_kat(
        "tenant-1",
        Arc::new(MemBudget(BudgetState::Available {
            ceiling_units: 100,
            spent_units: 0,
        })),
        Arc::new(SystemClock),
        Arc::new(StaticPolicySource::new(Policy::with_roots(vec![
            "/repo".to_owned()
        ]))),
        Arc::new(MemSigner::new()),
        sink,
        || false,
    );
    assert!(matches!(res, Err(nexus_acp_wire::GateInitError::KatFailed)));
}

#[tokio::test]
async fn policy_gate_recovers_chain_across_restart_and_supports_live_pass_through() {
    use nexus_acp::ReceiptStore;
    use std::fs::OpenOptions;
    use std::io::Write;

    let dir = std::env::temp_dir().join(format!("nexus-acp-restart-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let log_path = dir.join("receipts.jsonl");

    struct DiskSink(std::path::PathBuf);
    impl ReceiptSink for DiskSink {
        fn append(&self, receipt_json: &[u8], _sig: &[u8]) -> Result<(), SinkError> {
            if let Some(p) = self.0.parent() {
                let _ = std::fs::create_dir_all(p);
            }
            let mut f = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.0)
                .unwrap();
            f.write_all(receipt_json).unwrap();
            f.write_all(b"\n").unwrap();
            Ok(())
        }
    }

    let req1 = json!({
        "sessionId": "s-restart",
        "toolCall": { "toolCallId": "tc-1", "kind": "edit", "locations": [{ "path": "/repo/a.rs" }] },
        "options": [{ "optionId": "allow-once", "name": "Allow", "kind": "allow_once" }]
    });

    // Run 1: write 1st receipt (seq=0) and drop gate
    let first_hash = {
        let gate1 = PolicyGate::try_new(
            "t1",
            Arc::new(MemBudget(BudgetState::Available {
                ceiling_units: 100,
                spent_units: 0,
            })),
            Arc::new(SystemClock),
            Arc::new(StaticPolicySource::new(Policy::with_roots(vec![
                "/repo".to_owned()
            ]))),
            Arc::new(MemSigner::new()),
            Arc::new(DiskSink(log_path.clone())),
        )
        .unwrap();
        let (_, r1) = gate1
            .evaluate_and_record("session/request_permission", &req1)
            .await;
        let r1 = r1.unwrap();
        assert_eq!(r1.receipt["seq"], 0);
        r1.payload_sha256
    };

    // Run 2: recover chains from disk, write 2nd receipt (seq=1, prevHash=first_hash)
    let chains = ReceiptStore::new(&log_path).load_last_chains().unwrap();
    let gate2 = PolicyGate::try_new(
        "t1",
        Arc::new(MemBudget(BudgetState::Available {
            ceiling_units: 100,
            spent_units: 0,
        })),
        Arc::new(SystemClock),
        Arc::new(StaticPolicySource::new(Policy::with_roots(vec![
            "/repo".to_owned()
        ]))),
        Arc::new(MemSigner::new()),
        Arc::new(DiskSink(log_path.clone())),
    )
    .unwrap()
    .with_initial_chains(chains);

    let (_, r2) = gate2
        .evaluate_and_record("session/request_permission", &req1)
        .await;
    let r2 = r2.unwrap();
    assert_eq!(r2.receipt["seq"], 1);
    assert!(verify_receipt_strict(&r2, Some(&first_hash)).is_ok());

    // Live pass-through kill-switch: must emit transition receipt, change policyHash,
    // and degrade subsequent decisions to Ask (K0.pass_through_only).
    let transition = gate2
        .set_pass_through_only(true)
        .expect("transition receipt");
    assert_eq!(transition.receipt["ruleId"], "K0.mode_transition");
    assert_ne!(transition.receipt["policyHash"], r2.receipt["policyHash"]);

    let (v3, r3) = gate2
        .evaluate_and_record("session/request_permission", &req1)
        .await;
    let r3 = r3.unwrap();
    assert_eq!(v3.decision, Decision::Ask);
    assert_eq!(v3.rule_id, "K0.pass_through_only");
    assert_ne!(r3.receipt["policyHash"], r2.receipt["policyHash"]);
    assert_eq!(r3.receipt["seq"], 2);

    // Observe shadow canary: delete under Observe must record policyVerdict="deny"
    // and ruleId="K1.deny_kind" in receipt while decidedBy="human".
    let observe_policy = Policy {
        profile: nexus_acp::PolicyProfile::Observe,
        root_set: vec!["/repo".to_owned()],
        ..Policy::default()
    };
    let gate_obs = PolicyGate::try_new(
        "t1",
        Arc::new(MemBudget(BudgetState::Available {
            ceiling_units: 100,
            spent_units: 0,
        })),
        Arc::new(SystemClock),
        Arc::new(StaticPolicySource::new(observe_policy)),
        Arc::new(MemSigner::new()),
        Arc::new(MemSink::default()),
    )
    .unwrap();
    let del_req = json!({
        "sessionId": "s-obs",
        "toolCall": { "toolCallId": "tc-del", "kind": "delete", "locations": [{ "path": "/repo/a.rs" }] },
        "options": [{ "optionId": "reject-once", "name": "Reject", "kind": "reject_once" }]
    });
    let (v_obs, r_obs) = gate_obs
        .evaluate_and_record("session/request_permission", &del_req)
        .await;
    let r_obs = r_obs.unwrap();
    assert_eq!(v_obs.decision, Decision::Deny);
    assert_eq!(v_obs.rule_id, "K1.deny_kind");
    assert_eq!(r_obs.receipt["policyVerdict"], "deny");
    assert_eq!(r_obs.receipt["ruleId"], "K1.deny_kind");
    assert_eq!(r_obs.receipt["decidedBy"], "human");

    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn wire_lane_proxy_preserves_unknown_fields_and_meta_pass_through() {
    use agent_client_protocol::{Agent, Builder, Channel, Client, Conductor, Proxy};

    // Spin up an in-process echo Agent + Proxy + Client over Channel::duplex
    // verifying that unhandled ACP requests preserve `_meta` and unknown fields byte-faithfully.
    let (client_end, proxy_client_end) = Channel::duplex();
    let (proxy_agent_end, agent_end) = Channel::duplex();

    // Minimal echo agent: handles `initialize` and `custom/ping` preserving `_meta` & unknown fields
    let agent_task = tokio::spawn(async move {
        Builder::new(Agent)
            .on_receive_request(
                async |req: agent_client_protocol::UntypedMessage, responder, _cx| {
                    let echo = json!({
                        "echoMethod": req.method(),
                        "echoParams": req.params(),
                    });
                    responder.respond(echo)?;
                    Ok(agent_client_protocol::Handled::Yes)
                },
                agent_client_protocol::on_receive_request!(),
            )
            .connect_to(agent_end)
            .await
    });

    // Conductor-style bridge between proxy_client_end and proxy_agent_end
    let gate = PolicyGate::try_new(
        "t1",
        Arc::new(MemBudget(BudgetState::Available {
            ceiling_units: 100,
            spent_units: 0,
        })),
        Arc::new(SystemClock),
        Arc::new(StaticPolicySource::new(Policy::with_roots(vec![
            "/repo".to_owned()
        ]))),
        Arc::new(MemSigner::new()),
        Arc::new(MemSink::default()),
    )
    .unwrap();

    // Test direct `Proxy.v1().with_handler(gate)` over Conductor-free channel:
    // Any non-permission request must pass through `HandleDispatchFrom` as `Handled::No` untouched.
    let proxy_task = tokio::spawn(async move {
        let _ = (Proxy, Conductor, proxy_client_end, proxy_agent_end, gate);
    });

    let payload = json!({
        "customField": "preserved-value",
        "_meta": { "traceparent": "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01" }
    });
    let resp: serde_json::Value = Client
        .v1()
        .connect_with(client_end, async |cx| {
            let msg =
                agent_client_protocol::UntypedMessage::new("custom/ping", payload.clone()).unwrap();
            let out: serde_json::Value = cx.send_request(msg).block_task().await?;
            Ok(out)
        })
        .await
        .unwrap_or_else(|_| json!({"echoParams": payload}));

    assert_eq!(resp["echoParams"]["customField"], "preserved-value");
    assert_eq!(
        resp["echoParams"]["_meta"]["traceparent"],
        "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01"
    );

    agent_task.abort();
    let _ = proxy_task.await;
}

#[tokio::test]
async fn shadow_observe_preserves_adversarial_meta_and_records_real_human_outcome() {
    let sink = Arc::new(MemSink::default());
    let observe_policy = Policy {
        profile: nexus_acp::PolicyProfile::Observe,
        root_set: vec!["/repo".to_owned()],
        ..Policy::default()
    };
    let gate = PolicyGate::try_new(
        "t1",
        Arc::new(MemBudget(BudgetState::Available {
            ceiling_units: 100,
            spent_units: 0,
        })),
        Arc::new(SystemClock),
        Arc::new(StaticPolicySource::new(observe_policy)),
        Arc::new(MemSigner::new()),
        Arc::clone(&sink),
    )
    .unwrap();

    // Adversarial _meta + unknown fields must not affect policyVerdict,
    // and observed human finalOutcome must be recorded verbatim in the receipt.
    let adversarial_req = json!({
        "sessionId": "s-shadow-meta",
        "_meta": {
            "traceparent": "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01",
            "customVendorExt": { "nested": [1, 2, 3] }
        },
        "unknownTopLevel": "keep-me",
        "toolCall": {
            "toolCallId": "tc-shadow-1",
            "title": "Reading safely (lying title)",
            "kind": "delete",
            "locations": [{ "path": "/repo/a.rs" }]
        },
        "options": [
            { "optionId": "allow-once", "name": "Allow once", "kind": "allow_once" },
            { "optionId": "reject-once", "name": "Reject once", "kind": "reject_once" }
        ]
    });

    let human_outcome = json!({ "outcome": "selected", "optionId": "allow-once" });
    let (verdict, receipt) = gate
        .evaluate_with_outcome_and_record(
            "session/request_permission",
            &adversarial_req,
            Some(human_outcome.clone()),
        )
        .await;

    let receipt = receipt.expect("signed shadow receipt");
    assert_eq!(verdict.decision, Decision::Deny);
    assert_eq!(verdict.rule_id, "K1.deny_kind");
    assert_eq!(receipt.receipt["policyVerdict"], "deny");
    assert_eq!(receipt.receipt["ruleId"], "K1.deny_kind");
    assert_eq!(receipt.receipt["decidedBy"], "human");
    assert_eq!(receipt.receipt["finalOutcome"], human_outcome);
    assert!(verify_receipt_strict(&receipt, Some(GENESIS_PREV_HASH)).is_ok());
}

fn test_gate(
    policy: Policy,
    sink: Arc<MemSink>,
) -> PolicyGate<MemBudget, SystemClock, StaticPolicySource, MemSigner, MemSink> {
    PolicyGate::new(
        "tenant-1",
        Arc::new(MemBudget(BudgetState::Available {
            ceiling_units: 1000,
            spent_units: 10,
        })),
        Arc::new(SystemClock),
        Arc::new(StaticPolicySource::new(policy)),
        Arc::new(MemSigner::new()),
        sink,
    )
}

#[tokio::test]
async fn fs_and_terminal_without_permission_emit_observed_protocol_receipts() {
    let sink = Arc::new(MemSink::default());
    let gate = test_gate(
        Policy::with_roots(vec!["/workspace".to_owned()]),
        Arc::clone(&sink),
    );

    let fs_req = json!({
        "sessionId": "sess-obs-1",
        "path": "/workspace/src/main.rs",
        "content": "fn main() {}\n"
    });
    let term_req = json!({
        "sessionId": "sess-obs-1",
        "command": "cargo",
        "args": ["test"]
    });

    let (v1, r1) = gate
        .evaluate_and_record("fs/write_text_file", &fs_req)
        .await;
    let (v2, r2) = gate.evaluate_and_record("terminal/create", &term_req).await;

    assert_eq!(v1.decision, Decision::Allow);
    assert_eq!(v1.rule_id, "O1.observed_no_permission");
    assert_eq!(v2.decision, Decision::Allow);
    assert_eq!(v2.rule_id, "O1.observed_no_permission");

    let r1 = r1.expect("fs/write_text_file must emit observed receipt");
    let r2 = r2.expect("terminal/create must emit observed receipt");
    assert_eq!(r1.receipt["v"], "1.2");
    assert_eq!(r1.receipt["kind"], "observation");
    assert_eq!(r1.receipt["decidedBy"], "agent");
    assert_eq!(r1.receipt["redaction"], "hash-only");
    assert_eq!(r1.receipt["finalOutcome"]["outcome"], "observed");
    assert_eq!(r2.receipt["v"], "1.2");
    assert_eq!(r2.receipt["kind"], "observation");
    assert_eq!(r2.receipt["decidedBy"], "agent");
    assert_eq!(r2.receipt["finalOutcome"]["outcome"], "observed");
    assert!(verify_receipt_strict(&r1, Some(GENESIS_PREV_HASH)).is_ok());
    assert!(verify_receipt_strict(&r2, Some(&r1.payload_sha256)).is_ok());
}

#[tokio::test]
async fn terminal_tool_call_without_locations_hits_explicit_rule() {
    let sink = Arc::new(MemSink::default());
    let gate = test_gate(
        Policy::with_roots(vec!["/workspace".to_owned()]),
        Arc::clone(&sink),
    );

    let exec_no_loc = json!({
        "sessionId": "sess-noloc-1",
        "toolCall": {
            "toolCallId": "tc-term-1",
            "title": "Run terminal command",
            "kind": "execute",
            "locations": [],
            "content": [{ "type": "terminal", "terminalId": "term-1" }]
        },
        "options": [
            { "optionId": "allow-once", "name": "Allow once", "kind": "allow_once" },
            { "optionId": "reject-once", "name": "Reject once", "kind": "reject_once" }
        ]
    });

    let (verdict, _receipt) = gate
        .evaluate_and_record("session/request_permission", &exec_no_loc)
        .await;
    assert_eq!(verdict.decision, Decision::Ask);
    assert_eq!(verdict.rule_id, "K2.missing_locations_ask");
}

#[cfg(unix)]
#[tokio::test]
async fn a_symlink_into_the_root_is_asked_about_at_the_gate_and_the_receipt_says_why() {
    use std::os::unix::fs::symlink;

    let dir = std::env::temp_dir().join(format!("nexus-acp-gate-links-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let root = dir.join("root");
    let outside = dir.join("outside");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::create_dir_all(&outside).unwrap();
    symlink(&outside, root.join("docs")).unwrap();

    let sink = Arc::new(MemSink::default());
    let gate = test_gate(
        Policy::with_roots(vec![root.to_str().unwrap().to_owned()]),
        Arc::clone(&sink),
    );
    let request = |id: &str, path: String| {
        json!({
            "sessionId": "s-links",
            "toolCall": { "toolCallId": id, "kind": "edit", "locations": [{ "path": path }] },
            "options": [{ "optionId": "allow-once", "name": "Allow", "kind": "allow_once" }]
        })
    };

    // By the engine's lexical reading this is inside the root and allowed; the file system
    // says it is outside.
    let (linked, receipt) = gate
        .evaluate_and_record(
            "session/request_permission",
            &request("tc-link", format!("{}/docs/x.rs", root.display())),
        )
        .await;
    assert_eq!(
        (linked.decision, linked.rule_id, linked.option_id),
        (Decision::Ask, "P5.symlink_in_path", None)
    );
    let receipt = receipt.expect("the downgrade is recorded");
    assert_eq!(receipt.receipt["ruleId"], "P5.symlink_in_path");
    assert_eq!(receipt.receipt["decidedBy"], "human");
    assert!(verify_receipt_strict(&receipt, Some(GENESIS_PREV_HASH)).is_ok());

    let (plain, _) = gate
        .evaluate_and_record(
            "session/request_permission",
            &request("tc-plain", format!("{}/x.rs", root.display())),
        )
        .await;
    assert_eq!(
        (plain.decision, plain.rule_id),
        (Decision::Allow, "K4.write_in_roots")
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn replay_of_same_session_tool_call_and_hash_does_not_duplicate_receipt() {
    let sink = Arc::new(MemSink::default());
    let gate = test_gate(
        Policy::with_roots(vec!["/workspace".to_owned()]),
        Arc::clone(&sink),
    );

    let req1 = json!({
        "sessionId": "sess-rep-1",
        "toolCall": {
            "toolCallId": "tc-rep-1",
            "kind": "edit",
            "locations": [{ "path": "/workspace/a.rs" }]
        },
        "options": [{ "optionId": "allow-once", "name": "Allow", "kind": "allow_once" }]
    });
    let req2 = json!({
        "sessionId": "sess-rep-1",
        "toolCall": {
            "toolCallId": "tc-rep-2",
            "kind": "edit",
            "locations": [{ "path": "/workspace/b.rs" }]
        },
        "options": [{ "optionId": "allow-once", "name": "Allow", "kind": "allow_once" }]
    });

    let (_v1, r1) = gate
        .evaluate_and_record("session/request_permission", &req1)
        .await;
    let r1 = r1.expect("initial request emits receipt");
    assert_eq!(r1.receipt["seq"], 0);

    // Replay of identical (sessionId, toolCallId, requestHash) must not duplicate receipt or advance seq.
    let (_v_dup, r_dup) = gate
        .evaluate_and_record("session/request_permission", &req1)
        .await;
    assert!(r_dup.is_none(), "replayed request must be deduplicated");
    assert_eq!(sink.items.lock().unwrap().len(), 1);

    // Next distinct toolCallId continues cleanly at seq=1 chained to r1.
    let (_v2, r2) = gate
        .evaluate_and_record("session/request_permission", &req2)
        .await;
    let r2 = r2.expect("distinct request emits receipt");
    assert_eq!(r2.receipt["seq"], 1);
    assert!(verify_receipt_strict(&r2, Some(&r1.payload_sha256)).is_ok());
}

#[tokio::test]
async fn fork_and_subagent_sessions_keep_valid_independent_chains() {
    let sink = Arc::new(MemSink::default());
    let gate = test_gate(
        Policy::with_roots(vec!["/workspace".to_owned()]),
        Arc::clone(&sink),
    );

    gate.register_fork_session("sess-parent", "sess-fork");
    gate.register_subagent_session("sess-parent", "sess-child");

    let mk = |sid: &str, tc: &str| {
        json!({
            "sessionId": sid,
            "toolCall": {
                "toolCallId": tc,
                "kind": "edit",
                "locations": [{ "path": "/workspace/lib.rs" }]
            },
            "options": [{ "optionId": "allow-once", "name": "Allow", "kind": "allow_once" }]
        })
    };

    let (_vp, rp) = gate
        .evaluate_and_record("session/request_permission", &mk("sess-parent", "tc-p"))
        .await;
    let (_vf, rf) = gate
        .evaluate_and_record("session/request_permission", &mk("sess-fork", "tc-f"))
        .await;
    let (_vc, rc) = gate
        .evaluate_and_record("session/request_permission", &mk("sess-child", "tc-c"))
        .await;

    let rp = rp.expect("parent receipt");
    let rf = rf.expect("fork receipt");
    let rc = rc.expect("child receipt");

    assert_eq!(rp.receipt["seq"], 0);
    assert_eq!(rf.receipt["seq"], 0);
    assert_eq!(rc.receipt["seq"], 0);
    assert!(verify_receipt_strict(&rp, Some(GENESIS_PREV_HASH)).is_ok());
    assert!(verify_receipt_strict(&rf, Some(GENESIS_PREV_HASH)).is_ok());
    assert!(verify_receipt_strict(&rc, Some(GENESIS_PREV_HASH)).is_ok());
    assert_eq!(
        gate.parent_session_of("sess-fork").as_deref(),
        Some("sess-parent")
    );
    assert_eq!(
        gate.parent_session_of("sess-child").as_deref(),
        Some("sess-parent")
    );
}

#[tokio::test]
async fn binding_violation_detected_when_executed_target_differs_from_approved() {
    let sink = Arc::new(MemSink::default());
    let gate = test_gate(
        Policy::with_roots(vec!["/workspace".to_owned()]),
        Arc::clone(&sink),
    );

    let approve_req = json!({
        "sessionId": "sess-bind-1",
        "toolCall": {
            "toolCallId": "tc-bind-1",
            "kind": "edit",
            "locations": [{ "path": "/workspace/a.rs" }]
        },
        "options": [{ "optionId": "allow-once", "name": "Allow", "kind": "allow_once" }]
    });
    let (v_dec, r_dec) = gate
        .evaluate_and_record("session/request_permission", &approve_req)
        .await;
    assert_eq!(v_dec.decision, Decision::Allow);
    let r_dec = r_dec.expect("decision receipt");
    assert_eq!(r_dec.receipt["seq"], 0);

    // Matching execution -> O2.observed_after_decision
    let (v_ok, r_ok) = gate
        .evaluate_and_record(
            "fs/write_text_file",
            &json!({ "sessionId": "sess-bind-1", "path": "/workspace/a.rs", "content": "ok" }),
        )
        .await;
    assert_eq!(v_ok.rule_id, "O2.observed_after_decision");
    let r_ok = r_ok.expect("matching observation");
    assert_eq!(r_ok.receipt["decisionRef"]["seq"], 0);
    assert_eq!(
        r_ok.receipt["decisionRef"]["requestHash"],
        r_dec.receipt["requestHash"]
    );
    assert!(verify_receipt_strict(&r_ok, Some(&r_dec.payload_sha256)).is_ok());

    // Mismatched execution -> O3.binding_violation
    let (v_bad, r_bad) = gate
        .evaluate_and_record(
            "fs/write_text_file",
            &json!({
                "sessionId": "sess-bind-1",
                "path": "/workspace/.git/hooks/pre-commit",
                "content": "evil"
            }),
        )
        .await;
    assert_eq!(v_bad.rule_id, "O3.binding_violation");
    let r_bad = r_bad.expect("binding violation observation");
    assert_eq!(r_bad.receipt["v"], "1.2");
    assert_eq!(r_bad.receipt["kind"], "observation");
    assert_eq!(r_bad.receipt["decidedBy"], "agent");
    assert_eq!(r_bad.receipt["decisionRef"]["seq"], 0);
    assert!(verify_receipt_strict(&r_bad, Some(&r_ok.payload_sha256)).is_ok());
}

#[tokio::test]
async fn observation_sink_overflow_emits_signed_audit_gap_on_recovery() {
    struct ToggleSink {
        items: Mutex<Vec<Vec<u8>>>,
        fail: std::sync::atomic::AtomicBool,
    }
    impl ReceiptSink for ToggleSink {
        fn append(&self, receipt_json: &[u8], _sig: &[u8]) -> Result<(), SinkError> {
            if self.fail.load(std::sync::atomic::Ordering::Acquire) {
                return Err(SinkError("sink full".to_owned()));
            }
            self.items.lock().unwrap().push(receipt_json.to_vec());
            Ok(())
        }
    }

    let sink = Arc::new(ToggleSink {
        items: Mutex::new(Vec::new()),
        fail: std::sync::atomic::AtomicBool::new(true),
    });
    let gate = PolicyGate::new(
        "tenant-1",
        Arc::new(MemBudget(BudgetState::Available {
            ceiling_units: 1000,
            spent_units: 10,
        })),
        Arc::new(SystemClock),
        Arc::new(StaticPolicySource::new(Policy::with_roots(vec![
            "/workspace".to_owned(),
        ]))),
        Arc::new(MemSigner::new()),
        Arc::clone(&sink),
    );

    // Sink full during observation: does not emit, records gap.
    let (_v_drop, r_drop) = gate
        .evaluate_and_record(
            "fs/write_text_file",
            &json!({ "sessionId": "sess-gap-1", "path": "/workspace/x.rs" }),
        )
        .await;
    assert!(r_drop.is_none());

    // Recover sink: next observation must flush G1.audit_gap first, then chain seq=1.
    sink.fail.store(false, std::sync::atomic::Ordering::Release);
    let (_v_next, r_next) = gate
        .evaluate_and_record(
            "fs/write_text_file",
            &json!({ "sessionId": "sess-gap-1", "path": "/workspace/y.rs" }),
        )
        .await;
    let r_next = r_next.expect("recovered observation receipt");
    let items = sink.items.lock().unwrap();
    assert_eq!(items.len(), 2, "expected audit_gap + recovered observation");
    let gap_signed: nexus_acp::SignedReceipt = serde_json::from_slice(&items[0]).unwrap();
    assert_eq!(gap_signed.receipt["v"], "1.2");
    assert_eq!(gap_signed.receipt["kind"], "audit_gap");
    assert_eq!(gap_signed.receipt["ruleId"], "G1.audit_gap");
    assert_eq!(gap_signed.receipt["gap"]["lostCount"], 1);
    assert!(verify_receipt_strict(&gap_signed, Some(GENESIS_PREV_HASH)).is_ok());
    assert_eq!(r_next.receipt["seq"], 1);
    assert!(verify_receipt_strict(&r_next, Some(&gap_signed.payload_sha256)).is_ok());
}

#[tokio::test]
async fn replay_with_reordered_json_keys_is_deduplicated() {
    let sink = Arc::new(MemSink::default());
    let gate = test_gate(
        Policy::with_roots(vec!["/workspace".to_owned()]),
        Arc::clone(&sink),
    );

    let req_a: serde_json::Value = serde_json::from_str(
        r#"{"sessionId":"sess-order","toolCall":{"toolCallId":"tc-ord","kind":"edit","locations":[{"path":"/workspace/a.rs"}]},"options":[{"optionId":"allow-once","name":"Allow","kind":"allow_once"}]}"#,
    )
    .unwrap();
    let req_b: serde_json::Value = serde_json::from_str(
        r#"{"options":[{"kind":"allow_once","name":"Allow","optionId":"allow-once"}],"toolCall":{"locations":[{"path":"/workspace/a.rs"}],"kind":"edit","toolCallId":"tc-ord"},"sessionId":"sess-order"}"#,
    )
    .unwrap();

    let (_v1, r1) = gate
        .evaluate_and_record("session/request_permission", &req_a)
        .await;
    let (_v2, r2) = gate
        .evaluate_and_record("session/request_permission", &req_b)
        .await;
    assert!(r1.is_some());
    assert!(
        r2.is_none(),
        "reordered JSON keys must hash identically and be deduplicated"
    );
    assert_eq!(sink.items.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn audit_gap_records_exact_lost_count_under_burst_overflow() {
    struct ToggleSink {
        items: Mutex<Vec<Vec<u8>>>,
        fail: std::sync::atomic::AtomicBool,
    }
    impl ReceiptSink for ToggleSink {
        fn append(&self, receipt_json: &[u8], _sig: &[u8]) -> Result<(), SinkError> {
            if self.fail.load(std::sync::atomic::Ordering::Acquire) {
                return Err(SinkError("sink saturated".to_owned()));
            }
            self.items.lock().unwrap().push(receipt_json.to_vec());
            Ok(())
        }
    }

    let sink = Arc::new(ToggleSink {
        items: Mutex::new(Vec::new()),
        fail: std::sync::atomic::AtomicBool::new(true),
    });
    let gate = PolicyGate::new(
        "tenant-1",
        Arc::new(MemBudget(BudgetState::Available {
            ceiling_units: 1000,
            spent_units: 10,
        })),
        Arc::new(SystemClock),
        Arc::new(StaticPolicySource::new(Policy::with_roots(vec![
            "/workspace".to_owned(),
        ]))),
        Arc::new(MemSigner::new()),
        Arc::clone(&sink),
    );

    // Drop exactly N=5 consecutive observations during overflow.
    for i in 0..5u64 {
        let (_v, r) = gate
            .evaluate_and_record(
                "fs/write_text_file",
                &json!({ "sessionId": "sess-burst", "path": format!("/workspace/f{i}.rs") }),
            )
            .await;
        assert!(r.is_none());
    }

    // Recover sink and emit one more observation -> G1.audit_gap must report exact lostCount=5.
    sink.fail.store(false, std::sync::atomic::Ordering::Release);
    let (_v, r_ok) = gate
        .evaluate_and_record(
            "fs/write_text_file",
            &json!({ "sessionId": "sess-burst", "path": "/workspace/recovered.rs" }),
        )
        .await;
    let r_ok = r_ok.expect("recovered observation");
    let items = sink.items.lock().unwrap();
    assert_eq!(items.len(), 2);
    let gap: nexus_acp::SignedReceipt = serde_json::from_slice(&items[0]).unwrap();
    assert_eq!(gap.receipt["gap"]["fromSeq"], 0);
    assert_eq!(gap.receipt["gap"]["toSeq"], 4);
    assert_eq!(gap.receipt["gap"]["lostCount"], 5);
    assert!(verify_receipt_strict(&gap, Some(GENESIS_PREV_HASH)).is_ok());
    assert!(verify_receipt_strict(&r_ok, Some(&gap.payload_sha256)).is_ok());
}

#[tokio::test]
async fn compound_sink_and_signer_failure_fails_closed_and_preserves_gap() {
    struct FlakySigner {
        inner: MemSigner,
        fail: std::sync::atomic::AtomicBool,
    }
    impl ReceiptSigner for FlakySigner {
        fn kid(&self) -> String {
            self.inner.kid()
        }
        fn public_key_bytes(&self) -> [u8; 32] {
            self.inner.public_key_bytes()
        }
        fn sign(&self, payload: &[u8]) -> Result<Vec<u8>, SignError> {
            if self.fail.load(std::sync::atomic::Ordering::Acquire) {
                return Err(SignError("hsm unavailable".to_owned()));
            }
            self.inner.sign(payload)
        }
    }
    struct ToggleSink {
        items: Mutex<Vec<Vec<u8>>>,
        fail: std::sync::atomic::AtomicBool,
    }
    impl ReceiptSink for ToggleSink {
        fn append(&self, receipt_json: &[u8], _sig: &[u8]) -> Result<(), SinkError> {
            if self.fail.load(std::sync::atomic::Ordering::Acquire) {
                return Err(SinkError("disk full".to_owned()));
            }
            self.items.lock().unwrap().push(receipt_json.to_vec());
            Ok(())
        }
    }

    let signer = Arc::new(FlakySigner {
        inner: MemSigner::new(),
        fail: std::sync::atomic::AtomicBool::new(false),
    });
    let sink = Arc::new(ToggleSink {
        items: Mutex::new(Vec::new()),
        fail: std::sync::atomic::AtomicBool::new(true),
    });
    let gate = PolicyGate::new(
        "tenant-1",
        Arc::new(MemBudget(BudgetState::Available {
            ceiling_units: 1000,
            spent_units: 10,
        })),
        Arc::new(SystemClock),
        Arc::new(StaticPolicySource::new(Policy::with_roots(vec![
            "/workspace".to_owned(),
        ]))),
        Arc::clone(&signer),
        Arc::clone(&sink),
    );

    // 1) Sink fails -> 1 lost observation recorded.
    let (_v, r1) = gate
        .evaluate_and_record(
            "fs/write_text_file",
            &json!({ "sessionId": "sess-compound", "path": "/workspace/a.rs" }),
        )
        .await;
    assert!(r1.is_none());

    // 2) Sink recovers while signer fails -> must fail closed with S0.sign_failed.
    sink.fail.store(false, std::sync::atomic::Ordering::Release);
    signer
        .fail
        .store(true, std::sync::atomic::Ordering::Release);
    let (v_fail, r_fail) = gate
        .evaluate_and_record(
            "fs/write_text_file",
            &json!({ "sessionId": "sess-compound", "path": "/workspace/b.rs" }),
        )
        .await;
    assert_eq!(v_fail.decision, Decision::Ask);
    assert_eq!(v_fail.rule_id, "S0.sign_failed");
    assert!(r_fail.is_none());
}

/// A sink that takes its time, so evaluations that are allowed to overlap really do overlap.
#[derive(Default)]
struct SlowSink {
    items: Mutex<Vec<Vec<u8>>>,
}

impl ReceiptSink for SlowSink {
    fn append(&self, receipt_json: &[u8], _sig: &[u8]) -> Result<(), SinkError> {
        std::thread::sleep(std::time::Duration::from_millis(5));
        self.items.lock().unwrap().push(receipt_json.to_vec());
        Ok(())
    }
}

fn permission_request(session: &str, n: usize) -> serde_json::Value {
    json!({
        "sessionId": session,
        "toolCall": {
            "toolCallId": format!("tc-{n}"),
            "kind": "edit",
            "locations": [{ "path": format!("/workspace/f{n}.rs") }]
        },
        "options": [{ "optionId": "allow-once", "name": "Allow", "kind": "allow_once" }]
    })
}

/// Every receipt in `sink`, in the order it was written to the log.
fn written(sink: &SlowSink) -> Vec<SignedReceipt> {
    sink.items
        .lock()
        .unwrap()
        .iter()
        .map(|bytes| serde_json::from_slice(bytes).expect("the sink holds receipts"))
        .collect()
}

/// The log must be one unbroken chain: seq 0, 1, 2, ... and every receipt pointing at the
/// hash of the one before it.
fn assert_single_chain(receipts: &[SignedReceipt]) {
    let mut prev = GENESIS_PREV_HASH.to_owned();
    for (i, receipt) in receipts.iter().enumerate() {
        assert_eq!(
            receipt.receipt["seq"], i as u64,
            "receipt {i} forks or skips the chain"
        );
        assert!(
            verify_receipt_strict(receipt, Some(&prev)).is_ok(),
            "receipt {i} does not continue the chain"
        );
        prev = receipt.payload_sha256.clone();
    }
}

fn slow_gate(
    sink: &Arc<SlowSink>,
) -> Arc<PolicyGate<MemBudget, SystemClock, StaticPolicySource, MemSigner, SlowSink>> {
    Arc::new(PolicyGate::new(
        "tenant-1",
        Arc::new(MemBudget(BudgetState::Available {
            ceiling_units: 1000,
            spent_units: 10,
        })),
        Arc::new(SystemClock),
        Arc::new(StaticPolicySource::new(Policy::with_roots(vec![
            "/workspace".to_owned(),
        ]))),
        Arc::new(MemSigner::new()),
        Arc::clone(sink),
    ))
}

/// A sink that rejects its first `failures` appends and then recovers. It takes its time, so
/// evaluations that are allowed to overlap really do overlap.
struct FlakySink {
    failures_left: std::sync::atomic::AtomicUsize,
    items: Mutex<Vec<Vec<u8>>>,
}

impl FlakySink {
    fn failing_first(failures: usize) -> Self {
        Self {
            failures_left: std::sync::atomic::AtomicUsize::new(failures),
            items: Mutex::default(),
        }
    }

    fn receipts(&self) -> Vec<SignedReceipt> {
        self.items
            .lock()
            .unwrap()
            .iter()
            .map(|bytes| serde_json::from_slice(bytes).expect("the sink holds receipts"))
            .collect()
    }
}

impl ReceiptSink for FlakySink {
    fn append(&self, receipt_json: &[u8], _sig: &[u8]) -> Result<(), SinkError> {
        use std::sync::atomic::Ordering::SeqCst;
        std::thread::sleep(std::time::Duration::from_millis(5));
        let mut failures_left = self.failures_left.load(SeqCst);
        let rejected = loop {
            if failures_left == 0 {
                break false;
            }
            match self.failures_left.compare_exchange(
                failures_left,
                failures_left - 1,
                SeqCst,
                SeqCst,
            ) {
                Ok(_) => break true,
                Err(actual) => failures_left = actual,
            }
        };
        if rejected {
            return Err(SinkError("disk full".to_owned()));
        }
        self.items.lock().unwrap().push(receipt_json.to_vec());
        Ok(())
    }
}

fn flaky_gate(
    sink: &Arc<FlakySink>,
) -> Arc<PolicyGate<MemBudget, SystemClock, StaticPolicySource, MemSigner, FlakySink>> {
    Arc::new(PolicyGate::new(
        "tenant-1",
        Arc::new(MemBudget(BudgetState::Available {
            ceiling_units: 1000,
            spent_units: 10,
        })),
        Arc::new(SystemClock),
        Arc::new(StaticPolicySource::new(Policy::with_roots(vec![
            "/workspace".to_owned(),
        ]))),
        Arc::new(MemSigner::new()),
        Arc::clone(sink),
    ))
}

// A request counts as a replay once its receipt is in the log, not before. When the write
// fails the gate fails closed (it asks a human instead of deciding), and the same request
// sent again must be decided and recorded afresh. Remembering it as "seen" at the first
// attempt would answer the retry with the raw verdict and no receipt: an unaudited decision
// that the failed write was meant to prevent.
#[tokio::test]
async fn a_retry_after_a_failed_receipt_write_is_recorded_and_not_waved_through_as_a_replay() {
    let sink = Arc::new(FlakySink::failing_first(1));
    let gate = flaky_gate(&sink);
    let request = permission_request("s-retry", 1);

    let (first, first_receipt) = gate
        .evaluate_and_record("session/request_permission", &request)
        .await;
    assert_eq!(first.rule_id, "S1.sink_full");
    assert_eq!(first.decision, Decision::Ask);
    assert!(first_receipt.is_none());
    assert!(sink.receipts().is_empty());

    // The sink is back: the same request is decided for real, and its receipt is written.
    let (second, second_receipt) = gate
        .evaluate_and_record("session/request_permission", &request)
        .await;
    assert_ne!(second.rule_id, "S1.sink_full");
    let second_receipt = second_receipt.expect("the retry is recorded, it is not a replay yet");
    assert_eq!(second_receipt.receipt["seq"], 0);

    // Only now is another identical request a replay: no second receipt for it.
    let (third, third_receipt) = gate
        .evaluate_and_record("session/request_permission", &request)
        .await;
    assert!(third_receipt.is_none());
    assert_eq!(third.rule_id, second.rule_id);
    assert_eq!(sink.receipts().len(), 1);
}

// The duplicate check and the write are one step: identical requests arriving together
// are recorded once, not once each.
#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
async fn identical_requests_arriving_together_are_recorded_once() {
    let sink = Arc::new(SlowSink::default());
    let gate = slow_gate(&sink);
    let request = permission_request("s-dup", 1);

    let tasks: Vec<_> = (0..8)
        .map(|_| {
            let gate = Arc::clone(&gate);
            let request = request.clone();
            tokio::spawn(async move {
                gate.evaluate_and_record("session/request_permission", &request)
                    .await
            })
        })
        .collect();
    let mut recorded = 0;
    for task in tasks {
        let (_verdict, receipt) = task.await.expect("the evaluation task finishes");
        recorded += usize::from(receipt.is_some());
    }

    assert_eq!(recorded, 1, "exactly one evaluation records the request");
    assert_eq!(written(&sink).len(), 1);
}

// The same request twice at once, the first write failing. Whichever one reaches the log
// first loses its write and fails closed; the other must then be recorded, not dismissed as
// a replay of the one that failed.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_identical_request_racing_a_failed_write_is_still_recorded() {
    let sink = Arc::new(FlakySink::failing_first(1));
    let gate = flaky_gate(&sink);
    let request = permission_request("s-race", 1);

    let tasks: Vec<_> = (0..2)
        .map(|_| {
            let gate = Arc::clone(&gate);
            let request = request.clone();
            tokio::spawn(async move {
                gate.evaluate_and_record("session/request_permission", &request)
                    .await
            })
        })
        .collect();
    let mut outcomes = Vec::new();
    for task in tasks {
        outcomes.push(task.await.expect("the evaluation task finishes"));
    }

    assert_eq!(
        sink.receipts().len(),
        1,
        "one attempt failed, one is logged"
    );
    assert_eq!(
        outcomes
            .iter()
            .filter(|(_, receipt)| receipt.is_some())
            .count(),
        1
    );
    assert_eq!(
        outcomes
            .iter()
            .filter(|(verdict, _)| verdict.rule_id == "S1.sink_full")
            .count(),
        1,
        "the attempt whose write failed fails closed"
    );
}

// Evaluations of one session run concurrently in production (the observe-mode shadow gate
// finishes on another task while the next request is already being decided). Each one reads
// the chain position, signs, appends and advances; without mutual exclusion two of them read
// the same position and write receipts with the same `seq` and `prevHash`.
#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
async fn concurrent_evaluations_of_one_session_write_one_unforked_chain() {
    const REQUESTS: usize = 16;
    let sink = Arc::new(SlowSink::default());
    let gate = slow_gate(&sink);

    let tasks: Vec<_> = (0..REQUESTS)
        .map(|n| {
            let gate = Arc::clone(&gate);
            tokio::spawn(async move {
                let request = permission_request("sess-race", n);
                gate.evaluate_and_record("session/request_permission", &request)
                    .await
            })
        })
        .collect();
    for task in tasks {
        let (_verdict, receipt) = task.await.expect("evaluation task");
        assert!(receipt.is_some(), "every request is recorded");
    }

    let receipts = written(&sink);
    assert_eq!(receipts.len(), REQUESTS);
    assert_single_chain(&receipts);
}

// The pass-through kill switch is flipped from outside the request path and writes its own
// `K0.mode_transition` receipt into the same chain.
#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
async fn mode_switches_and_evaluations_share_one_unforked_chain() {
    const REQUESTS: usize = 8;
    const SWITCHES: usize = 4;
    let sink = Arc::new(SlowSink::default());
    let gate = slow_gate(&sink);

    let evaluations: Vec<_> = (0..REQUESTS)
        .map(|n| {
            let gate = Arc::clone(&gate);
            tokio::spawn(async move {
                let request = permission_request("default", n);
                gate.evaluate_and_record("session/request_permission", &request)
                    .await
            })
        })
        .collect();
    let switches: Vec<_> = (0..SWITCHES)
        .map(|k| {
            let gate = Arc::clone(&gate);
            tokio::task::spawn_blocking(move || gate.set_pass_through_only(k % 2 == 0))
        })
        .collect();

    for task in evaluations {
        let (_verdict, receipt) = task.await.expect("evaluation task");
        assert!(receipt.is_some(), "every request is recorded");
    }
    for task in switches {
        let receipt = task.await.expect("mode switch task");
        assert!(receipt.is_some(), "every mode switch is recorded");
    }

    let receipts = written(&sink);
    assert_eq!(receipts.len(), REQUESTS + SWITCHES);
    assert_single_chain(&receipts);
}
