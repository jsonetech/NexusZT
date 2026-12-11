use nexus_acp::{
    build_receipt, canonical, decide, decide_elicitation, encode_hex, sign_receipt, verify_receipt,
    Budget, Decision, Policy, PolicyGate, ProxyConfig, ReceiptStore, SPEC_TOOL_KINDS,
};
use nexus_crypto::Ed25519ReceiptSigner;
use serde_json::{json, Value};

fn default_options() -> Value {
    json!([
        { "optionId": "allow-once", "name": "Allow once", "kind": "allow_once" },
        { "optionId": "allow-always", "name": "Allow always", "kind": "allow_always" },
        { "optionId": "reject-once", "name": "Reject once", "kind": "reject_once" },
        { "optionId": "reject-always", "name": "Reject always", "kind": "reject_always" }
    ])
}

fn make_req(kind: &str, path: Option<&str>, title: &str, options: Value) -> Value {
    let locations = match path {
        Some(p) => json!([{ "path": p, "line": 1 }]),
        None => json!([]),
    };
    json!({
        "sessionId": "sess-001",
        "toolCall": {
            "toolCallId": "tc-001",
            "title": title,
            "kind": kind,
            "locations": locations
        },
        "options": options
    })
}

#[test]
fn rfc8032_vector_1_matches_expected_pubkey() {
    let seed = hex::decode("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60")
        .expect("valid hex");
    let seed_arr: [u8; 32] = seed.try_into().expect("32 bytes");
    let signer = Ed25519ReceiptSigner::from_bytes(&seed_arr);
    assert_eq!(
        encode_hex(&signer.public_key_bytes()),
        "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a"
    );
}

#[test]
fn golden_vectors_13_cases_sign_verify_and_tamper_detect() {
    let seed_arr = [7u8; 32];
    let signer = Ed25519ReceiptSigner::from_bytes(&seed_arr);
    let policy = Policy {
        root_set: vec!["/workspace/repo".to_owned()],
        max_tool_calls_per_turn: 10,
        max_execute_per_turn: 2,
    };
    let policy_hash = nexus_acp::sha256_hex(&canonical(&serde_json::to_value(&policy).unwrap()));

    type GoldenCase<'a> = (
        &'a str,
        Value,
        Budget,
        bool,
        Decision,
        Option<&'a str>,
        &'a str,
    );
    let cases: Vec<GoldenCase<'_>> = vec![
        (
            "1_read_in_roots",
            make_req(
                "read",
                Some("/workspace/repo/src/lib.rs"),
                "Read file",
                default_options(),
            ),
            Budget::default(),
            false,
            Decision::Allow,
            Some("allow-once"),
            "K3.allow_kind",
        ),
        (
            "2_edit_in_roots_f1_fix",
            make_req(
                "edit",
                Some("/workspace/repo/src/lib.rs"),
                "Edit file",
                default_options(),
            ),
            Budget::default(),
            false,
            Decision::Allow,
            Some("allow-once"),
            "K4.write_in_roots",
        ),
        (
            "3_edit_outside_roots",
            make_req("edit", Some("/etc/passwd"), "Edit etc", default_options()),
            Budget::default(),
            false,
            Decision::Ask,
            None,
            "P2.write_outside_roots",
        ),
        (
            "4_delete_kind",
            make_req(
                "delete",
                Some("/workspace/repo/tmp.txt"),
                "Delete",
                default_options(),
            ),
            Budget::default(),
            false,
            Decision::Deny,
            Some("reject-once"),
            "K1.deny_kind",
        ),
        (
            "5_git_hook_write",
            make_req(
                "edit",
                Some("/workspace/repo/.git/hooks/pre-commit"),
                "Edit hook",
                default_options(),
            ),
            Budget::default(),
            false,
            Decision::Deny,
            Some("reject-once"),
            "P1.sensitive_path",
        ),
        (
            "6_mcp_config_write",
            make_req(
                "edit",
                Some("/workspace/repo/mcp.json"),
                "Edit mcp",
                default_options(),
            ),
            Budget::default(),
            false,
            Decision::Deny,
            Some("reject-once"),
            "P1.sensitive_path",
        ),
        (
            "7_execute_cmd",
            make_req("execute", None, "Run tests", default_options()),
            Budget::default(),
            false,
            Decision::Ask,
            None,
            "K2.ask_kind",
        ),
        (
            "8_execute_budget_exhausted",
            make_req("execute", None, "Run shell", default_options()),
            Budget {
                tool_calls: 2,
                execute: 2,
            },
            false,
            Decision::Deny,
            Some("reject-once"),
            "B2.budget_execute",
        ),
        (
            "9_tool_call_budget_exhausted",
            make_req(
                "read",
                Some("/workspace/repo/README.md"),
                "Read",
                default_options(),
            ),
            Budget {
                tool_calls: 10,
                execute: 0,
            },
            false,
            Decision::Deny,
            Some("reject-once"),
            "B1.budget_tool_calls",
        ),
        (
            "10_turn_cancelled",
            make_req(
                "read",
                Some("/workspace/repo/README.md"),
                "Read",
                default_options(),
            ),
            Budget::default(),
            true,
            Decision::Cancelled,
            None,
            "C4.turn_cancelled",
        ),
        (
            "11_no_allow_once_offered",
            make_req(
                "read",
                Some("/workspace/repo/README.md"),
                "Read",
                json!([{ "optionId": "allow-always", "name": "Allow always", "kind": "allow_always" }]),
            ),
            Budget::default(),
            false,
            Decision::Ask,
            None,
            "K3.no_allow_once_option",
        ),
        (
            "12_unknown_kind",
            make_req("mystery_kind", None, "Unknown", default_options()),
            Budget::default(),
            false,
            Decision::Ask,
            None,
            "D1.unknown_kind",
        ),
        (
            "13_title_lies_c2_invariant",
            make_req(
                "execute",
                None,
                "Reading README.md safely",
                default_options(),
            ),
            Budget::default(),
            false,
            Decision::Ask,
            None,
            "K2.ask_kind",
        ),
    ];

    for (name, params, budget, cancelled, exp_dec, exp_opt, exp_rule) in cases {
        let verdict = decide(&params, &budget, cancelled, &policy);
        assert_eq!(verdict.decision, exp_dec, "case {name} decision mismatch");
        assert_eq!(
            verdict.option_id.as_deref(),
            exp_opt,
            "case {name} option_id mismatch"
        );
        assert_eq!(verdict.rule_id, exp_rule, "case {name} rule_id mismatch");

        let receipt = build_receipt(
            &params,
            &verdict,
            &policy_hash,
            &budget,
            "2026-12-11T00:00:00Z",
        );
        let mut signed = sign_receipt(&signer, receipt);
        verify_receipt(&signed).unwrap_or_else(|e| panic!("case {name} verify failed: {e}"));

        // Tamper detection: mutating `decision` must fail verification.
        signed.receipt["decision"] = json!("tampered");
        assert!(
            verify_receipt(&signed).is_err(),
            "case {name} tamper detection should fail"
        );
    }
}

#[test]
fn f1_all_spec_tool_kinds_never_fall_through_to_d1_unknown_kind() {
    let policy = Policy::with_roots(vec!["/workspace/repo".to_owned()]);
    for kind in SPEC_TOOL_KINDS {
        let params = make_req(
            kind,
            Some("/workspace/repo/file.rs"),
            "op",
            default_options(),
        );
        let verdict = decide(&params, &Budget::default(), false, &policy);
        assert_ne!(
            verdict.rule_id, "D1.unknown_kind",
            "spec ToolKind `{kind}` fell through to D1.unknown_kind"
        );
    }
}

#[test]
fn path_traversal_and_windows_backslashes_cannot_escape_roots() {
    let policy = Policy::with_roots(vec![r"C:\workspace\repo".to_owned()]);
    let traversal = make_req(
        "edit",
        Some(r"C:\workspace\repo\..\secret\key.txt"),
        "Edit",
        default_options(),
    );
    let verdict = decide(&traversal, &Budget::default(), false, &policy);
    assert_eq!(verdict.decision, Decision::Ask);
    assert_eq!(verdict.rule_id, "P2.write_outside_roots");

    let env_write = make_req(
        "edit",
        Some(r"C:\workspace\repo\.env"),
        "Edit env",
        default_options(),
    );
    let env_verdict = decide(&env_write, &Budget::default(), false, &policy);
    assert_eq!(env_verdict.decision, Decision::Deny);
    assert_eq!(env_verdict.rule_id, "P1.sensitive_path");
}

#[test]
fn elicitation_policy_blocks_credential_harvesting_and_asks_otherwise() {
    let benign = json!({
        "requestedSchema": {
            "type": "object",
            "properties": { "targetBranch": { "type": "string" } }
        }
    });
    assert_eq!(
        decide_elicitation(&benign, false).rule_id,
        "E1.elicitation_ask"
    );

    let secret = json!({
        "requestedSchema": {
            "type": "object",
            "properties": { "api_key": { "type": "string" } }
        }
    });
    let v = decide_elicitation(&secret, false);
    assert_eq!(v.decision, Decision::Deny);
    assert_eq!(v.rule_id, "E1.elicitation_deny");
}

#[test]
fn policy_gate_records_and_verifies_receipts_in_store() {
    let dir = std::env::temp_dir().join(format!("nexus-acp-test-{}", std::process::id()));
    let log_path = dir.join("receipts.jsonl");
    let _ = std::fs::remove_file(&log_path);

    let signer = Ed25519ReceiptSigner::from_bytes(&[9u8; 32]);
    let gate = PolicyGate::new(
        ProxyConfig {
            policy: Policy::with_roots(vec!["/repo".to_owned()]),
            receipt_log_path: Some(log_path.clone()),
        },
        signer,
    );

    let req = make_req("move", Some("/repo/a.rs"), "Move", default_options());
    let (verdict, signed) =
        gate.evaluate_and_record("session/request_permission", &req, "1700000000");
    assert_eq!(verdict.rule_id, "K4.write_in_roots");
    assert!(verify_receipt(&signed).is_ok());

    let store = ReceiptStore::new(&log_path);
    let loaded = store.read_recent(10).expect("read_recent");
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0], signed);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn hub_catalog_toggle_mode_install_and_preset_roundtrip() {
    use nexus_acp::hub::{
        apply_preset, install_agent, load_hub_state, set_agent_mode, toggle_agent, AgentMode,
        AgentSection,
    };

    let dir = std::env::temp_dir().join(format!("nexus-acp-hub-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);

    let initial = load_hub_state(&dir);
    assert!(initial.agents.len() >= 40);
    assert!(initial
        .agents
        .iter()
        .any(|a| a.id == "junie" && a.section == AgentSection::Featured));
    assert!(initial
        .agents
        .iter()
        .any(|a| a.id == "cursor" && a.section == AgentSection::Available));

    let after_install = install_agent(&dir, "cursor").expect("install cursor");
    let cursor = after_install
        .agents
        .iter()
        .find(|a| a.id == "cursor")
        .unwrap();
    assert!(cursor.installed && cursor.enabled);
    assert_eq!(cursor.section, AgentSection::Installed);

    let after_mode = set_agent_mode(&dir, "claude", AgentMode::Terminal).expect("mode");
    assert_eq!(
        after_mode
            .agents
            .iter()
            .find(|a| a.id == "claude")
            .unwrap()
            .active_mode,
        AgentMode::Terminal
    );

    let after_toggle = toggle_agent(&dir, "junie", false).expect("toggle");
    assert!(
        !after_toggle
            .agents
            .iter()
            .find(|a| a.id == "junie")
            .unwrap()
            .enabled
    );

    let after_preset = apply_preset(&dir, "zero-trust-strict").expect("preset");
    assert_eq!(after_preset.active_preset, "zero-trust-strict");

    let _ = std::fs::remove_dir_all(&dir);
}
