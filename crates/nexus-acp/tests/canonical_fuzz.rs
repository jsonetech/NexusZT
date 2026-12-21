//! Property tests for the canonical serializer: arbitrary JSON never panics.
//!
//! The unit tests all use well-formed fixtures; these generate arbitrary
//! values so a panic, an index error or a broken round-trip in
//! `canonical_strict` surfaces without a hand-written case.

use nexus_acp::receipt::canonical_strict;
use nexus_acp::receipt::MAX_CANONICAL_DEPTH;
use proptest::prelude::*;
use serde_json::{Map, Value};

fn arbitrary_json() -> impl Strategy<Value = Value> {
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
            prop::collection::hash_map("[a-z]{1,8}", inner, 0..4)
                .prop_map(|map| Value::Object(map.into_iter().collect::<Map<String, Value>>())),
        ]
    })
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
