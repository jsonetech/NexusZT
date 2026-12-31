// SPDX-License-Identifier: Apache-2.0
//! Derived adversarial evaluation for `nexus-verify-wasm`: malformed, empty,
//! truncated, and deeply-nested inputs must fail closed (empty verdict string)
//! without panicking.

use nexus_verify_wasm::{verify_bundle_json, verify_bundle_with_policy_note_json};

#[test]
fn verify_bundle_json_rejects_empty_and_whitespace() {
    assert_eq!(verify_bundle_json(""), "");
    assert_eq!(verify_bundle_json("   \n\t  "), "");
}

#[test]
fn verify_bundle_json_rejects_non_json_garbage() {
    assert_eq!(verify_bundle_json("not json at all"), "");
    assert_eq!(verify_bundle_json("\0\0\0"), "");
    assert_eq!(verify_bundle_json("{truncated"), "");
}

#[test]
fn verify_bundle_json_rejects_wrong_shape_and_null() {
    assert_eq!(verify_bundle_json("null"), "");
    assert_eq!(verify_bundle_json("[]"), "");
    assert_eq!(verify_bundle_json("42"), "");
    assert_eq!(verify_bundle_json(r#"{"unknown":true}"#), "");
}

#[test]
fn verify_bundle_json_handles_deeply_nested_input_without_panic() {
    let depth = 512;
    let mut nested = String::with_capacity(depth * 2);
    for _ in 0..depth {
        nested.push('[');
    }
    for _ in 0..depth {
        nested.push(']');
    }
    assert_eq!(verify_bundle_json(&nested), "");
}

#[test]
fn verify_bundle_with_policy_note_json_fails_closed_on_malformed_inputs() {
    assert_eq!(verify_bundle_with_policy_note_json("", "", ""), "");
    assert_eq!(
        verify_bundle_with_policy_note_json("{}", "not-json", "not-a-note"),
        ""
    );
    assert_eq!(
        verify_bundle_with_policy_note_json(
            r#"{"unknown":1}"#,
            r#"{"unknown":1}"#,
            "origin\n0\nAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=\n"
        ),
        ""
    );
}
