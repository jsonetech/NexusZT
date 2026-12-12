//! Network layer: WireGuard (`gotatun`) and Shadowsocks (`shadowsocks-rust`)
//! settings, and the health of the transports they describe.
//!
//! **Settings are validated, traffic is not routed.** Nothing here brings a
//! tunnel up or connects to a proxy: a configured transport is reported as not
//! carrying traffic ([`NetworkManager::unrouted_transports`]), and the gateway
//! refuses to start with one rather than send requests out directly while the
//! operator believes they are tunnelled.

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

    /// Whether every configured transport carries traffic. `true` when none is
    /// configured; `false` while a configured one is only validated (see
    /// [`unrouted_transports`](Self::unrouted_transports)).
    #[must_use]
    pub fn is_healthy(&self) -> bool {
        self.unrouted_transports().is_empty()
    }

    /// Names of the configured transports that do not carry traffic:
    /// `"wireguard"` and/or `"shadowsocks"`. In this build that is every
    /// configured transport.
    #[must_use]
    pub fn unrouted_transports(&self) -> Vec<&'static str> {
        let mut names = Vec::new();
        if self
            .wireguard
            .as_ref()
            .is_some_and(|tunnel| !tunnel.is_active())
        {
            names.push("wireguard");
        }
        if self
            .shadowsocks
            .as_ref()
            .is_some_and(|proxy| !proxy.is_active())
        {
            names.push("shadowsocks");
        }
        names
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
        assert_eq!(mgr.outbound_proxy_addr(), Some("127.0.0.1:8388"));
    }

    #[test]
    fn a_configured_transport_is_not_healthy_because_it_carries_no_traffic() {
        let key = STANDARD.encode([7u8; 32]);
        let wireguard = WireGuardConfig {
            private_key: key.clone(),
            peer_public_key: key,
            endpoint: "127.0.0.1:51820".to_owned(),
        };
        let shadowsocks = ShadowsocksConfig {
            server: "127.0.0.1:8388".to_owned(),
            password: "secret".to_owned(),
            method: "aes-256-gcm".to_owned(),
        };

        let only_wireguard = NetworkManager::from_config(&NetworkConfig {
            wireguard: Some(wireguard.clone()),
            shadowsocks: None,
        })
        .expect("valid");
        assert!(!only_wireguard.is_healthy());
        assert_eq!(only_wireguard.unrouted_transports(), ["wireguard"]);

        let only_shadowsocks = NetworkManager::from_config(&NetworkConfig {
            wireguard: None,
            shadowsocks: Some(shadowsocks.clone()),
        })
        .expect("valid");
        assert!(!only_shadowsocks.is_healthy());
        assert_eq!(only_shadowsocks.unrouted_transports(), ["shadowsocks"]);

        let both = NetworkManager::from_config(&NetworkConfig {
            wireguard: Some(wireguard),
            shadowsocks: Some(shadowsocks),
        })
        .expect("valid");
        assert_eq!(both.unrouted_transports(), ["wireguard", "shadowsocks"]);
    }

    fn valid_wireguard() -> WireGuardConfig {
        let key = STANDARD.encode([7u8; 32]);
        WireGuardConfig {
            private_key: key.clone(),
            peer_public_key: key,
            endpoint: "127.0.0.1:51820".to_owned(),
        }
    }

    fn valid_shadowsocks() -> ShadowsocksConfig {
        ShadowsocksConfig {
            server: "127.0.0.1:8388".to_owned(),
            password: "secret".to_owned(),
            method: "aes-256-gcm".to_owned(),
        }
    }

    #[test]
    fn a_bad_section_stops_the_manager_even_when_the_other_one_is_fine() {
        let bad_wireguard = NetworkManager::from_config(&NetworkConfig {
            wireguard: Some(WireGuardConfig {
                endpoint: "not an address".to_owned(),
                ..valid_wireguard()
            }),
            shadowsocks: Some(valid_shadowsocks()),
        });
        assert!(matches!(
            bad_wireguard,
            Err(NetworkError::InvalidEndpoint(_))
        ));

        let bad_shadowsocks = NetworkManager::from_config(&NetworkConfig {
            wireguard: Some(valid_wireguard()),
            shadowsocks: Some(ShadowsocksConfig {
                password: String::new(),
                ..valid_shadowsocks()
            }),
        });
        assert!(matches!(bad_shadowsocks, Err(NetworkError::InvalidKey(_))));
    }

    #[test]
    fn each_accessor_returns_only_what_was_configured() {
        let only_wireguard = NetworkManager::from_config(&NetworkConfig {
            wireguard: Some(valid_wireguard()),
            shadowsocks: None,
        })
        .expect("valid");
        assert!(only_wireguard.wireguard().is_some());
        assert!(only_wireguard.shadowsocks().is_none());
        assert!(only_wireguard.outbound_proxy_addr().is_none());

        let only_shadowsocks = NetworkManager::from_config(&NetworkConfig {
            wireguard: None,
            shadowsocks: Some(valid_shadowsocks()),
        })
        .expect("valid");
        assert!(only_shadowsocks.wireguard().is_none());
        assert!(only_shadowsocks.shadowsocks().is_some());
        assert_eq!(
            only_shadowsocks.outbound_proxy_addr(),
            Some("127.0.0.1:8388")
        );
    }

    #[test]
    fn errors_say_what_kind_of_thing_was_wrong() {
        assert_eq!(
            NetworkError::InvalidEndpoint("x".to_owned()).to_string(),
            "invalid network endpoint: x"
        );
        assert_eq!(
            NetworkError::InvalidKey("y".to_owned()).to_string(),
            "invalid network key: y"
        );
        assert_eq!(
            NetworkError::UnsupportedCipher("z".to_owned()).to_string(),
            "unsupported shadowsocks cipher: z"
        );
    }

    #[test]
    fn empty_network_config_is_healthy() {
        let mgr = NetworkManager::from_config(&NetworkConfig::default()).expect("empty ok");
        assert!(mgr.is_healthy());
        assert!(mgr.unrouted_transports().is_empty());
        assert!(mgr.outbound_proxy_addr().is_none());
    }
}
