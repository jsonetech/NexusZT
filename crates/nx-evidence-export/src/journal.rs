//! Local journal entry mirror for the Block 2 exporter.
//!
//! Reconciliation note: `nx-effects` (which owns the canonical `journal::Entry`
//! in Block 3 / T3.2) does not exist yet in this checkout. Keeping this small
//! structural mirror here lets the exporter and E2E gates run now without
//! introducing a forward dependency. When `nx-effects` is materialized, switch
//! `bundle::ExportInput::entries` to `&[nx_effects::journal::Entry]`.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Entry {
    pub seq: u64,
    pub ts: u64,
    pub fence: u64,
    pub kind: String,
    pub payload: Value,
    pub prev_hash: String,
    pub hash: String,
}

impl Entry {
    /// Canonical JSON of the entry with `hash` cleared, matching the Go
    /// synthetic generator's `entry` hash computation (field order fixed,
    /// sorted object keys, compact encoding, no HTML escaping).
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut e = self.clone();
        e.hash.clear();
        serde_json::to_vec(&e).expect("entry serialization cannot fail")
    }

    /// Computes and stores the chain hash from all preceding fields.
    pub fn compute_hash(mut self) -> Self {
        self.hash = sha256_hex(&self.canonical_bytes());
        self
    }
}

pub fn sha256_hex(data: &[u8]) -> String {
    crate::merkle::hex(&Sha256::digest(data))
}
