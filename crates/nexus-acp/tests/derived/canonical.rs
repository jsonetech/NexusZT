use nexus_acp::{canonical_strict, canonical_strict_str};
use proptest::prelude::*;
use serde_json::{Map, Value};

fn json() -> impl Strategy<Value = Value> {
    let leaf = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::from),
        any::<i64>().prop_map(Value::from),
        any::<u64>().prop_map(Value::from),
        any::<String>().prop_map(Value::from),
    ];
    leaf.prop_recursive(5, 64, 8, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..6).prop_map(Value::Array),
            prop::collection::btree_map(any::<String>(), inner, 0..6)
                .prop_map(|m| Value::Object(m.into_iter().collect::<Map<_, _>>())),
        ]
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(3000))]
    #[test]
    fn output_is_a_fixed_point(v in json()) {
        let once = canonical_strict(&v).unwrap();
        let text = std::str::from_utf8(&once).unwrap();
        prop_assert_eq!(&canonical_strict_str(text).unwrap(), &once);
        prop_assert_eq!(serde_json::from_slice::<Value>(&once).unwrap(), v);
    }

    /// The same key spelled plain or as \uXXXX is still a duplicate.
    #[test]
    fn escaped_duplicate_keys_are_rejected(c in proptest::char::range('a', 'z')) {
        let raw = format!("{{\"{c}\":1,\"\\u{:04x}\":2}}", c as u32);
        prop_assert!(canonical_strict_str(&raw).is_err(), "{}", raw);
    }

    /// Arbitrary text never panics the strict parser.
    #[test]
    fn never_panics(s in any::<String>()) { let _ = canonical_strict_str(&s); }

    #[test]
    fn never_panics_on_json_like(s in r#"[\[\]\{\}:,"\\ a0-9.eE+-]{0,80}"#) { let _ = canonical_strict_str(&s); }
}
