//! Network layer: WireGuard (`gotatun`), Shadowsocks (`shadowsocks-rust`), and
//! outbound tunnel health management.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod shadowsocks;
pub mod wireguard;

use nexus_core::config::NetworkConfig;
pub use shadowsocks::ShadowsocksProxy;
pub use wireguard::WireGuardTunnel;

/// Errors produced by `nexus-network`.
#[derive(Debug, thiserror::Error)]
pub enum NetworkError {
    /// Invalid socket or server endpoint.
    #[error("invalid network endpoint: {0}")]
    InvalidEndpoint(String),

    /// Invalid or missing cryptographic key/password.
    #[error("invalid network key: {0}")]
    InvalidKey(String),

    /// Unsupported Shadowsocks cipher method.
    #[error("unsupported shadowsocks cipher: {0}")]
    UnsupportedCipher(String),
}

/// Manages optional WireGuard and Shadowsocks outbound transports.
#[derive(Debug, Clone, Default)]
pub struct NetworkManager {
    wireguard: Option<WireGuardTunnel>,
    shadowsocks: Option<ShadowsocksProxy>,
}

impl NetworkManager {
    /// Build a [`NetworkManager`] from `config`, validating any configured tunnel.
    ///
    /// # Errors
    ///
    /// Returns [`NetworkError`] if a configured WireGuard or Shadowsocks section
    /// is invalid.
    pub fn from_config(config: &NetworkConfig) -> Result<Self, NetworkError> {
        let wireguard = config
            .wireguard
            .as_ref()
            .map(WireGuardTunnel::from_config)
            .transpose()?;
        let shadowsocks = config
            .shadowsocks
            .as_ref()
            .map(ShadowsocksProxy::from_config)
            .transpose()?;
        Ok(Self {
            wireguard,
            shadowsocks,
        })
    }

    /// Active WireGuard tunnel, if configured.
    #[must_use]
    pub const fn wireguard(&self) -> Option<&WireGuardTunnel> {
        self.wireguard.as_ref()
    }

    /// Active Shadowsocks proxy, if configured.
    #[must_use]
    pub const fn shadowsocks(&self) -> Option<&ShadowsocksProxy> {
        self.shadowsocks.as_ref()
    }

    /// Outbound proxy address if Shadowsocks is configured.
    #[must_use]
    pub fn outbound_proxy_addr(&self) -> Option<&str> {
        self.shadowsocks.as_ref().map(ShadowsocksProxy::server)
    }

    /// Whether every configured transport is healthy (returns `true` when no
    /// tunnel is configured as well).
    #[must_use]
    pub fn is_healthy(&self) -> bool {
        self.wireguard
            .as_ref()
            .is_none_or(WireGuardTunnel::is_active)
            && self
                .shadowsocks
                .as_ref()
                .is_none_or(ShadowsocksProxy::is_active)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::engine::general_purpose::STANDARD;
    use base64::Engine as _;
    use nexus_core::config::{ShadowsocksConfig, WireGuardConfig};

    #[test]
    fn validates_wireguard_and_shadowsocks_configs() {
        let key = STANDARD.encode([7u8; 32]);
        let cfg = NetworkConfig {
            wireguard: Some(WireGuardConfig {
                private_key: key.clone(),
                peer_public_key: key,
                endpoint: "127.0.0.1:51820".to_owned(),
            }),
            shadowsocks: Some(ShadowsocksConfig {
                server: "127.0.0.1:8388".to_owned(),
                password: "secret".to_owned(),
                method: "aes-256-gcm".to_owned(),
            }),
        };
        let mgr = NetworkManager::from_config(&cfg).expect("valid config should build");
        assert!(mgr.is_healthy());
        assert_eq!(mgr.outbound_proxy_addr(), Some("127.0.0.1:8388"));
    }

    #[test]
    fn empty_network_config_is_healthy() {
        let mgr = NetworkManager::from_config(&NetworkConfig::default()).expect("empty ok");
        assert!(mgr.is_healthy());
        assert!(mgr.outbound_proxy_addr().is_none());
    }
}
