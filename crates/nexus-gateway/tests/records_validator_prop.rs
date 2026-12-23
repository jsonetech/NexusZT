//! Property tests over the typed record validator (`validate_fields`): with
//! 10,000 generated payloads it never panics, never rounds a number and never
//! accepts a field the schema does not declare.
//!
//! The unit tests of `routes::records` cover one hand-written case per
//! rejection class; these generate arbitrary JSON shapes so a panic, a silent
//! coercion or an out-of-schema acceptance surfaces without a hand-written
//! case. The schema carries one field of every type, required and optional, a
//! bounded string and a closed enum, so every branch of `validate_field` is
//! reachable.

use nexus_gateway::profile::schema::{FieldType, PayloadSchema, SchemaField};
use nexus_gateway::routes::records::validate_fields;
use proptest::prelude::*;
use serde_json::{Map, Value};

/// One declared field.
fn field(name: &str, field_type: FieldType, required: bool) -> SchemaField {
    SchemaField {
        name: name.to_owned(),
        field_type,
        required,
        unit: None,
        max_len: None,
        values: None,
    }
}

/// The schema every property validates against: every field type, required
/// and optional, a bounded string and a closed enum.
fn schema() -> PayloadSchema {
    PayloadSchema {
        id: "prop.capture.v1".to_owned(),
        kind_code: 7,
        fields: vec![
            field("count", FieldType::Int, true),
            SchemaField {
                max_len: Some(6),
                ..field("label", FieldType::String, true)
            },
            field("note", FieldType::String, false),
            SchemaField {
                values: Some(vec!["cold".to_owned(), "hot".to_owned()]),
                ..field("stage", FieldType::Enum, true)
            },
            field("flag", FieldType::Bool, true),
        ],
    }
}

/// Whether `name` is one of the schema's fields.
fn declared(name: &str) -> bool {
    schema().fields.iter().any(|field| field.name == name)
}

/// A key a client might send: a declared field name, or one the schema does
/// not declare (including the empty one).
fn any_field_name() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("count".to_owned()),
        Just("label".to_owned()),
        Just("note".to_owned()),
        Just("stage".to_owned()),
        Just("flag".to_owned()),
        "[a-z_]{0,10}",
    ]
}

/// Arbitrary JSON, bounded: the values a hostile client can send.
fn arbitrary_json(depth: u32) -> BoxedStrategy<Value> {
    let leaf = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::Bool),
        any::<i64>().prop_map(Value::from),
        any::<u64>().prop_map(Value::from),
        any::<f64>().prop_map(
            |value| serde_json::Number::from_f64(value).map_or(Value::Null, Value::Number)
        ),
        "[ -~]{0,8}".prop_map(Value::from),
        Just(Value::from("ñ€")),
    ];
    if depth == 0 {
        return leaf.boxed();
    }
    prop_oneof![
        leaf,
        prop::collection::vec(arbitrary_json(depth - 1), 0..3).prop_map(Value::Array),
        prop::collection::hash_map(any_field_name(), arbitrary_json(depth - 1), 0..3)
            .prop_map(|map| Value::Object(map.into_iter().collect())),
    ]
    .boxed()
}

/// A fields object: arbitrary keys (declared or not) with arbitrary values.
fn arbitrary_fields() -> impl Strategy<Value = Value> {
    prop::collection::vec((any_field_name(), arbitrary_json(2)), 0..7).prop_map(|entries| {
        let mut map = Map::new();
        for (key, value) in entries {
            map.insert(key, value);
        }
        Value::Object(map)
    })
}

/// Anything that is not a JSON object.
fn non_object_json() -> impl Strategy<Value = Value> {
    prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::Bool),
        any::<i64>().prop_map(Value::from),
        any::<f64>().prop_map(
            |value| serde_json::Number::from_f64(value).map_or(Value::Null, Value::Number)
        ),
        "[ -~]{0,8}".prop_map(Value::from),
        prop::collection::vec(arbitrary_json(1), 0..4).prop_map(Value::Array),
    ]
}

/// A payload that passes every required field.
fn valid_fields() -> Value {
    serde_json::json!({ "count": 0, "label": "ok", "stage": "cold", "flag": true })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(10_000))]

    /// 10,000 generated payloads: an accepted payload is in-schema and
    /// unchanged (no rounding, no coercion); a refused one carries only
    /// documented codes - and nothing ever panics.
    #[test]
    fn ten_thousand_payloads_never_panic_round_or_escape_the_schema(fields in arbitrary_fields()) {
        let schema = schema();
        let input = fields.as_object().expect("generated as an object");
        match validate_fields(&schema, &fields) {
            Ok(normalized) => {
                let normalized = normalized.as_object().expect("the normalized payload is an object");
                for (name, value) in normalized {
                    let declared = schema
                        .fields
                        .iter()
                        .find(|field| field.name == *name)
                        .expect("only declared fields are normalized");
                    let original = input.get(name).expect("a normalized field was sent");
                    // No rounding and no coercion: the accepted value is the sent one.
                    prop_assert_eq!(value, original);
                    match declared.field_type {
                        FieldType::Int => prop_assert!(value.is_i64() || value.is_u64()),
                        FieldType::String => {
                            let text = value.as_str().expect("a string");
                            prop_assert!(
                                declared.max_len.is_none_or(|max| text.chars().count() as u64 <= max)
                            );
                        }
                        FieldType::Bool => prop_assert!(value.is_boolean()),
                        FieldType::Enum => {
                            let allowed = declared.values.as_deref().unwrap_or(&[]);
                            let matched = allowed
                                .iter()
                                .any(|candidate| Some(candidate.as_str()) == value.as_str());
                            prop_assert!(matched, "{} is not one of {:?}", value, allowed);
                        }
                    }
                }
                // No undeclared key is ever accepted.
                prop_assert!(input.keys().all(|key| declared(key)));
                // Every required field is present in an accepted payload.
                for required in schema.fields.iter().filter(|field| field.required) {
                    prop_assert!(normalized.contains_key(&required.name));
                }
            }
            Err(errors) => {
                prop_assert!(!errors.is_empty());
                for error in &errors {
                    prop_assert!(
                        [
                            "missing_required",
                            "wrong_type",
                            "float_forbidden",
                            "not_in_enum",
                            "too_long",
                            "unknown_field",
                        ]
                        .contains(&error.code),
                        "undocumented code {}",
                        error.code
                    );
                    // An error names a declared field, a sent key or the whole
                    // object - never a field the schema invented.
                    prop_assert!(
                        error.field.is_empty()
                            || declared(&error.field)
                            || input.contains_key(&error.field)
                    );
                }
                // An undeclared key is always named, never silently dropped.
                for key in input.keys().filter(|key| !declared(key)) {
                    let named = errors
                        .iter()
                        .any(|error| error.field == *key && error.code == "unknown_field");
                    prop_assert!(named, "the undeclared key {:?} was not named: {:?}", key, errors);
                }
            }
        }
    }

    /// A float sent for an integer field is always refused with
    /// `float_forbidden` - even an integral one (`35.0` is not `35`).
    #[test]
    fn a_float_int_field_is_refused_and_never_rounded(
        float in prop_oneof![any::<f64>(), any::<i32>().prop_map(f64::from)]
    ) {
        if let Some(number) = serde_json::Number::from_f64(float) {
            let mut fields = valid_fields();
            fields["count"] = Value::Number(number);
            let errors = validate_fields(&schema(), &fields).expect_err("a float is never an integer");
            // Nothing else is wrong with the payload: the refusal is the float itself.
            prop_assert_eq!(errors.len(), 1, "{:?}", errors);
            let refused = errors
                .iter()
                .any(|error| error.field == "count" && error.code == "float_forbidden");
            prop_assert!(refused, "{:?}", errors);
        }
    }

    /// Anything that is not an object is the whole-fields `wrong_type`, never
    /// a panic and never an acceptance.
    #[test]
    fn a_non_object_is_always_refused(value in non_object_json()) {
        let errors = validate_fields(&schema(), &value).expect_err("not an object");
        prop_assert_eq!(errors.len(), 1);
        prop_assert_eq!(errors[0].field.as_str(), "");
        prop_assert_eq!(errors[0].code, "wrong_type");
    }
}
