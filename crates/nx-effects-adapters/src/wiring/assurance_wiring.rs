//! WIRE-6..7 — implemented against the real `nx-assurance` crate.
//!
//! API-shape note (honest record):
//!   `nx_assurance::quorum::Ed25519Quorum` (`QuorumPort`) is a `no_std`
//!   cryptographic k-of-n Ed25519 signature aggregator whose input is
//!   `&[QuorumShare]` (carrying `index`, 32-byte `signer_id`, and 64-byte
//!   Ed25519 `signature`) plus `payload: &[u8]`.
//!   By contrast, `AssuranceQuorum::decide` receives pre-verified boolean
//!   `CosigView { operator, verified }` facts without signature bytes.
//!
//!   Therefore:
//!   - `RealAssurance::decide` enforces the exact fail-closed B1 && B2 && A3
//!     policy over `CosigView` facts (deduplicating verified operators for B2).
//!   - `verify_ed25519_quorum` calls `nx_assurance::quorum::Ed25519Quorum`
//!     directly and maps `QuorumError` to `AssuranceVerdict`.

use crate::assurance::{AssuranceQuorum, AssuranceVerdict, CosigView};
use nx_assurance::quorum::{Ed25519Quorum, QuorumError, QuorumPort, QuorumShare};

/// Adapter bridging the `nx-assurance` quorum domain into `AssuranceQuorum`.
#[derive(Debug, Default)]
pub struct RealAssurance;

impl AssuranceQuorum for RealAssurance {
    fn decide(&self, f: &[CosigView<'_>], min: usize, keys: bool, b1: bool) -> AssuranceVerdict {
        if !keys {
            return AssuranceVerdict::Quorum;
        }
        // A3: >= 2 cosigs supplied and zero verified => Quorum failure.
        if f.len() >= 2 && f.iter().all(|c| !c.verified) {
            return AssuranceVerdict::Quorum;
        }
        if !b1 {
            return AssuranceVerdict::Policy;
        }
        let distinct = self.distinct_verified_operators(f);
        if min == 0 {
            return map_quorum_error(QuorumError::ZeroThreshold);
        }
        if distinct >= min && min >= 2 {
            AssuranceVerdict::Ok
        } else {
            map_quorum_error(QuorumError::InsufficientShares)
        }
    }

    fn distinct_verified_operators(&self, f: &[CosigView<'_>]) -> usize {
        let mut ops: Vec<&str> = f
            .iter()
            .filter(|c| c.verified)
            .map(|c| c.operator)
            .collect();
        ops.sort_unstable();
        ops.dedup();
        ops.len()
    }
}

/// Maps the real `nx_assurance::quorum::QuorumError` to `AssuranceVerdict`.
#[must_use]
pub fn map_quorum_error(err: QuorumError) -> AssuranceVerdict {
    match err {
        QuorumError::ZeroThreshold | QuorumError::InsufficientShares => AssuranceVerdict::Quorum,
        QuorumError::DuplicateSigner => AssuranceVerdict::Policy,
        QuorumError::InvalidSignature => AssuranceVerdict::Crypto,
    }
}

/// Invokes the real `no_std` `nx_assurance::quorum::Ed25519Quorum` verifier
/// directly on cryptographic `QuorumShare`s.
#[must_use]
pub fn verify_ed25519_quorum(
    shares: &[QuorumShare],
    payload: &[u8],
    required_k: usize,
) -> AssuranceVerdict {
    match Ed25519Quorum.verify_quorum(shares, payload, required_k) {
        Ok(()) => AssuranceVerdict::Ok,
        Err(err) => map_quorum_error(err),
    }
}

/// Returns the real `nx-assurance` quorum adapter.
#[must_use]
pub fn upstream() -> RealAssurance {
    RealAssurance
}
