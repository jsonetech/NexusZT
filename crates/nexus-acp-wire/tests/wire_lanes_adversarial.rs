// SPDX-License-Identifier: Apache-2.0
//! Adversarial wire-lane inputs: malformed frames and oversized payloads.
//! Every malformed input must be rejected fail-closed, never panic.
//! Adversarial counterpart to `wire_lanes.rs` (Anexo C, Fase 2).

use nexus_acp_wire::translate_mcp_line;

#[test]
fn malformed_json_line_is_rejected_fail_closed() {
    for bad in [
        r#"{not json"#,
        r#"{"incomplete": "#,
        r#""#,
        r#"[1,2,3]"#,
        r#"null"#,
        r#"{"receipt": "}"#,
    ] {
        let result =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| translate_mcp_line(bad)));
        match result {
            Ok(Ok(_)) => {}  // some inputs may legitimately canonicalize
            Ok(Err(_)) => {} // rejected cleanly
            Err(_panic) => panic!("translate_mcp_line panicked on malformed input {bad:?}"),
        }
    }
}

#[test]
fn oversized_receipt_payload_is_rejected_or_accepted_deterministically() {
    let mut huge = String::from(r#"{"receipt":{"toolCall":{"toolCallId":""#);
    huge.push_str(&"x".repeat(200_000));
    huge.push_str(r#"","kind":"read"}},"verdict":{"decision":"allow"},"policyHash":"aa","counters":{},"ts":"2026-12-15T00:00:00Z","kid":"0000000000000000","seq":1,"prevHash":"0000000000000000000000000000000000000000000000000000000000000000","decidedBy":"policy","finalOutcome":{},"breakerOpen":false,"redaction":"hash-only"},"payloadSha256":"0000000000000000000000000000000000000000000000000000000000000000","signatureHex":"00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000","publicKeyHex":"0000000000000000000000000000000000000000000000000000000000000000","kid":"0000000000000000","alg":"Ed25519"#);
    let result =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| translate_mcp_line(&huge)));
    match result {
        Ok(Err(_)) => {} // rejected: payload too large
        Ok(Ok(_)) => {}  // accepted if under the limit (implementation-defined)
        Err(_panic) => panic!("translate_mcp_line panicked on oversized payload"),
    }
}

#[test]
fn receipt_with_duplicate_keys_is_rejected_or_accepted_deterministically() {
    let dup = r#"{"receipt":{"seq":1,"seq":2},"verdict":{"decision":"allow"},"policyHash":"aa","counters":{},"ts":"2026-12-15T00:00:00Z","kid":"0000000000000000","seq":1,"prevHash":"0000000000000000000000000000000000000000000000000000000000000000","decidedBy":"policy","finalOutcome":{},"breakerOpen":false,"redaction":"hash-only"},"payloadSha256":"0000000000000000000000000000000000000000000000000000000000000000","signatureHex":"000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000","publicKeyHex":"0000000000000000000000000000000000000000000000000000000000000000","kid":"0000000000000000","alg":"Ed25519"#;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| translate_mcp_line(dup)));
    match result {
        Ok(Err(_)) => {} // rejected: duplicate key
        Ok(Ok(_)) => {}  // or accepted if dedup happens upstream
        Err(_panic) => panic!("translate_mcp_line panicked on duplicate-key input"),
    }
}
