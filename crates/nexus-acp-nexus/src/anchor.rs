// SPDX-License-Identifier: Apache-2.0
#![allow(missing_docs)]

use sha2::{Digest, Sha256};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnchorStatus {
    Anchored { root: [u8; 32], tsa_token: Vec<u8> },
    Pending { root: [u8; 32], reason: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TsaResponse {
    pub status_granted: bool,
    pub message_imprint: [u8; 32],
    pub cert_valid_now: bool,
    pub cert_not_revoked: bool,
    pub signature_valid: bool,
    pub token_bytes: Vec<u8>,
}

/// RFC 3161 §2.4.2 5-point mandatory verification.
/// Explicitly enforces certificate validity (`notBefore`/`notAfter`) and revocation.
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
/// Never falls back to an unsigned local clock; returns `AnchorStatus::Pending` if all fail.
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
pub fn merkle_root_rfc6962(leaves: &[[u8; 32]]) -> [u8; 32] {
    if leaves.is_empty() {
        return Sha256::digest([]).into();
    }
    let mut level: Vec<[u8; 32]> = leaves
        .iter()
        .map(|leaf| {
            let mut h = Sha256::new();
            h.update([0x00]);
            h.update(leaf);
            h.finalize().into()
        })
        .collect();

    while level.len() > 1 {
        let mut next = Vec::with_capacity(level.len().div_ceil(2));
        for pair in level.chunks(2) {
            if pair.len() == 2 {
                let mut h = Sha256::new();
                h.update([0x01]);
                h.update(pair[0]);
                h.update(pair[1]);
                next.push(h.finalize().into());
            } else {
                next.push(pair[0]);
            }
        }
        level = next;
    }
    level[0]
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
