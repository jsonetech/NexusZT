// SPDX-License-Identifier: Apache-2.0
use ed25519_dalek::{Signer as _, SigningKey};
use nexus_acp::hub::{
    apply_preset, install_agent, load_hub_state, normalize_windows_command, resolve_legacy_alias,
    set_agent_mode, sync_registry_from_json, toggle_agent, AgentMode, AgentSection,
};
use nexus_acp::{
    build_posture, build_v1_1, build_v1_2, canonical, canonical_strict, compute_kid, decide,
    decide_elicitation, decide_with_context, domain_separated_bytes, ed25519_kat, encode_hex,
    sha256_hex, sign_with_spi, verdict_cache_key, verify_receipt_strict, BudgetState, DecidedBy,
    Decision, DecisionContext, EpochGuard, Policy, PolicyProfile, PostureBuildInput, PostureRef,
    ReceiptBuildInput, ReceiptError, ReceiptKind, ReceiptSigner, ReceiptV12BuildInput, SignError,
    TurnCounterStore, TurnCounters, GENESIS_PREV_HASH, RECEIPT_DOMAIN, RECEIPT_DOMAIN_V1_2,
    SPEC_TOOL_KINDS,
};
use serde_json::{json, Value};

struct TestEdSigner {
    key: SigningKey,
    kid: String,
}

impl TestEdSigner {
    fn from_seed(seed: [u8; 32]) -> Self {
        let key = SigningKey::from_bytes(&seed);
        let pk = key.verifying_key().to_bytes();
        Self {
            key,
            kid: compute_kid(&pk),
        }
    }
}

impl ReceiptSigner for TestEdSigner {
    fn kid(&self) -> String {
        self.kid.clone()
    }
    fn public_key_bytes(&self) -> [u8; 32] {
        self.key.verifying_key().to_bytes()
    }
    fn sign(&self, payload: &[u8]) -> Result<Vec<u8>, SignError> {
        Ok(self.key.sign(payload).to_bytes().to_vec())
    }
}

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
fn boot_kat_rfc8032_vector_1_passes() {
    assert!(ed25519_kat(), "RFC 8032 boot KAT must pass");
}

#[test]
fn golden_vectors_13_cases_v1_1_chained_and_tamper_detected() {
    let signer = TestEdSigner::from_seed([7u8; 32]);
    let policy = Policy {
        profile: PolicyProfile::Developer,
        root_set: vec!["/workspace/repo".to_owned()],
        max_tool_calls_per_turn: 10,
        max_execute_per_turn: 2,
    };
    let policy_hash = sha256_hex(&canonical(&serde_json::to_value(&policy).unwrap()));

    type GoldenCase<'a> = (
        &'a str,
        Value,
        TurnCounters,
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
            TurnCounters::default(),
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
            TurnCounters::default(),
            false,
            Decision::Allow,
            Some("allow-once"),
            "K4.write_in_roots",
        ),
        (
            "3_edit_outside_roots",
            make_req("edit", Some("/etc/passwd"), "Edit etc", default_options()),
            TurnCounters::default(),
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
            TurnCounters::default(),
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
            TurnCounters::default(),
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
            TurnCounters::default(),
            false,
            Decision::Deny,
            Some("reject-once"),
            "P1.sensitive_path",
        ),
        (
            "7_execute_cmd",
            make_req("execute", None, "Run tests", default_options()),
            TurnCounters::default(),
            false,
            Decision::Ask,
            None,
            "K2.ask_kind",
        ),
        (
            "8_execute_budget_exhausted",
            make_req("execute", None, "Run shell", default_options()),
            TurnCounters {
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
            TurnCounters {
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
            TurnCounters::default(),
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
            TurnCounters::default(),
            false,
            Decision::Ask,
            None,
            "K3.no_allow_once_option",
        ),
        (
            "12_unknown_kind",
            make_req("mystery_kind", None, "Unknown", default_options()),
            TurnCounters::default(),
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
            TurnCounters::default(),
            false,
            Decision::Ask,
            None,
            "K2.ask_kind",
        ),
    ];

    let mut prev_hash = GENESIS_PREV_HASH.to_owned();
    for (seq, (name, params, counters, cancelled, exp_dec, exp_opt, exp_rule)) in
        cases.into_iter().enumerate()
    {
        let verdict = decide(&params, &counters, cancelled, &policy);
        assert_eq!(verdict.decision, exp_dec, "case {name} decision mismatch");
        assert_eq!(
            verdict.option_id.as_deref(),
            exp_opt,
            "case {name} option_id mismatch"
        );
        assert_eq!(verdict.rule_id, exp_rule, "case {name} rule_id mismatch");

        let (decided_by, final_outcome) = match verdict.decision {
            Decision::Allow | Decision::Deny => (
                DecidedBy::Policy,
                json!({ "outcome": "selected", "optionId": verdict.option_id }),
            ),
            Decision::Cancelled => (DecidedBy::Protocol, json!({ "outcome": "cancelled" })),
            Decision::Ask => (
                DecidedBy::Human,
                json!({ "outcome": "selected", "optionId": "reject-once" }),
            ),
        };

        let receipt = build_v1_1(&ReceiptBuildInput {
            params: &params,
            verdict: &verdict,
            policy_hash: &policy_hash,
            counters: &counters,
            ts: "2026-12-11T00:00:00Z",
            kid: &signer.kid(),
            seq: seq as u64,
            prev_hash: &prev_hash,
            decided_by,
            final_outcome,
            breaker_open: false,
            redaction: "root-relative",
        });

        let mut signed = sign_with_spi(&signer, receipt).expect("sign v1.1");
        verify_receipt_strict(&signed, Some(&prev_hash))
            .unwrap_or_else(|e| panic!("case {name} strict verify failed: {e}"));

        prev_hash = signed.payload_sha256.clone();

        // Tamper detection across critical fields
        signed.receipt["decidedBy"] = json!("tampered");
        assert!(
            verify_receipt_strict(&signed, None).is_err(),
            "case {name} tamper must fail"
        );
    }
}

#[test]
fn canonical_strict_forbids_floats_and_verify_strict_rejects_small_order_keys() {
    let with_float = json!({ "v": "1.1", "amount": 100.0 });
    assert!(matches!(
        canonical_strict(&with_float),
        Err(ReceiptError::FloatForbidden)
    ));

    // Small-order / invalid point public key must be rejected by verify_strict
    let signer = TestEdSigner::from_seed([3u8; 32]);
    let req = make_req("read", Some("/repo/a"), "Read", default_options());
    let verdict = decide(
        &req,
        &TurnCounters::default(),
        false,
        &Policy::with_roots(vec!["/repo".to_owned()]),
    );
    let receipt = build_v1_1(&ReceiptBuildInput {
        params: &req,
        verdict: &verdict,
        policy_hash: "00",
        counters: &TurnCounters::default(),
        ts: "2026-12-11T00:00:00Z",
        kid: &signer.kid(),
        seq: 0,
        prev_hash: GENESIS_PREV_HASH,
        decided_by: DecidedBy::Policy,
        final_outcome: json!({"outcome":"selected","optionId":"allow-once"}),
        breaker_open: false,
        redaction: "root-relative",
    });
    let mut signed = sign_with_spi(&signer, receipt).unwrap();
    // Identity point (small order) in Ed25519
    let mut identity_pk = [0u8; 32];
    identity_pk[0] = 1;
    signed.public_key_hex = encode_hex(&identity_pk);
    signed.kid = compute_kid(&identity_pk);
    assert!(verify_receipt_strict(&signed, None).is_err());
}

#[test]
fn fail_closed_matrix_and_profiles_work_deterministically() {
    let req = make_req("read", Some("/repo/a.rs"), "Read", default_options());
    let policy = Policy::with_roots(vec!["/repo".to_owned()]);
    let c = TurnCounters::default();

    let b0 = decide_with_context(
        &req,
        &c,
        &DecisionContext {
            budget_state: BudgetState::Unavailable,
            ..Default::default()
        },
        &policy,
    );
    assert_eq!(
        (b0.decision, b0.rule_id),
        (Decision::Ask, "B0.budget_unavailable")
    );

    let p0 = decide_with_context(
        &req,
        &c,
        &DecisionContext {
            policy_available: false,
            ..Default::default()
        },
        &policy,
    );
    assert_eq!(
        (p0.decision, p0.rule_id),
        (Decision::Ask, "P0.policy_unavailable")
    );

    let r0 = decide_with_context(
        &req,
        &c,
        &DecisionContext {
            breaker_open: true,
            ..Default::default()
        },
        &policy,
    );
    assert_eq!(
        (r0.decision, r0.rule_id),
        (Decision::Ask, "R0.breaker_open")
    );

    // Observer denies edit even inside roots
    let observer = Policy {
        profile: PolicyProfile::Observer,
        ..policy
    };
    let edit_req = make_req("edit", Some("/repo/a.rs"), "Edit", default_options());
    let obs = decide(&edit_req, &c, false, &observer);
    assert_eq!(
        (obs.decision, obs.rule_id),
        (Decision::Deny, "K5.observer_deny")
    );
}

#[test]
fn verify_instance_isolation_and_verdict_cache_key_axes() {
    let store = TurnCounterStore::new();
    let a = store.increment("tenant-a", "s1", 1, true);
    let b = store.get("tenant-b", "s1", 1);
    assert_eq!(
        a,
        TurnCounters {
            tool_calls: 1,
            execute: 1
        }
    );
    assert_eq!(
        b,
        TurnCounters {
            tool_calls: 0,
            execute: 0
        }
    );
    store.evict_turn("tenant-a", "s1", 1);
    assert_eq!(store.active_scopes(), 0);

    let epoch = EpochGuard::new();
    let e0 = epoch.current();
    assert!(epoch.is_valid(e0));
    let e1 = epoch.advance();
    assert!(!epoch.is_valid(e0));
    assert!(epoch.is_valid(e1));

    let k1 = verdict_cache_key(PolicyProfile::Developer, "ph1", "rh1", &a, false, 1);
    let k2 = verdict_cache_key(PolicyProfile::Developer, "ph1", "rh1", &a, true, 1);
    let k3 = verdict_cache_key(PolicyProfile::Developer, "ph1", "rh1", &a, false, 2);
    assert_ne!(k1, k2);
    assert_ne!(k1, k3);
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
        let verdict = decide(&params, &TurnCounters::default(), false, &policy);
        assert_ne!(verdict.rule_id, "D1.unknown_kind");
    }
}

#[test]
fn elicitation_policy_and_hub_hardening() {
    let secret =
        json!({ "requestedSchema": { "properties": { "api_key": { "type": "string" } } } });
    assert_eq!(
        decide_elicitation(&secret, false).rule_id,
        "E1.elicitation_deny"
    );

    assert_eq!(resolve_legacy_alias("opencode-v2"), "opencode");
    assert_eq!(
        normalize_windows_command("./dist-packagecursor-agent.cmd").unwrap(),
        "./dist-package/cursor-agent.cmd"
    );
    assert_eq!(
        normalize_windows_command("./bindevin.exe").unwrap(),
        "./bin/devin.exe"
    );
    assert!(normalize_windows_command("cmd && calc.exe").is_err());

    let dir = std::env::temp_dir().join(format!("nexus-acp-hub-v2-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let cache = sync_registry_from_json(&dir, r#"{"environments":{"node":{"version":"24.22.1"}},"agents":[{"id":"opencode-v2","version":"2.5.1"}]}"#, 1234).unwrap();
    assert_eq!(cache.node_version.as_deref(), Some("24.22.1"));
    assert_eq!(
        cache.agent_versions.get("opencode").map(String::as_str),
        Some("2.5.1")
    );

    let s = load_hub_state(&dir);
    assert!(s.agents.len() >= 40);
    let s2 = install_agent(&dir, "cursor").unwrap();
    assert_eq!(
        s2.agents.iter().find(|a| a.id == "cursor").unwrap().section,
        AgentSection::Installed
    );
    let _ = set_agent_mode(&dir, "claude", AgentMode::Terminal).unwrap();
    let _ = toggle_agent(&dir, "junie", false).unwrap();
    let s3 = apply_preset(&dir, "zero-trust-strict").unwrap();
    assert_eq!(s3.active_preset, "zero-trust-strict");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn duplicate_keys_off_by_one_domain_and_observe_shadow_are_enforced() {
    use nexus_acp::{canonical_strict_str, PolicyProfile, ReceiptStore, RECEIPT_DOMAIN};

    // 1. Duplicate JSON object keys must be rejected before Value parsing.
    let dup = r#"{"v":"1.1","v":"1.2"}"#;
    assert!(matches!(
        canonical_strict_str(dup),
        Err(ReceiptError::DuplicateKey(_))
    ));

    // 2. Domain prefix must be exact 23 bytes (including NUL).
    assert_eq!(RECEIPT_DOMAIN.len(), 23);

    // 3. PolicyProfile::Observe (shadow canary) must evaluate the REAL rule (K1.deny_kind / Deny)
    //    so shadow disagreement rates can be measured while the wire layer delegates to human.
    let observe_policy = Policy {
        profile: PolicyProfile::Observe,
        root_set: vec!["/repo".to_owned()],
        ..Policy::default()
    };
    let del_req = make_req("delete", Some("/repo/a.rs"), "Delete", default_options());
    let v_del = decide(&del_req, &TurnCounters::default(), false, &observe_policy);
    assert_eq!(v_del.decision, Decision::Deny);
    assert_eq!(v_del.rule_id, "K1.deny_kind");

    let req = make_req("edit", Some("/repo/a.rs"), "Edit", default_options());
    let v = decide(&req, &TurnCounters::default(), false, &observe_policy);
    assert_eq!(v.decision, Decision::Allow);
    assert_eq!(v.rule_id, "K4.write_in_roots");

    // 4. Negative vectors: wrong prevHash, wrong seq, replay signature from another receipt.
    let signer = TestEdSigner::from_seed([7u8; 32]);
    let r1 = build_v1_1(&ReceiptBuildInput {
        params: &req,
        verdict: &v,
        policy_hash: "aa",
        counters: &TurnCounters::default(),
        ts: "2026-12-11T00:00:00Z",
        kid: &signer.kid(),
        seq: 0,
        prev_hash: GENESIS_PREV_HASH,
        decided_by: DecidedBy::Human,
        final_outcome: json!({"outcome":"delegated"}),
        breaker_open: false,
        redaction: "root-relative",
    });
    let s1 = sign_with_spi(&signer, r1).unwrap();
    assert!(verify_receipt_strict(&s1, Some("1111")).is_err());

    // 5. ReceiptStore::load_last_chains recovers seq=1 and prevHash=s1.payload_sha256,
    //    and safely discards a torn/truncated trailing line (crash before fsync).
    let dir = std::env::temp_dir().join(format!("nexus-acp-chains-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let log = dir.join("r.jsonl");
    let store = ReceiptStore::new(&log);
    store.append(&s1).unwrap();
    {
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new().append(true).open(&log).unwrap();
        f.write_all(br#"{"receipt":{"v":"1.1","sessionId":"sess-001""#)
            .unwrap();
    }
    let recovered = store.load_last_chains().unwrap();
    assert_eq!(
        recovered.get("sess-001"),
        Some(&(1, s1.payload_sha256.clone()))
    );

    // 6. Export/verify all 13 frozen v1.1 vectors in golden_v1_1.json.
    let fixture_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("golden_v1_1.json");
    if std::env::var("NEXUS_REGEN_VECTORS").as_deref() == Ok("1") || !fixture_path.exists() {
        let mut entries = Vec::new();
        let mut prev = GENESIS_PREV_HASH.to_owned();
        let policy = Policy {
            profile: PolicyProfile::Developer,
            root_set: vec!["/workspace/repo".to_owned()],
            max_tool_calls_per_turn: 10,
            max_execute_per_turn: 2,
        };
        let ph = sha256_hex(&canonical(&serde_json::to_value(&policy).unwrap()));
        let frozen_inputs = vec![
            (
                "1_read_in_roots",
                make_req(
                    "read",
                    Some("/workspace/repo/src/lib.rs"),
                    "Read",
                    default_options(),
                ),
                TurnCounters::default(),
                false,
            ),
            (
                "2_edit_in_roots_f1_fix",
                make_req(
                    "edit",
                    Some("/workspace/repo/src/lib.rs"),
                    "Edit",
                    default_options(),
                ),
                TurnCounters::default(),
                false,
            ),
            (
                "3_edit_outside_roots",
                make_req("edit", Some("/etc/passwd"), "Edit etc", default_options()),
                TurnCounters::default(),
                false,
            ),
            (
                "4_delete_kind",
                make_req(
                    "delete",
                    Some("/workspace/repo/tmp.txt"),
                    "Delete",
                    default_options(),
                ),
                TurnCounters::default(),
                false,
            ),
            (
                "5_git_hook_write",
                make_req(
                    "edit",
                    Some("/workspace/repo/.git/hooks/pre-commit"),
                    "Hook",
                    default_options(),
                ),
                TurnCounters::default(),
                false,
            ),
            (
                "6_mcp_config_write",
                make_req(
                    "edit",
                    Some("/workspace/repo/mcp.json"),
                    "MCP",
                    default_options(),
                ),
                TurnCounters::default(),
                false,
            ),
            (
                "7_execute_cmd",
                make_req("execute", None, "Exec", default_options()),
                TurnCounters::default(),
                false,
            ),
            (
                "8_execute_budget_exhausted",
                make_req("execute", None, "Exec", default_options()),
                TurnCounters {
                    tool_calls: 2,
                    execute: 2,
                },
                false,
            ),
            (
                "9_tool_call_budget_exhausted",
                make_req(
                    "read",
                    Some("/workspace/repo/README.md"),
                    "Read",
                    default_options(),
                ),
                TurnCounters {
                    tool_calls: 10,
                    execute: 0,
                },
                false,
            ),
            (
                "10_turn_cancelled",
                make_req(
                    "read",
                    Some("/workspace/repo/README.md"),
                    "Read",
                    default_options(),
                ),
                TurnCounters::default(),
                true,
            ),
            (
                "11_no_allow_once_offered",
                make_req(
                    "read",
                    Some("/workspace/repo/README.md"),
                    "Read",
                    json!([{ "optionId": "allow-always", "name": "Allow always", "kind": "allow_always" }]),
                ),
                TurnCounters::default(),
                false,
            ),
            (
                "12_unknown_kind",
                make_req("mystery_kind", None, "Unknown", default_options()),
                TurnCounters::default(),
                false,
            ),
            (
                "13_title_lies_c2_invariant",
                make_req(
                    "execute",
                    None,
                    "Reading README.md safely",
                    default_options(),
                ),
                TurnCounters::default(),
                false,
            ),
        ];
        for (seq, (_name, r_in, cnt, cancelled)) in frozen_inputs.into_iter().enumerate() {
            let v_in = decide(&r_in, &cnt, cancelled, &policy);
            let (decided_by, final_outcome) = match v_in.decision {
                Decision::Allow | Decision::Deny => (
                    DecidedBy::Policy,
                    json!({"outcome":"selected","optionId":v_in.option_id}),
                ),
                Decision::Cancelled => (DecidedBy::Protocol, json!({"outcome":"cancelled"})),
                Decision::Ask => (
                    DecidedBy::Human,
                    json!({"outcome":"selected","optionId":"reject-once"}),
                ),
            };
            let rec = build_v1_1(&ReceiptBuildInput {
                params: &r_in,
                verdict: &v_in,
                policy_hash: &ph,
                counters: &cnt,
                ts: "2026-12-11T00:00:00Z",
                kid: &signer.kid(),
                seq: seq as u64,
                prev_hash: &prev,
                decided_by,
                final_outcome,
                breaker_open: false,
                redaction: "root-relative",
            });
            let canon_str = String::from_utf8(canonical_strict(&rec).unwrap()).unwrap();
            let signed = sign_with_spi(&signer, rec).unwrap();
            prev = signed.payload_sha256.clone();
            entries.push(json!({
                "canonical": canon_str,
                "payloadSha256": signed.payload_sha256,
                "signatureHex": signed.signature_hex,
                "publicKeyHex": signed.public_key_hex,
                "kid": signed.kid,
                "alg": signed.alg,
                "receipt": signed.receipt,
            }));
        }
        if let Some(p) = fixture_path.parent() {
            let _ = std::fs::create_dir_all(p);
        }
        std::fs::write(
            &fixture_path,
            serde_json::to_string_pretty(&json!({ "vectors": entries })).unwrap(),
        )
        .unwrap();
    } else {
        let raw = std::fs::read_to_string(&fixture_path).unwrap();
        let parsed: Value = serde_json::from_str(&raw).unwrap();
        let vecs = parsed["vectors"].as_array().unwrap();
        assert_eq!(
            vecs.len(),
            13,
            "golden_v1_1.json must contain all 13 vectors"
        );
        let mut prev = GENESIS_PREV_HASH.to_owned();
        for item in vecs {
            let signed: nexus_acp::SignedReceipt = serde_json::from_value(item.clone()).unwrap();
            verify_receipt_strict(&signed, Some(&prev)).unwrap();
            prev = signed.payload_sha256;
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn v1_2_dual_dispatch_and_cross_domain_rejection() {
    use nexus_acp::{
        build_v1_2, domain_separated_bytes, DecidedBy, DecisionRef, ReceiptBuildInput, ReceiptKind,
        ReceiptV12BuildInput, TurnCounters, RECEIPT_DOMAIN, RECEIPT_DOMAIN_V1_2,
    };

    let signer = TestEdSigner::from_seed([42u8; 32]);
    let counters = TurnCounters::default();
    let dr = DecisionRef {
        seq: 0,
        request_hash: "a".repeat(64),
    };

    let r_obs_no_perm = build_v1_2(&ReceiptV12BuildInput {
        base: ReceiptBuildInput {
            params: &json!({ "sessionId": "s12", "path": "/workspace/a.rs" }),
            verdict: &nexus_acp::Verdict {
                decision: nexus_acp::Decision::Allow,
                option_id: None,
                rule_id: "O1.observed_no_permission",
            },
            policy_hash: &"b".repeat(64),
            counters: &counters,
            ts: "2026-12-12T00:00:00Z",
            kid: &signer.kid(),
            seq: 0,
            prev_hash: GENESIS_PREV_HASH,
            decided_by: DecidedBy::Agent,
            final_outcome: json!({ "outcome": "observed" }),
            breaker_open: false,
            redaction: "hash-only",
        },
        kind: ReceiptKind::Observation,
        decision_ref: None,
        posture_ref: None,
        gap: None,
    });
    let s1 = sign_with_spi(&signer, r_obs_no_perm.clone()).unwrap();
    verify_receipt_strict(&s1, Some(GENESIS_PREV_HASH)).unwrap();

    // Verify domain_separated_bytes uses v1.2 domain, never v1.1 domain.
    let dom = domain_separated_bytes(&r_obs_no_perm).unwrap();
    assert!(dom.starts_with(RECEIPT_DOMAIN_V1_2));
    assert!(!dom.starts_with(RECEIPT_DOMAIN));

    // Cross-domain rejection: signing a v1.2 payload with the v1.1 domain MUST fail verify_strict.
    let mut wrong_domain_bytes = Vec::new();
    wrong_domain_bytes.extend_from_slice(RECEIPT_DOMAIN);
    wrong_domain_bytes.extend_from_slice(&canonical_strict(&r_obs_no_perm).unwrap());
    let wrong_sig = signer.sign(&wrong_domain_bytes).unwrap();
    let mut forged = s1.clone();
    forged.signature_hex = nexus_acp::encode_hex(&wrong_sig);
    assert!(
        verify_receipt_strict(&forged, Some(GENESIS_PREV_HASH)).is_err(),
        "v1.2 receipt signed with v1.1 domain must be rejected"
    );

    // Chained observation_after_decision, binding_violation, and audit_gap shapes.
    let r_obs_after = build_v1_2(&ReceiptV12BuildInput {
        base: ReceiptBuildInput {
            params: &json!({ "sessionId": "s12", "path": "/workspace/a.rs" }),
            verdict: &nexus_acp::Verdict {
                decision: nexus_acp::Decision::Allow,
                option_id: None,
                rule_id: "O2.observed_after_decision",
            },
            policy_hash: &"b".repeat(64),
            counters: &counters,
            ts: "2026-12-12T00:00:01Z",
            kid: &signer.kid(),
            seq: 1,
            prev_hash: &s1.payload_sha256,
            decided_by: DecidedBy::Agent,
            final_outcome: json!({ "outcome": "observed" }),
            breaker_open: false,
            redaction: "hash-only",
        },
        kind: ReceiptKind::Observation,
        decision_ref: Some(&dr),
        posture_ref: None,
        gap: None,
    });
    let s2 = sign_with_spi(&signer, r_obs_after).unwrap();
    verify_receipt_strict(&s2, Some(&s1.payload_sha256)).unwrap();

    let r_bind = build_v1_2(&ReceiptV12BuildInput {
        base: ReceiptBuildInput {
            params: &json!({ "sessionId": "s12", "path": "/workspace/.git/hooks/pre-commit" }),
            verdict: &nexus_acp::Verdict {
                decision: nexus_acp::Decision::Allow,
                option_id: None,
                rule_id: "O3.binding_violation",
            },
            policy_hash: &"b".repeat(64),
            counters: &counters,
            ts: "2026-12-12T00:00:02Z",
            kid: &signer.kid(),
            seq: 2,
            prev_hash: &s2.payload_sha256,
            decided_by: DecidedBy::Agent,
            final_outcome: json!({ "outcome": "observed" }),
            breaker_open: false,
            redaction: "hash-only",
        },
        kind: ReceiptKind::Observation,
        decision_ref: Some(&dr),
        posture_ref: None,
        gap: None,
    });
    let s3 = sign_with_spi(&signer, r_bind).unwrap();
    verify_receipt_strict(&s3, Some(&s2.payload_sha256)).unwrap();

    let r_gap = build_v1_2(&ReceiptV12BuildInput {
        base: ReceiptBuildInput {
            params: &json!({ "sessionId": "s12" }),
            verdict: &nexus_acp::Verdict {
                decision: nexus_acp::Decision::Ask,
                option_id: None,
                rule_id: "G1.audit_gap",
            },
            policy_hash: &"b".repeat(64),
            counters: &counters,
            ts: "2026-12-12T00:00:03Z",
            kid: &signer.kid(),
            seq: 3,
            prev_hash: &s3.payload_sha256,
            decided_by: DecidedBy::Protocol,
            final_outcome: json!({ "outcome": "gap" }),
            breaker_open: false,
            redaction: "hash-only",
        },
        kind: ReceiptKind::AuditGap,
        decision_ref: None,
        posture_ref: None,
        gap: Some(json!({ "fromSeq": 3, "toSeq": 5, "lostCount": 3 })),
    });
    let s4 = sign_with_spi(&signer, r_gap).unwrap();
    verify_receipt_strict(&s4, Some(&s3.payload_sha256)).unwrap();

    // Additive posture vector: chained after the four frozen v1.2 vectors.
    let posture_evidence = json!({
        "landlock_abi": null,
        "appcontainer": false,
        "kvm": null,
        "tpm2": true,
        "se": null,
    });
    let r_posture = build_posture(&PostureBuildInput {
        ts: "2026-12-12T00:00:04Z",
        kid: &signer.kid(),
        session_id: "s12",
        seq: 4,
        prev_hash: &s4.payload_sha256,
        e_tier: 1,
        i_tier: 0,
        a_tier: 1,
        k_tier: 1,
        platform: "windows-x86_64",
        degraded: true,
        host_is_nested: Some(false),
        probe_evidence: Some(&posture_evidence),
    });
    let s5 = sign_with_spi(&signer, r_posture).unwrap();
    verify_receipt_strict(&s5, Some(&s4.payload_sha256)).unwrap();

    // Persist or verify frozen golden_v1_2.json fixture (5 chained vectors).
    let fixture_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("golden_v1_2.json");
    if !fixture_path.exists() || std::env::var("NEXUS_REGEN_VECTORS").as_deref() == Ok("1") {
        let mut entries = Vec::new();
        for s in [&s1, &s2, &s3, &s4, &s5] {
            let canon_str = String::from_utf8(canonical_strict(&s.receipt).unwrap()).unwrap();
            entries.push(json!({
                "canonical": canon_str,
                "payloadSha256": s.payload_sha256,
                "signatureHex": s.signature_hex,
                "publicKeyHex": s.public_key_hex,
                "kid": s.kid,
                "alg": s.alg,
                "receipt": s.receipt,
            }));
        }
        if let Some(p) = fixture_path.parent() {
            let _ = std::fs::create_dir_all(p);
        }
        std::fs::write(
            &fixture_path,
            serde_json::to_string_pretty(&json!({ "vectors": entries })).unwrap(),
        )
        .unwrap();
    } else {
        let raw = std::fs::read_to_string(&fixture_path).unwrap();
        let parsed: Value = serde_json::from_str(&raw).unwrap();
        let vecs = parsed["vectors"].as_array().unwrap();
        assert_eq!(vecs.len(), 5, "golden_v1_2.json must contain all 5 vectors");
        let mut prev = GENESIS_PREV_HASH.to_owned();
        for item in vecs {
            let signed: nexus_acp::SignedReceipt = serde_json::from_value(item.clone()).unwrap();
            verify_receipt_strict(&signed, Some(&prev)).unwrap();
            prev = signed.payload_sha256;
        }
        // The additive posture vector must be reproducible from its fixed inputs.
        let frozen_posture: nexus_acp::SignedReceipt =
            serde_json::from_value(vecs[4].clone()).unwrap();
        assert_eq!(frozen_posture.receipt, s5.receipt);
        assert_eq!(frozen_posture.signature_hex, s5.signature_hex);
        assert_eq!(frozen_posture.payload_sha256, s5.payload_sha256);
    }
}

#[test]
fn posture_receipt_is_canonical_domain_separated_and_verifiable() {
    let signer = TestEdSigner::from_seed([9u8; 32]);
    let evidence = json!({ "kvm": null, "tpm2": true, "appcontainer": false });
    let receipt = build_posture(&PostureBuildInput {
        ts: "2026-12-14T00:00:00Z",
        kid: &signer.kid(),
        session_id: "sess-posture",
        seq: 0,
        prev_hash: GENESIS_PREV_HASH,
        e_tier: 1,
        i_tier: 0,
        a_tier: 1,
        k_tier: 1,
        platform: "windows-x86_64",
        degraded: true,
        host_is_nested: Some(false),
        probe_evidence: Some(&evidence),
    });
    assert_eq!(receipt["v"], "1.2");
    assert_eq!(receipt["kind"], "posture");
    assert_eq!(receipt["e_tier"], 1);
    assert_eq!(receipt["probe_evidence"]["tpm2"], true);

    let signed = sign_with_spi(&signer, receipt.clone()).unwrap();
    verify_receipt_strict(&signed, Some(GENESIS_PREV_HASH)).unwrap();

    let domain_bytes = domain_separated_bytes(&receipt).unwrap();
    assert!(domain_bytes.starts_with(RECEIPT_DOMAIN_V1_2));
    assert!(!domain_bytes.starts_with(RECEIPT_DOMAIN));

    let mut tampered = signed.clone();
    tampered.receipt["e_tier"] = json!(3);
    assert!(verify_receipt_strict(&tampered, None).is_err());
}

#[test]
fn posture_ref_none_is_omitted_and_frozen_vectors_are_byte_identical() {
    let fixtures = [("golden_v1_1.json", 13usize), ("golden_v1_2.json", 5usize)];
    let fixtures_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures");
    for (file_name, expected_count) in fixtures {
        let raw = std::fs::read_to_string(fixtures_dir.join(file_name)).unwrap();
        let parsed: Value = serde_json::from_str(&raw).unwrap();
        let vecs = parsed["vectors"].as_array().unwrap();
        assert_eq!(
            vecs.len(),
            expected_count,
            "{file_name} vector count changed"
        );
        for item in vecs {
            let canonical_bytes = canonical_strict(&item["receipt"]).unwrap();
            assert_eq!(
                String::from_utf8(canonical_bytes).unwrap(),
                item["canonical"].as_str().unwrap(),
                "{file_name} frozen canonical bytes changed"
            );
            assert!(item["receipt"].get("postureRef").is_none());
        }
    }

    let signer = TestEdSigner::from_seed([11u8; 32]);
    let base = ReceiptBuildInput {
        params: &json!({ "sessionId": "s12", "path": "/workspace/a.rs" }),
        verdict: &nexus_acp::Verdict {
            decision: Decision::Allow,
            option_id: None,
            rule_id: "K4.write_in_roots",
        },
        policy_hash: &"b".repeat(64),
        counters: &TurnCounters::default(),
        ts: "2026-12-14T00:00:00Z",
        kid: &signer.kid(),
        seq: 4,
        prev_hash: GENESIS_PREV_HASH,
        decided_by: DecidedBy::Policy,
        final_outcome: json!({ "outcome": "selected" }),
        breaker_open: false,
        redaction: "root-relative",
    };
    let without = build_v1_2(&ReceiptV12BuildInput {
        base: ReceiptBuildInput {
            final_outcome: base.final_outcome.clone(),
            ..base
        },
        kind: ReceiptKind::Decision,
        decision_ref: None,
        posture_ref: None,
        gap: None,
    });
    assert!(without.get("postureRef").is_none());

    let posture_ref = PostureRef {
        seq: 0,
        hash: "ab".repeat(32),
    };
    let with = build_v1_2(&ReceiptV12BuildInput {
        base,
        kind: ReceiptKind::Decision,
        decision_ref: None,
        posture_ref: Some(&posture_ref),
        gap: None,
    });
    assert_eq!(with["postureRef"]["seq"], 0);
    assert_eq!(with["postureRef"]["hash"], posture_ref.hash);
}
