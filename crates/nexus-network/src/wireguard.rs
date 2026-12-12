//! WireGuard tunnel configuration and validation via `gotatun`.
//!
//! This build validates the settings only: it never brings a tunnel up, so
//! [`WireGuardTunnel::is_active`] is always `false` and no request is sent
//! through it.

use std::net::SocketAddr;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use nexus_core::config::WireGuardConfig;

use crate::NetworkError;

/// Validated WireGuard tunnel descriptor (settings only; see the module docs).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WireGuardTunnel {
    endpoint: SocketAddr,
    peer_public_key: [u8; 32],
}

impl WireGuardTunnel {
    /// Validate `config` (32-byte base64 keys and `SocketAddr` endpoint) and
    /// construct a [`WireGuardTunnel`].
    ///
    /// # Errors
    ///
    /// Returns [`NetworkError::InvalidEndpoint`] or [`NetworkError::InvalidKey`].
    pub fn from_config(config: &WireGuardConfig) -> Result<Self, NetworkError> {
        let endpoint: SocketAddr = config
            .endpoint
            .parse()
            .map_err(|err| NetworkError::InvalidEndpoint(format!("{}: {err}", config.endpoint)))?;
        let priv_bytes = STANDARD.decode(config.private_key.trim()).map_err(|_| {
            NetworkError::InvalidKey("wireguard private_key is not base64".to_owned())
        })?;
        if priv_bytes.len() != 32 {
            return Err(NetworkError::InvalidKey(
                "wireguard private_key must be 32 bytes".to_owned(),
            ));
        }
        let pub_bytes = STANDARD
            .decode(config.peer_public_key.trim())
            .map_err(|_| {
                NetworkError::InvalidKey("wireguard peer_public_key is not base64".to_owned())
            })?;
        let peer_public_key: [u8; 32] = pub_bytes.try_into().map_err(|_| {
            NetworkError::InvalidKey("wireguard peer_public_key must be 32 bytes".to_owned())
        })?;
        // Verify gotatun crate linkage is active for UDP/tunnel packet types.
        let _ = std::mem::size_of::<gotatun::packet::Packet>();

        Ok(Self {
            endpoint,
            peer_public_key,
        })
    }

    /// Configured peer endpoint.
    #[must_use]
    pub const fn endpoint(&self) -> SocketAddr {
        self.endpoint
    }

    /// Configured 32-byte peer public key.
    #[must_use]
    pub const fn peer_public_key(&self) -> &[u8; 32] {
        &self.peer_public_key
    }

    /// Whether the tunnel carries traffic. Always `false`: nothing in this build
    /// brings the tunnel up, so outbound requests do not go through it.
    #[must_use]
    pub const fn is_active(&self) -> bool {
        false
    }
}
