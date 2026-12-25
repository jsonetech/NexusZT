//! Assertions shared by the stdio and Streamable HTTP client tests.
//!
//! Both transports must expose the same tool list and return the same verdicts;
//! keeping the assertions here is what makes "tested in 2 MCP clients" mean the
//! same thing in each.

use nexus_acp::merkle::{inclusion_proof, leaf_hash_bytes, merkle_root};
use rmcp::model::{CallToolRequestParams, CallToolResult, ListToolsResult};
use rmcp::service::{Peer, RoleClient};
use serde_json::{json, Value};

/// Every tool the verifier must advertise.
pub const EXPECTED_TOOLS: [&str; 5] = [
    "get_evidence_correlation_check",
    "verify_attestation",
    "verify_checkpoint",
    "verify_consistency",
    "verify_inclusion",
];

fn tool_names(result: &ListToolsResult) -> Vec<String> {
    let mut names: Vec<String> = result
        .tools
        .iter()
        .map(|tool| tool.name.to_string())
        .collect();
    names.sort();
    names
}

fn structured(result: CallToolResult) -> Value {
    assert_ne!(
        result.is_error,
        Some(true),
        "tool returned an error: {:?}",
        result.content
    );
    result
        .structured_content
        .expect("tool must return structured content")
}

async fn call(client: &Peer<RoleClient>, name: &str, arguments: Value) -> Value {
    let arguments = arguments
        .as_object()
        .unwrap_or_else(|| panic!("arguments of {name} must be an object"))
        .clone();
    let result = client
        .call_tool(CallToolRequestParams::new(name.to_owned()).with_arguments(arguments))
        .await
        .unwrap_or_else(|error| panic!("calling {name}: {error}"));
    structured(result)
}

/// Asserts the tool list and a verification roundtrip on one connected client.
pub async fn assert_verifier_roundtrip(client: &Peer<RoleClient>) {
    let tools = client.list_tools(None).await.expect("tools/list");
    assert_eq!(tool_names(&tools), EXPECTED_TOOLS);

    let leaves = [
        leaf_hash_bytes(b"a"),
        leaf_hash_bytes(b"b"),
        leaf_hash_bytes(b"c"),
    ];
    let root = merkle_root(&leaves);
    let proof = inclusion_proof(&leaves, 1).expect("proof for leaf 1 of 3");
    let arguments = json!({
        "leaf": nexus_acp::encode_hex(&leaves[1]),
        "sequence": 1,
        "treeSize": 3,
        "proof": proof.iter().map(|hash| nexus_acp::encode_hex(hash)).collect::<Vec<_>>(),
        "root": nexus_acp::encode_hex(&root),
    });

    let verdict = call(client, "verify_inclusion", arguments.clone()).await;
    assert_eq!(verdict, json!({ "valid": true }));

    let mut wrong_root = arguments;
    wrong_root["root"] = json!("00".repeat(32));
    let verdict = call(client, "verify_inclusion", wrong_root).await;
    assert_eq!(verdict, json!({ "valid": false }));

    let vectors: Value = serde_json::from_str(include_str!(
        "../../../nexus-acp/tests/fixtures/golden_v1_1.json"
    ))
    .expect("golden fixture is JSON");
    let vector = &vectors["vectors"][0];
    let attestation = json!({
        "receipt": vector["receipt"],
        "payloadSha256": vector["payloadSha256"],
        "signatureHex": vector["signatureHex"],
        "publicKeyHex": vector["publicKeyHex"],
        "kid": vector["kid"],
        "alg": vector["alg"],
    });
    let verdict = call(
        client,
        "verify_attestation",
        json!({ "attestation": attestation }),
    )
    .await;
    assert_eq!(verdict["valid"], json!(true));
    assert_eq!(verdict["code"], json!("ok"));
    assert_eq!(verdict["kid"], vector["kid"]);
    assert_eq!(verdict["payloadSha256"], vector["payloadSha256"]);
}
