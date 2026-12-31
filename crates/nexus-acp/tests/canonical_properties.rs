// SPDX-License-Identifier: Apache-2.0
//! Property-based tests for `canonical_strict` / `canonical_strict_str`:
//! every generated input must either canonicalize deterministically or be
//! rejected with a precise `ReceiptError` — never a panic, never a silent
//! acceptance of invalid data.
//!
//! All properties run ≥10 000 cases (see `ProptestConfig::with_cases`).

use nexus_acp::{canonical_strict, canonical_strict_str, ReceiptError};
use proptest::prelude::*;
use serde_json::{json, Value};

proptest! {
    #![proptest_config(ProptestConfig::with_cases(10_000))]

    #[test]
    fn raw_control_characters_are_rejected(
        control in 0u8..=0x1f,
        in_key in any::<bool>(),
    ) {
        let control = char::from(control);
        let raw = if in_key {
            format!("{{\"prefix{control}suffix\":0}}")
        } else {
            format!("{{\"key\":\"prefix{control}suffix\"}}")
        };

        prop_assert!(matches!(
            canonical_strict_str(&raw),
            Err(ReceiptError::Json(_))
        ));
    }

    #[test]
    fn duplicate_keys_are_rejected(
        key in "[a-z][a-z0-9_]{0,7}",
        first in any::<i64>(),
        second in any::<i64>(),
    ) {
        let raw = format!("{{\"{key}\":{first},\"{key}\":{second}}}");

        prop_assert!(matches!(
            canonical_strict_str(&raw),
            Err(ReceiptError::DuplicateKey(duplicate)) if duplicate == key
        ));
    }

    #[test]
    fn floats_are_rejected_at_any_depth(float in -1_000_000.0f64..1_000_000.0) {
        let value = json!({"nested": [{"amount": float}]});

        prop_assert!(matches!(
            canonical_strict(&value),
            Err(ReceiptError::FloatForbidden)
        ));
    }

    /// Same input always yields the same canonical bytes, byte-for-byte.
    #[test]
    fn canonical_strict_is_deterministic(value in arbitrary_json()) {
        let first = canonical_strict(&value).expect("canonicalizable");
        let second = canonical_strict(&value).expect("canonicalizable");
        prop_assert_eq!(first, second);
    }

    /// Integer-only JSON canonicalizes and round-trips exactly.
    #[test]
    fn canonical_strict_round_trips_integers(value in arbitrary_json()) {
        let bytes = canonical_strict(&value).expect("integer-only JSON is canonicalizable");
        let back: Value = serde_json::from_slice(&bytes).expect("the canonical form is JSON");
        prop_assert_eq!(back, value);
    }

    /// Duplicate object keys are rejected at any nesting depth.
    #[test]
    fn duplicate_keys_at_any_depth_are_rejected(
        key in "[a-z][a-z0-9_]{0,7}",
        outer in arbitrary_json(),
    ) {
        let raw = format!(
            "{{\"wrapper\":{{\"{key}\":1,\"{key}\":2}},\"outer\":{}}}",
            serde_json::to_string(&outer).unwrap_or_else(|_| "null".to_string())
        );

        prop_assert!(matches!(
            canonical_strict_str(&raw),
            Err(ReceiptError::DuplicateKey(duplicate)) if duplicate == key
        ));
    }
}

/// Arbitrary JSON bounded to canonical depth: integers, booleans, null,
/// short strings, arrays and objects. Floats are excluded on purpose because
/// they are forbidden; generating them here would make the property fail.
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
            prop::collection::hash_map("[a-z]{1,8}", inner, 0..4).prop_map(|map| {
                use serde_json::Map;
                Value::Object(map.into_iter().collect::<Map<String, Value>>())
            }),
        ]
    })
}

#[test]
fn non_finite_floats_cannot_be_injected_through_public_api() {
    // `serde_json::Number::from_f64` refuses non-finite values, and the JSON
    // parser rejects `NaN`/`Infinity` text, so no float can reach
    // `canonical_strict` from network input: `FloatForbidden` is
    // defense-in-depth only for values built programmatically. This test pins
    // that invariant: if `from_f64` ever accepts non-finite floats, a
    // non-deterministic canonical form could leak across language boundaries.
    assert!(serde_json::Number::from_f64(f64::NAN).is_none());
    assert!(serde_json::Number::from_f64(f64::INFINITY).is_none());
    assert!(serde_json::Number::from_f64(f64::NEG_INFINITY).is_none());

    // And every float built from text is rejected before canonicalization.
    for bad in ["NaN", "Infinity", "-Infinity", "1e999"] {
        let value = format!("{{\"amount\":{bad}}}");
        let result = canonical_strict_str(&value);
        assert!(
            matches!(result, Err(ReceiptError::Json(_))),
            "{bad} must be rejected as invalid JSON, got {result:?}"
        );
    }
}

#[test]
fn deeply_nested_payload_is_rejected_not_overflowed() {
    // Nesting past MAX_CANONICAL_DEPTH must return NestingTooDeep, never
    // overflow the stack or silently fall back to a non-canonical form.
    let mut value: Value = Value::Null;
    for _ in 0..(nexus_acp::receipt::MAX_CANONICAL_DEPTH + 5) {
        value = Value::Array(vec![value]);
    }
    assert!(matches!(
        canonical_strict(&value),
        Err(ReceiptError::NestingTooDeep { limit }) if limit == nexus_acp::receipt::MAX_CANONICAL_DEPTH
    ));
}
