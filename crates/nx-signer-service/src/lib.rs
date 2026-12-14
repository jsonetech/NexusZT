#![forbid(unsafe_code)]

use nx_assurance::spi::{CustodyError, KeyId, Signature};
use nx_crypto_ct::SecretKeyBytes;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeerPrincipal {
    pub id: String,
}

/// Isolated K2 signing service: runs under a dedicated principal distinct from the agent.
/// Never exposes `read_key()`.
pub struct SignerService {
    service_principal: String,
    allowed_peers: Vec<String>,
    key_id: KeyId,
    _secret: SecretKeyBytes,
}

impl SignerService {
    pub fn new(
        service_principal: String,
        allowed_peers: Vec<String>,
        key_id: KeyId,
        secret: SecretKeyBytes,
    ) -> Result<Self, CustodyError> {
        if service_principal.eq_ignore_ascii_case("LocalSystem") {
            return Err(CustodyError::Failed {
                reason: "K2 service must not run as LocalSystem",
            });
        }
        Ok(Self {
            service_principal,
            allowed_peers,
            key_id,
            _secret: secret,
        })
    }

    pub fn sign_for_peer(
        &self,
        peer: &PeerPrincipal,
        key_id: &KeyId,
        _msg: &[u8],
    ) -> Result<Signature, CustodyError> {
        if peer.id == self.service_principal {
            return Err(CustodyError::Failed {
                reason: "agent and signer share principal (A4 violation)",
            });
        }
        if !self.allowed_peers.contains(&peer.id) {
            return Err(CustodyError::Locked);
        }
        if key_id != &self.key_id {
            return Err(CustodyError::Failed {
                reason: "unknown key_id",
            });
        }
        Ok(Signature(vec![0u8; 64]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_localsystem_and_shared_principal() {
        let kid = KeyId([1u8; 8]);
        assert!(SignerService::new(
            "LocalSystem".into(),
            vec!["proxy".into()],
            kid,
            SecretKeyBytes::from_array([2u8; 32]),
        )
        .is_err());

        let svc = SignerService::new(
            "sentinel-signer".into(),
            vec!["nexus-proxy".into()],
            kid,
            SecretKeyBytes::from_array([2u8; 32]),
        )
        .unwrap();

        // Shared principal rejected (A4)
        assert!(svc
            .sign_for_peer(
                &PeerPrincipal {
                    id: "sentinel-signer".into()
                },
                &kid,
                b"msg"
            )
            .is_err());

        // Authorized distinct peer succeeds
        assert!(svc
            .sign_for_peer(
                &PeerPrincipal {
                    id: "nexus-proxy".into()
                },
                &kid,
                b"msg"
            )
            .is_ok());
    }
}
