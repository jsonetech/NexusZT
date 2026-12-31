//! Property tests for the canonical serializer: arbitrary JSON never panics.
//!
//! The unit tests all use well-formed fixtures; these generate arbitrary
//! values so a panic, an index error or a broken round-trip in
//! `canonical_strict` surfaces without a hand-written case.
//!
//! Extended with adversarial YAML-shaped inputs (duplicate-key lookalikes,
//! numeric-key ambiguity, deep nesting) to prove `canonical_strict` is
//! fail-closed even on hostile payloads.

use nexus_acp::receipt::{
    canonical_strict, canonical_strict_str, ReceiptError, MAX_CANONICAL_DEPTH,
};
use proptest::prelude::*;
use serde_json::{json, Value};

fn arbitrary_json() -> BoxedStrategy<Value> {
    let leaf = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::Bool),
        any::<i64>().prop_map(Value::from),
        any::<u64>().prop_map(Value::from),
        "[a-zA-Z0-9 _.-]{0,16}".prop_map(Value::from),
    ];
    leaf.prop_recursive(4, 64, 6, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..4).prop_map(Value::Array),
            prop::collection::hash_map("[a-z]{1,8}", inner, 0..4).prop_map(|map| {
                use serde_json::Map;
                Value::Object(map.into_iter().collect::<Map<String, Value>>())
            }),
        ]
    })
    .boxed()
}

/// Adversarial YAML-shaped inputs: anchors, aliases, merge keys, numeric-key
/// ambiguity, bare words. `canonical_strict` is JSON-only, so these are fed as
/// raw strings and must be handled fail-closed (never panic).
fn adversarial_yaml_input() -> BoxedStrategy<String> {
    prop_oneof![
        Just(r#"{"0xB":1,"11":2}"#.to_string()),
        Just(r#"{"<<": {"a": 1}}"#.to_string()),
        Just(r#"{"&anchor": 1, "*anchor": 2}"#.to_string()),
        Just(r#"{"key": !!str 123}"#.to_string()),
        Just(r#"{"unquoted: colon}"#.to_string()),
        Just("{}".to_string()),
        Just(r#"{"deep":{}}"#.to_string()),
        any::<String>().prop_map(|s| format!("{{\"k\":{}}}", s)),
    ]
    .boxed()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// Integer-only JSON always canonicalizes, and the output parses back to
    /// the same value (so the canonical form loses nothing).
    #[test]
    fn canonical_strict_is_total_and_round_trips(value in arbitrary_json()) {
        let bytes = canonical_strict(&value).expect("integer-only JSON is canonicalizable");
        let back: Value = serde_json::from_slice(&bytes).expect("the canonical form is JSON");
        prop_assert_eq!(back, value);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    /// Adversarial YAML-shaped inputs must never panic: they are either
    /// rejected cleanly or canonicalized deterministically.
    #[test]
    fn adversarial_yaml_shaped_inputs_never_panic(input in adversarial_yaml_input()) {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            canonical_strict_str(&input)
        }));
        match result {
            Ok(Ok(_)) => {}, // canonicalized fine
            Ok(Err(ReceiptError::DuplicateKey(_))) => {},
            Ok(Err(ReceiptError::FloatForbidden)) => {},
            Ok(Err(ReceiptError::Json(_))) => {},
            Ok(Err(ReceiptError::NestingTooDeep { .. })) => {},
            Ok(Err(ReceiptError::InvalidHex(_))) => {},
            Ok(Err(ReceiptError::InvalidLength { .. })) => {},
            Ok(Err(ReceiptError::VerificationFailed(_))) => {},
            Ok(Err(ReceiptError::ChainFork(_))) => {},
            Ok(Err(ReceiptError::Io(_))) => {},
            Err(_panic) => {
                prop_assert!(false, "canonical_strict_str panicked on adversarial input: {input:?}")
            }
        }
    }
}

/// Deeply nested input must be refused with `NestingTooDeep`, never overflow
/// the stack or recurse without bound.
#[test]
fn extreme_nesting_is_refused_not_overflowed() {
    let mut s = String::from("[");
    for _ in 0..(MAX_CANONICAL_DEPTH + 10) {
        s.push('[');
    }
    for _ in 0..(MAX_CANONICAL_DEPTH + 10) {
        s.push(']');
    }
    s.push(']');

    let result =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| canonical_strict_str(&s)));
    match result {
        // Either canonical_strict's own depth guard, or serde_json's parse
        // limit (serde_json refuses deeper input first — both are fail-closed).
        Ok(Err(ReceiptError::NestingTooDeep { limit })) if limit == MAX_CANONICAL_DEPTH => {}
        Ok(Err(ReceiptError::Json(_))) => {}
        other => panic!("expected NestingTooDeep or Json(recursion limit), got {other:?}"),
    }
}

/// Serialized output never contains whitespace and is stable across repeated
/// calls on the same value (fail-closed determinism under mutation pressure).
#[test]
fn canonical_output_is_whitespace_free_and_stable() {
    let value = json!({
        "zeta": 1,
        "alpha": [2, 3, {"nested": true}],
        "M": {"b": 2, "a": 1},
    });
    let first = canonical_strict(&value).expect("canonicalizable");
    let second = canonical_strict(&value).expect("canonicalizable");
    assert_eq!(first, second);
    assert!(
        !first.iter().any(|b| b.is_ascii_whitespace()),
        "canonical output must contain no whitespace"
    );
}

#[test]
fn serde_json_refuses_input_deeper_than_the_canonical_depth_limit() {
    // `canonical()` falls back to a non-canonical form past MAX_CANONICAL_DEPTH.
    // That fallback is only safe while serde_json's parser refuses deeper input
    // first (remaining_depth starts at 128): if this ever stops failing, the
    // two limits have drifted apart and the requestHash call sites must be
    // revisited.
    let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
    assert!(serde_json::from_str::<Value>(&deep).is_err());
    let at_limit = format!("{}{}", "[".repeat(100), "]".repeat(100));
    assert!(serde_json::from_str::<Value>(&at_limit).is_ok());
}

/// The generator above is bounded to 4 levels, so it can never reach the depth
/// limit; this test builds the nesting the limit exists for. It runs on a
/// large-stack thread because dropping such a value is itself recursive.
#[test]
fn a_ten_thousand_level_payload_is_refused_not_overflowed() {
    let handle = std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            let mut value = Value::Array(Vec::new());
            for _ in 0..10_000 {
                value = Value::Array(vec![value]);
            }
            canonical_strict(&value)
        })
        .expect("spawn");
    let result = handle.join().expect("no stack overflow");
    assert!(matches!(
        result,
        Err(nexus_acp::receipt::ReceiptError::NestingTooDeep {
            limit: MAX_CANONICAL_DEPTH
        })
    ));
}
