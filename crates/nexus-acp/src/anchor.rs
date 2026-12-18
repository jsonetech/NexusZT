// SPDX-License-Identifier: Apache-2.0
//! External anchoring of checkpoints: RFC 3161 timestamp verification, TSA
//! failover, and the legacy RFC 6962 root helper.
//!
//! These are the pure verification primitives of an anchor: transport and
//! token parsing live outside the invariant layer, in the composition root
//! that implements [`crate::spi::Anchor`].

use crate::merkle::{leaf_hash_bytes, merkle_root};

/// Outcome of trying to anchor a checkpoint root with one or more TSAs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnchorStatus {
    /// A TSA granted a token over the root.
    Anchored {
        /// The anchored Merkle root.
        root: [u8; 32],
        /// The TSA timestamp token.
        tsa_token: Vec<u8>,
    },
    /// No TSA could anchor the root; the caller MUST treat this as unanchored.
    Pending {
        /// The Merkle root that is still unanchored.
        root: [u8; 32],
        /// Why every provider failed, in order.
        reason: String,
    },
}

/// Parsed fields of an RFC 3161 timestamp response.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TsaResponse {
    /// `status` of the response is `granted`.
    pub status_granted: bool,
    /// `messageImprint` of the token, which must equal the anchored root.
    pub message_imprint: [u8; 32],
    /// The TSA certificate is valid at the current time.
    pub cert_valid_now: bool,
    /// The TSA certificate is not revoked (or revocation status is fresh).
    pub cert_not_revoked: bool,
    /// The token signature verifies against the TSA certificate.
    pub signature_valid: bool,
    /// The encoded timestamp token.
    pub token_bytes: Vec<u8>,
}

/// RFC 3161 §2.4.2 5-point mandatory verification.
///
/// Checks the granted status, the message imprint against `expected_root`,
/// certificate validity (`notBefore`/`notAfter`) and revocation, and the
/// token signature. Returns the first failing check as a static reason.
///
/// # Errors
///
/// Returns `Err(reason)` naming the first check that failed.
pub fn verify_tsa_token_rfc3161(
    resp: &TsaResponse,
    expected_root: &[u8; 32],
) -> Result<(), &'static str> {
    if !resp.status_granted {
        return Err("tsa status not granted");
    }
    if &resp.message_imprint != expected_root {
        return Err("tsa messageImprint mismatch");
    }
    if !resp.cert_valid_now {
        return Err("tsa certificate expired or not yet valid");
    }
    if !resp.cert_not_revoked {
        return Err("tsa certificate revoked or OCSP unavailable");
    }
    if !resp.signature_valid {
        return Err("tsa signature invalid");
    }
    Ok(())
}

/// Deterministic ordered failover across TSA providers.
///
/// Providers are tried in order and the first granted, fully verified token
/// wins. Never falls back to an unsigned local clock; returns
/// [`AnchorStatus::Pending`] if all fail, so callers fail closed instead of
/// treating the local clock as proof.
pub fn anchor_with_failover<F>(root: [u8; 32], providers: &[F]) -> AnchorStatus
where
    F: Fn(&[u8; 32]) -> Result<TsaResponse, &'static str>,
{
    let mut last_err = "no TSA providers configured";
    for provider in providers {
        match provider(&root) {
            Ok(resp) => match verify_tsa_token_rfc3161(&resp, &root) {
                Ok(()) => {
                    return AnchorStatus::Anchored {
                        root,
                        tsa_token: resp.token_bytes,
                    };
                }
                Err(e) => last_err = e,
            },
            Err(e) => last_err = e,
        }
    }
    AnchorStatus::Pending {
        root,
        reason: last_err.to_string(),
    }
}

/// Computes an RFC 6962-compatible Merkle tree root over leaf hashes.
///
/// Each input is hashed with the leaf domain first (`SHA-256(0x00 || leaf)`),
/// then combined pairwise with the node domain, exactly like
/// [`merkle_root`] over [`leaf_hash_bytes`] of the same inputs. Kept for
/// callers of the original API; new code should use [`crate::merkle`].
#[must_use]
pub fn merkle_root_rfc6962(leaves: &[[u8; 32]]) -> [u8; 32] {
    let hashed: Vec<[u8; 32]> = leaves.iter().map(|leaf| leaf_hash_bytes(leaf)).collect();
    merkle_root(&hashed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merkle_root_is_deterministic() {
        let l1 = [1u8; 32];
        let l2 = [2u8; 32];
        let r1 = merkle_root_rfc6962(&[l1, l2]);
        let r2 = merkle_root_rfc6962(&[l1, l2]);
        assert_eq!(r1, r2);
        assert_ne!(r1, merkle_root_rfc6962(&[l2, l1]));
    }

    #[test]
    fn rfc6962_helper_agrees_with_the_rfc9162_tree() {
        for n in 0..9usize {
            let leaves: Vec<[u8; 32]> = (0..n).map(|i| [(i + 1) as u8; 32]).collect();
            let via_helper = merkle_root_rfc6962(&leaves);
            let via_merkle: Vec<[u8; 32]> = leaves.iter().map(|l| leaf_hash_bytes(l)).collect();
            assert_eq!(via_helper, merkle_root(&via_merkle), "n = {n}");
        }
    }

    #[test]
    fn tsa_failover_and_pending_semantics() {
        let root = [9u8; 32];
        type ProviderFn = fn(&[u8; 32]) -> Result<TsaResponse, &'static str>;
        let expired: ProviderFn = |r| {
            Ok(TsaResponse {
                status_granted: true,
                message_imprint: *r,
                cert_valid_now: false, // expired cert must fail
                cert_not_revoked: true,
                signature_valid: true,
                token_bytes: vec![1],
            })
        };
        let valid: ProviderFn = |r| {
            Ok(TsaResponse {
                status_granted: true,
                message_imprint: *r,
                cert_valid_now: true,
                cert_not_revoked: true,
                signature_valid: true,
                token_bytes: vec![42],
            })
        };

        let res = anchor_with_failover(root, &[expired, valid]);
        assert_eq!(
            res,
            AnchorStatus::Anchored {
                root,
                tsa_token: vec![42]
            }
        );

        let all_fail = anchor_with_failover(root, &[expired]);
        assert!(matches!(all_fail, AnchorStatus::Pending { .. }));
    }
}
