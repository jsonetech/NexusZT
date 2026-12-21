//! Property tests for the canonical serializer: arbitrary JSON never panics.
//!
//! The unit tests all use well-formed fixtures; these generate arbitrary
//! values so a panic, an index error or a broken round-trip in
//! `canonical_strict` surfaces without a hand-written case.

use nexus_acp::receipt::canonical_strict;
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
