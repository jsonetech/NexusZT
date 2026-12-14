#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuorumShare {
    pub index: u32,
    pub signer_id: String,
    pub signature: Vec<u8>,
}

/// Pure k-of-n quorum verification helper (distinct signer indices).
pub fn verify_quorum_threshold(shares: &[QuorumShare], required_k: usize) -> bool {
    if required_k == 0 || shares.len() < required_k {
        return false;
    }
    let mut seen = std::collections::HashSet::new();
    for s in shares {
        if s.signature.is_empty() || !seen.insert(s.index) {
            return false;
        }
    }
    seen.len() >= required_k
}
