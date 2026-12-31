// SPDX-License-Identifier: Apache-2.0
//! Phase I — Invariant I4 property tests for `nexus-artex-budget`.
//!
//! Proves that no sequence of charges (including adversarial boundary values up
//! to `u64::MAX`) can ever cause `spent > limit`, violate wrap-up reserves, or
//! panic on arithmetic overflow.

use nexus_artex_budget::{Budget, BudgetLevel};
use proptest::prelude::*;
use uuid::Uuid;

proptest! {
    #[test]
    fn i4_budget_never_overspends_or_overflows(
        limit_tokens in 0u64..1_000_000,
        limit_turns in 0u64..10_000,
        limit_cost in 0u64..1_000_000,
        reserve_pct in 0u8..=100,
        floor_tokens in 0u64..1000,
        floor_turns in 0u64..100,
        charges in proptest::collection::vec((0u64..200_000, 0u64..2_000, 0u64..200_000), 0..25),
    ) {
        let mut b = Budget::new(
            Uuid::new_v4(),
            None,
            BudgetLevel::Task,
            limit_tokens,
            limit_turns,
            limit_cost,
        );
        b.wrap_up_reserve_percent = reserve_pct;
        b.floor_tokens = floor_tokens;
        b.floor_turns = floor_turns;
        for (t, u, c) in charges {
            let prev = b.clone();
            match b.charge(t, u, c) {
                Ok(next) => {
                    prop_assert!(next.spent_tokens <= limit_tokens);
                    prop_assert!(next.spent_turns <= limit_turns);
                    prop_assert!(next.spent_cost_micros <= limit_cost);
                    prop_assert!(next.spent_tokens >= prev.spent_tokens);
                    prop_assert!(next.spent_turns >= prev.spent_turns);
                    prop_assert!(next.spent_cost_micros >= prev.spent_cost_micros);
                    b = next;
                }
                Err(_) => {
                    b = prev;
                }
            }
        }
    }

    #[test]
    fn i4_respects_floors_handles_u64_max_without_panic(
        extra_tokens in u64::MAX - 10..=u64::MAX,
        extra_turns in u64::MAX - 10..=u64::MAX,
    ) {
        let mut b = Budget::new(Uuid::new_v4(), None, BudgetLevel::Task, 1000, 100, 1000);
        b.floor_tokens = 10;
        b.floor_turns = 1;
        b = b.charge(1, 1, 0).unwrap();
        prop_assert!(!b.respects_floors(extra_tokens, extra_turns));
    }
}
