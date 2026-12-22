//! Differential tests: every MCP tool must return the same verdict as the
//! `nexus-acp` function it wraps, on the golden vectors and on a table of
//! valid/invalid inputs.

use nexus_acp::merkle::{
    consistency_proof, inclusion_proof, leaf_hash_bytes, merkle_root, verify_consistency,
    verify_inclusion,
};
use nexus_acp::receipt::{verify_receipt_strict, SignedReceipt};
use nexus_acp::verify_policy::{
    verify_with_mode, AlgorithmId, CheckpointV2, SignatureSlot, VerifyMode, VerifyPolicy,
};
use nexus_mcp::verify::{AttestationVerdict, CheckpointVerdict, Decision};
use nexus_mcp::{
    NexusMcp, VerifyAttestationRequest, VerifyCheckpointRequest, VerifyConsistencyRequest,
    VerifyInclusionRequest, VerifyModeArg,
};
use rmcp::handler::server::wrapper::Parameters;
use serde_json::{json, Value};

fn golden(raw: &str) -> Vec<Value> {
    let parsed: Value = serde_json::from_str(raw).expect("golden fixture is JSON");
    parsed["vectors"].as_array().expect("vectors array").clone()
}

fn signed_from_vector(vector: &Value) -> SignedReceipt {
    serde_json::from_value(json!({
        "receipt": vector["receipt"],
        "payloadSha256": vector["payloadSha256"],
        "signatureHex": vector["signatureHex"],
        "publicKeyHex": vector["publicKeyHex"],
        "kid": vector["kid"],
        "alg": vector["alg"],
    }))
    .expect("golden vector is a SignedReceipt")
}

fn call_attestation(
    server: &NexusMcp,
    attestation: Value,
    expected_prev_hash: Option<String>,
) -> AttestationVerdict {
    server
        .verify_attestation(Parameters(VerifyAttestationRequest {
            attestation,
            expected_prev_hash,
        }))
        .0
}

fn parsed_receipt(attestation: &Value) -> Option<SignedReceipt> {
    let parsed = match attestation {
        Value::String(raw) => serde_json::from_str::<Value>(raw).ok()?,
        value => value.clone(),
    };
    serde_json::from_value(parsed).ok()
}

#[test]
fn attestation_tool_matches_nexus_acp_on_golden_vectors() {
    let server = NexusMcp::new();
    let mut checked = 0;
    for raw in [
        include_str!("../../nexus-acp/tests/fixtures/golden_v1_1.json"),
        include_str!("../../nexus-acp/tests/fixtures/golden_v1_2.json"),
    ] {
        let mut previous = nexus_acp::GENESIS_PREV_HASH.to_owned();
        for vector in golden(raw) {
            let signed = signed_from_vector(&vector);
            for expected_prev in [None, Some(previous.clone())] {
                let direct = verify_receipt_strict(&signed, expected_prev.as_deref());
                let tool = call_attestation(
                    &server,
                    serde_json::to_value(&signed).expect("signed receipt is JSON"),
                    expected_prev,
                );
                assert_eq!(tool.valid, direct.is_ok());
                match &direct {
                    Ok(()) => assert_eq!(tool.code, "ok"),
                    Err(error) => {
                        assert_eq!(tool.error.as_deref(), Some(error.to_string().as_str()));
                    }
                }
                assert_eq!(tool.kid.as_deref(), Some(signed.kid.as_str()));
                assert_eq!(
                    tool.payload_sha256.as_deref(),
                    Some(signed.payload_sha256.as_str())
                );
                checked += 1;
            }
            previous = signed.payload_sha256;
        }
    }
    assert_eq!(checked, (13 + 5) * 2, "every golden vector, twice");
}

#[test]
fn attestation_tool_matches_nexus_acp_on_differential_table() {
    let server = NexusMcp::new();
    let vectors = golden(include_str!(
        "../../nexus-acp/tests/fixtures/golden_v1_1.json"
    ));
    let base = signed_from_vector(&vectors[0]);
    let valid = serde_json::to_value(&base).expect("signed receipt is JSON");

    let mut tampered_receipt = valid.clone();
    tampered_receipt["receipt"]["ruleId"] = json!("K1.tampered");

    let mut tampered_payload = valid.clone();
    tampered_payload["payloadSha256"] = json!("00".repeat(32));

    let mut tampered_signature = valid.clone();
    tampered_signature["signatureHex"] = json!("00".repeat(64));

    let mut tampered_key = valid.clone();
    tampered_key["publicKeyHex"] = json!("11".repeat(32));

    let mut unknown_algorithm = valid.clone();
    unknown_algorithm["alg"] = json!("ML-DSA-65");

    let mut wrong_kid = valid.clone();
    wrong_kid["kid"] = json!("0000000000000000");

    let mut short_signature = valid.clone();
    short_signature["signatureHex"] = json!("ab");

    let mut invalid_hex = valid.clone();
    invalid_hex["signatureHex"] = json!("zz");

    let mut float_in_receipt = valid.clone();
    float_in_receipt["receipt"]["budgetUsed"]["toolCalls"] = json!(1.5);

    let mut missing_version = valid.clone();
    missing_version["receipt"]
        .as_object_mut()
        .expect("receipt is an object")
        .remove("v");

    let mut ask_without_human = valid.clone();
    ask_without_human["receipt"]["policyVerdict"] = json!("ask");
    ask_without_human["receipt"]["decidedBy"] = json!("policy");

    let cases: Vec<(&str, Value, Option<String>)> = vec![
        ("valid", valid.clone(), None),
        (
            "valid with correct previous hash",
            valid,
            Some(nexus_acp::GENESIS_PREV_HASH.to_owned()),
        ),
        (
            "wrong previous hash",
            serde_json::to_value(&base).expect("signed receipt is JSON"),
            Some("ff".repeat(32)),
        ),
        ("tampered receipt", tampered_receipt, None),
        ("tampered payload hash", tampered_payload, None),
        ("tampered signature", tampered_signature, None),
        ("tampered public key", tampered_key, None),
        ("unknown algorithm", unknown_algorithm, None),
        ("wrong kid", wrong_kid, None),
        ("short signature", short_signature, None),
        ("invalid hex", invalid_hex, None),
        ("float in receipt", float_in_receipt, None),
        ("missing version", missing_version, None),
        ("ask without human", ask_without_human, None),
        ("malformed JSON", json!("{not json"), None),
        ("not a signed receipt", json!({ "hello": "world" }), None),
    ];
    assert_eq!(cases.len(), 16);

    for (name, attestation, expected_prev) in cases {
        let tool = call_attestation(&server, attestation.clone(), expected_prev.clone());
        match parsed_receipt(&attestation) {
            None => assert!(!tool.valid, "case {name}: malformed input must be invalid"),
            Some(signed) => match verify_receipt_strict(&signed, expected_prev.as_deref()) {
                Ok(()) => assert!(tool.valid, "case {name}"),
                Err(error) => {
                    assert!(!tool.valid, "case {name}: {error}");
                    assert_eq!(
                        tool.error.as_deref(),
                        Some(error.to_string().as_str()),
                        "case {name}"
                    );
                }
            },
        }
    }
}

fn tree(size: usize) -> Vec<[u8; 32]> {
    (0..size)
        .map(|index| leaf_hash_bytes(format!("leaf-{index}").as_bytes()))
        .collect()
}

fn call_inclusion(
    server: &NexusMcp,
    leaf: &[u8; 32],
    sequence: u64,
    tree_size: u64,
    proof: &[[u8; 32]],
    root: &[u8; 32],
) -> bool {
    server
        .verify_inclusion(Parameters(VerifyInclusionRequest {
            leaf: nexus_acp::encode_hex(leaf),
            sequence,
            tree_size,
            proof: proof
                .iter()
                .map(|hash| nexus_acp::encode_hex(hash))
                .collect(),
            root: nexus_acp::encode_hex(root),
        }))
        .expect("hex arguments are well formed")
        .0
        .valid
}

#[test]
fn inclusion_tool_matches_nexus_acp() {
    let server = NexusMcp::new();
    let leaves = tree(7);
    let root = merkle_root(&leaves);
    let tree_size = leaves.len() as u64;
    let mut cases = 0;

    for sequence in 0..tree_size {
        let proof = inclusion_proof(&leaves, sequence).expect("proof inside the tree");
        let leaf = leaves[sequence as usize];

        assert_eq!(
            call_inclusion(&server, &leaf, sequence, tree_size, &proof, &root),
            verify_inclusion(&leaf, sequence, tree_size, &proof, &root),
        );
        assert!(verify_inclusion(&leaf, sequence, tree_size, &proof, &root));
        cases += 1;

        let mut wrong_root = root;
        wrong_root[0] ^= 0xff;
        assert_eq!(
            call_inclusion(&server, &leaf, sequence, tree_size, &proof, &wrong_root),
            verify_inclusion(&leaf, sequence, tree_size, &proof, &wrong_root),
        );
        assert!(!verify_inclusion(
            &leaf,
            sequence,
            tree_size,
            &proof,
            &wrong_root
        ));
        cases += 1;

        if let Some(first) = proof.first() {
            let mut tampered = proof.clone();
            tampered[0][0] ^= first[1] ^ 0xff;
            assert_eq!(
                call_inclusion(&server, &leaf, sequence, tree_size, &tampered, &root),
                verify_inclusion(&leaf, sequence, tree_size, &tampered, &root),
            );
            cases += 1;
        }

        if proof.len() > 1 {
            let truncated = proof[..proof.len() - 1].to_vec();
            assert_eq!(
                call_inclusion(&server, &leaf, sequence, tree_size, &truncated, &root),
                verify_inclusion(&leaf, sequence, tree_size, &truncated, &root),
            );
            cases += 1;
        }

        assert!(!call_inclusion(
            &server, &leaf, tree_size, tree_size, &proof, &root
        ));
        assert!(!call_inclusion(&server, &leaf, sequence, 0, &proof, &root));
        cases += 2;
    }

    let proof = inclusion_proof(&leaves, 1).expect("proof for leaf 1");
    assert!(!call_inclusion(
        &server, &leaves[2], 1, tree_size, &proof, &root
    ));

    let mut wrong_leaf = leaves[1];
    wrong_leaf[0] ^= 0xff;
    assert!(!call_inclusion(
        &server,
        &wrong_leaf,
        1,
        tree_size,
        &proof,
        &root
    ));

    assert!(cases >= 7 * 5, "every sequence contributed its cases");

    let malformed = server.verify_inclusion(Parameters(VerifyInclusionRequest {
        leaf: "zz".to_owned(),
        sequence: 0,
        tree_size: 1,
        proof: Vec::new(),
        root: nexus_acp::encode_hex(&root),
    }));
    assert!(malformed.is_err(), "invalid hex is an invalid-params error");
}

fn call_consistency(
    server: &NexusMcp,
    old_size: u64,
    old_root: &[u8; 32],
    new_size: u64,
    new_root: &[u8; 32],
    proof: &[[u8; 32]],
) -> bool {
    server
        .verify_consistency(Parameters(VerifyConsistencyRequest {
            old_size,
            old_root: nexus_acp::encode_hex(old_root),
            new_size,
            new_root: nexus_acp::encode_hex(new_root),
            proof: proof
                .iter()
                .map(|hash| nexus_acp::encode_hex(hash))
                .collect(),
        }))
        .expect("hex arguments are well formed")
        .0
        .valid
}

#[test]
fn consistency_tool_matches_nexus_acp() {
    let server = NexusMcp::new();
    let leaves = tree(7);
    let mut cases = 0;

    for (old_size, new_size) in [(0u64, 7u64), (1, 7), (3, 7), (4, 7), (6, 7), (7, 7)] {
        let old_root = merkle_root(&leaves[..old_size as usize]);
        let new_root = merkle_root(&leaves[..new_size as usize]);
        let proof = consistency_proof(&leaves, old_size, new_size).expect("proof inside tree");

        assert_eq!(
            call_consistency(&server, old_size, &old_root, new_size, &new_root, &proof),
            verify_consistency(old_size, &old_root, new_size, &new_root, &proof),
        );
        assert!(verify_consistency(
            old_size, &old_root, new_size, &new_root, &proof
        ));
        cases += 1;

        let mut wrong_old_root = old_root;
        wrong_old_root[0] ^= 0xff;
        assert_eq!(
            call_consistency(
                &server,
                old_size,
                &wrong_old_root,
                new_size,
                &new_root,
                &proof
            ),
            verify_consistency(old_size, &wrong_old_root, new_size, &new_root, &proof),
        );
        assert!(!verify_consistency(
            old_size,
            &wrong_old_root,
            new_size,
            &new_root,
            &proof
        ));
        cases += 1;

        if let Some(first) = proof.first() {
            let mut tampered = proof.clone();
            tampered[0][0] ^= first[1] ^ 0xff;
            assert_eq!(
                call_consistency(&server, old_size, &old_root, new_size, &new_root, &tampered),
                verify_consistency(old_size, &old_root, new_size, &new_root, &tampered),
            );
            cases += 1;
        }
    }

    // A newer tree cannot be consistent with an older one claiming more leaves.
    let leaves = tree(3);
    let proof = consistency_proof(&leaves, 1, 3).expect("proof");
    assert!(!call_consistency(
        &server,
        3,
        &merkle_root(&leaves),
        1,
        &merkle_root(&leaves[..1]),
        &proof
    ));

    assert!(cases >= 6 * 2);
}

fn slot(algorithm: AlgorithmId, seed: u8) -> SignatureSlot {
    SignatureSlot {
        alg: algorithm.code(),
        key_id: [seed; 32],
        signed_at: 1_767_225_600,
        bytes: vec![seed; 8],
    }
}

fn checkpoint(slots: Vec<SignatureSlot>) -> CheckpointV2 {
    CheckpointV2 {
        tree_size: 3,
        root: [0xde; 32],
        signatures: slots,
    }
}

fn policy(trusted: Vec<AlgorithmId>, min_signatures: usize) -> VerifyPolicy {
    VerifyPolicy {
        version: 1,
        trusted_algs: trusted,
        min_signatures,
    }
}

fn call_checkpoint(
    server: &NexusMcp,
    checkpoint: &CheckpointV2,
    policy: &VerifyPolicy,
    mode: VerifyMode,
) -> CheckpointVerdict {
    server
        .verify_checkpoint(Parameters(VerifyCheckpointRequest {
            checkpoint: serde_json::to_value(checkpoint).expect("checkpoint is JSON"),
            policy: serde_json::to_value(policy).expect("policy is JSON"),
            mode: match mode {
                VerifyMode::Observe => VerifyModeArg::Observe,
                VerifyMode::Enforce => VerifyModeArg::Enforce,
            },
        }))
        .expect("well-formed checkpoint and policy")
        .0
}

#[test]
fn checkpoint_tool_matches_nexus_acp() {
    let server = NexusMcp::new();
    let cases = [
        (
            "trusted ed25519",
            checkpoint(vec![slot(AlgorithmId::Ed25519, 1)]),
            policy(vec![AlgorithmId::Ed25519], 1),
        ),
        (
            "unknown algorithm",
            checkpoint(vec![SignatureSlot {
                alg: 99,
                ..slot(AlgorithmId::Ed25519, 1)
            }]),
            policy(vec![AlgorithmId::Ed25519], 1),
        ),
        (
            "no trusted algorithm",
            checkpoint(vec![slot(AlgorithmId::Ed25519, 1)]),
            policy(vec![AlgorithmId::MlDsa65], 1),
        ),
        (
            "insufficient signatures",
            checkpoint(vec![slot(AlgorithmId::Ed25519, 1)]),
            policy(vec![AlgorithmId::Ed25519], 2),
        ),
        (
            "empty trusted list",
            checkpoint(vec![slot(AlgorithmId::Ed25519, 1)]),
            policy(Vec::new(), 1),
        ),
        (
            "two trusted signatures",
            checkpoint(vec![
                slot(AlgorithmId::Ed25519, 1),
                slot(AlgorithmId::MlDsa65, 2),
            ]),
            policy(vec![AlgorithmId::Ed25519, AlgorithmId::MlDsa65], 2),
        ),
    ];

    for (name, checkpoint, policy) in cases {
        for mode in [VerifyMode::Enforce, VerifyMode::Observe] {
            let direct = verify_with_mode(&checkpoint, &policy, mode);
            let tool = call_checkpoint(&server, &checkpoint, &policy, mode);
            assert_eq!(
                tool.decision,
                Decision::from(direct.decision),
                "case {name}"
            );
            assert_eq!(tool.rule_id, direct.rule_id, "case {name}");
            match direct.shadow {
                None => assert!(tool.shadow.is_none(), "case {name}"),
                Some(shadow) => {
                    let tool_shadow = tool.shadow.expect("observe carries a shadow");
                    assert_eq!(tool_shadow.decision, Decision::from(shadow.decision));
                    assert_eq!(tool_shadow.rule_id, shadow.rule_id);
                }
            }
        }
    }

    let bad = server.verify_checkpoint(Parameters(VerifyCheckpointRequest {
        checkpoint: json!({ "nope": true }),
        policy: serde_json::to_value(policy(vec![AlgorithmId::Ed25519], 1)).expect("policy"),
        mode: VerifyModeArg::Enforce,
    }));
    assert!(
        bad.is_err(),
        "malformed checkpoint is an invalid-params error"
    );
}
