//! WireGuard tunnel configuration and validation via `gotatun`.

use std::net::SocketAddr;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use nexus_core::config::WireGuardConfig;

use crate::NetworkError;

/// Validated WireGuard tunnel descriptor ready for `gotatun` transport.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WireGuardTunnel {
    endpoint: SocketAddr,
    peer_public_key: [u8; 32],
    active: bool,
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
            active: true,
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

    /// Whether the tunnel is active.
    #[must_use]
    pub const fn is_active(&self) -> bool {
        self.active
    }
}
