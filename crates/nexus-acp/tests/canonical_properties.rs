// SPDX-License-Identifier: Apache-2.0
use nexus_acp::{canonical_strict, canonical_strict_str, ReceiptError};
use proptest::prelude::*;
use serde_json::json;

proptest! {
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
}
