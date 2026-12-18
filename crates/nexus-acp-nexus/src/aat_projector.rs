// SPDX-License-Identifier: Apache-2.0
#![allow(missing_docs)]

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AatRecord {
    pub seq: u64,
    pub parent_record_id: Option<String>,
    pub prev_hash: Option<String>,
    pub policy_id: String,
    pub input_hash: String,
    pub aat_kid: String,
}

/// Idempotent projector from authoritative v1.2 chain to derived AAT format.
/// Translates `64*0` genesis `prevHash` to `None` (`null` in JSON) and computes RFC 7638-style `aat_kid`.
#[derive(Default)]
pub struct AatProjector {
    seen: HashSet<(String, u64)>,
    records: Vec<AatRecord>,
}

impl AatProjector {
    pub fn project(
        &mut self,
        session_id: &str,
        seq: u64,
        prev_hash: &str,
        policy_hash: &str,
        request_hash: &str,
        pubkey_bytes: &[u8],
    ) -> bool {
        if !self.seen.insert((session_id.to_string(), seq)) {
            return false; // idempotent
        }

        let is_genesis = seq == 0 && prev_hash.chars().all(|c| c == '0');
        let parent_record_id = if is_genesis {
            None
        } else {
            Some(format!("{session_id}:{}", seq.saturating_sub(1)))
        };
        let aat_prev_hash = if is_genesis {
            None
        } else {
            Some(prev_hash.to_string())
        };

        let mut h = Sha256::new();
        h.update(pubkey_bytes);
        let aat_kid = nexus_acp::encode_hex(&h.finalize());

        self.records.push(AatRecord {
            seq,
            parent_record_id,
            prev_hash: aat_prev_hash,
            policy_id: policy_hash.to_string(),
            input_hash: request_hash.to_string(),
            aat_kid,
        });
        true
    }

    pub fn records(&self) -> &[AatRecord] {
        &self.records
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn genesis_translates_to_null_and_is_idempotent() {
        let mut proj = AatProjector::default();
        let genesis_prev = "0".repeat(64);
        assert!(proj.project("s1", 0, &genesis_prev, "pol1", "req1", b"pk"));
        assert!(!proj.project("s1", 0, &genesis_prev, "pol1", "req1", b"pk"));
        assert_eq!(proj.records().len(), 1);
        assert_eq!(proj.records()[0].prev_hash, None);
        assert_eq!(proj.records()[0].parent_record_id, None);
    }
}
