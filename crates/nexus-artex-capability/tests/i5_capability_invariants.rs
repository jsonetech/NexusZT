// SPDX-License-Identifier: Apache-2.0
//! Phase I — Invariant I5 property tests for `nexus-artex-capability`.
//!
//! Proves that no capability with empty `proving_ids` / `traffic_refs` or
//! `verified = false` or status != `Held` can ever satisfy a goal.

use nexus_artex_capability::CapabilityRecord;
use nexus_artex_core::{CapabilityPayload, CapabilityStatus};
use proptest::prelude::*;
use uuid::Uuid;

fn make_payload(
    status: CapabilityStatus,
    verified: bool,
    proving_count: usize,
    traffic_refs: Vec<String>,
) -> CapabilityPayload {
    let proving_ids: Vec<Uuid> = (0..proving_count).map(|_| Uuid::new_v4()).collect();
    CapabilityPayload {
        verb: "read".to_string(),
        object: "secret".to_string(),
        holder: "agent".to_string(),
        status,
        precondition: String::new(),
        evidence: "ev".to_string(),
        confidence: "high".to_string(),
        verified,
        close_reason: String::new(),
        proving_ids,
        traffic_refs,
    }
}

proptest! {
    #[test]
    fn i5_unverified_or_unproven_capability_never_satisfies_goal(
        status_idx in 0u8..3,
        verified in any::<bool>(),
        proving_count in 0usize..4,
        traffic_refs in proptest::collection::vec("[a-z0-9-]{1,12}", 0..4),
    ) {
        let status = match status_idx {
            0 => CapabilityStatus::Held,
            1 => CapabilityStatus::Required,
            _ => CapabilityStatus::Closed,
        };
        let has_proof = proving_count > 0 || !traffic_refs.is_empty();
        let rec = CapabilityRecord::new(
            Uuid::new_v4(),
            Uuid::new_v4(),
            make_payload(status, verified, proving_count, traffic_refs),
        );
        let satisfies = rec.satisfies_goal();
        if status != CapabilityStatus::Held || !verified || !has_proof {
            prop_assert!(
                !satisfies,
                "I5 violated: status={status:?} verified={verified} has_proof={has_proof}"
            );
        }
    }
}
