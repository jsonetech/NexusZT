// SPDX-License-Identifier: Apache-2.0
//! Bounded model checking harnesses (Kani) + unit test equivalents.

use nexus_acp::domain::{AmountMin, DecisionOption, IdemClass, NonEmptyOptions, StrictToolKind};

#[test]
fn non_empty_options_first_is_total() {
    let opts = NonEmptyOptions::parse(vec![DecisionOption {
        id: "allow-once".to_string(),
        kind: "allow_once",
    }])
    .expect("non-empty");
    assert_eq!(opts.first().id, "allow-once");
    assert!(NonEmptyOptions::parse(vec![]).is_err());
}

#[test]
fn amount_min_rejects_excess_decimals() {
    assert!(AmountMin::parse(10_000, 6).is_ok());
    assert!(AmountMin::parse(10_000, 19).is_err());
}

#[test]
fn known_tool_kinds_never_fall_through() {
    for k in [
        "read",
        "edit",
        "delete",
        "move",
        "search",
        "execute",
        "think",
        "fetch",
        "switch_mode",
        "other",
    ] {
        assert_ne!(StrictToolKind::parse(k), StrictToolKind::Extension);
    }
    assert_eq!(StrictToolKind::Read.idem_class(), IdemClass::ReadOnly);
    assert_eq!(StrictToolKind::Execute.idem_class(), IdemClass::NonIdem);
}

#[cfg(kani)]
mod kani_proofs {
    use super::*;

    #[kani::proof]
    fn kani_amount_min_decimals_bounded() {
        let u: u64 = kani::any();
        let d: u8 = kani::any();
        if let Ok(a) = AmountMin::parse(u, d) {
            kani::assert(a.decimals() <= 18, "decimals must be <= 18");
        }
    }
}
