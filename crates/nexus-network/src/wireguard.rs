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

#[cfg(test)]
mod tests {
    use super::*;

    fn key(byte: u8, len: usize) -> String {
        STANDARD.encode(vec![byte; len])
    }

    fn config() -> WireGuardConfig {
        WireGuardConfig {
            private_key: key(1, 32),
            peer_public_key: key(2, 32),
            endpoint: "203.0.113.7:51820".to_owned(),
        }
    }

    fn refused(config: &WireGuardConfig) -> NetworkError {
        WireGuardTunnel::from_config(config).expect_err("this config must be refused")
    }

    #[test]
    fn a_valid_config_keeps_the_endpoint_and_the_peer_key_and_carries_no_traffic() {
        let tunnel = WireGuardTunnel::from_config(&config()).expect("valid");
        assert_eq!(
            tunnel.endpoint(),
            "203.0.113.7:51820"
                .parse::<SocketAddr>()
                .expect("an address")
        );
        assert_eq!(tunnel.peer_public_key(), &[2u8; 32]);
        assert!(!tunnel.is_active());
    }

    #[test]
    fn ipv6_endpoints_are_accepted() {
        let config = WireGuardConfig {
            endpoint: "[2001:db8::1]:51820".to_owned(),
            ..config()
        };
        let tunnel = WireGuardTunnel::from_config(&config).expect("valid");
        assert_eq!(tunnel.endpoint().port(), 51820);
        assert!(tunnel.endpoint().is_ipv6());
    }

    #[test]
    fn keys_are_trimmed_before_they_are_decoded() {
        // A key that came from a file or from `${VAR}` often ends in a newline.
        let config = WireGuardConfig {
            private_key: format!("  {}\n", key(1, 32)),
            peer_public_key: format!("\t{} \r\n", key(2, 32)),
            ..config()
        };
        let tunnel = WireGuardTunnel::from_config(&config).expect("valid");
        assert_eq!(tunnel.peer_public_key(), &[2u8; 32]);
    }

    #[test]
    fn an_endpoint_must_be_an_ip_address_and_a_port() {
        for bad in [
            "",
            "vpn.example.com:51820", // a host name: only addresses are accepted
            "203.0.113.7",
            "203.0.113.7:",
            ":51820",
            "203.0.113.7:99999",
            "203.0.113.7:51820 ",
        ] {
            let config = WireGuardConfig {
                endpoint: bad.to_owned(),
                ..config()
            };
            match refused(&config) {
                NetworkError::InvalidEndpoint(message) => {
                    assert!(message.starts_with(bad), "{message:?} should name {bad:?}");
                }
                other => panic!("{bad:?}: expected InvalidEndpoint, got {other:?}"),
            }
        }
    }

    #[test]
    fn a_private_key_must_be_32_bytes_of_base64() {
        for (bad, why) in [
            ("", "empty"),
            ("not base64 at all!", "not base64"),
            (key(1, 31).as_str(), "31 bytes"),
            (key(1, 33).as_str(), "33 bytes"),
            (key(1, 64).as_str(), "64 bytes"),
        ] {
            let config = WireGuardConfig {
                private_key: bad.to_owned(),
                ..config()
            };
            match refused(&config) {
                NetworkError::InvalidKey(message) => {
                    assert!(message.contains("private_key"), "{why}: {message}");
                    assert!(!message.contains("peer_public_key"), "{why}: {message}");
                }
                other => panic!("{why}: expected InvalidKey, got {other:?}"),
            }
        }
    }

    #[test]
    fn a_peer_public_key_must_be_32_bytes_of_base64() {
        for (bad, why) in [
            ("", "empty"),
            ("not base64 at all!", "not base64"),
            (key(2, 31).as_str(), "31 bytes"),
            (key(2, 33).as_str(), "33 bytes"),
        ] {
            let config = WireGuardConfig {
                peer_public_key: bad.to_owned(),
                ..config()
            };
            match refused(&config) {
                NetworkError::InvalidKey(message) => {
                    assert!(message.contains("peer_public_key"), "{why}: {message}");
                }
                other => panic!("{why}: expected InvalidKey, got {other:?}"),
            }
        }
    }

    #[test]
    fn the_checks_run_endpoint_first_then_private_key_then_peer_key() {
        let all_bad = WireGuardConfig {
            private_key: "bad".to_owned(),
            peer_public_key: "bad".to_owned(),
            endpoint: "bad".to_owned(),
        };
        assert!(matches!(
            refused(&all_bad),
            NetworkError::InvalidEndpoint(_)
        ));
        let keys_bad = WireGuardConfig {
            endpoint: config().endpoint,
            ..all_bad
        };
        assert!(
            matches!(refused(&keys_bad), NetworkError::InvalidKey(m) if m.contains("private_key"))
        );
    }

    #[test]
    fn a_refused_key_is_never_repeated_in_the_error() {
        // The right length for the wrong reason, and text that is plainly a secret.
        let secrets = [
            key(9, 31),
            key(9, 33),
            "s3cr3t-looking-text-that-is-not-base64".to_owned(),
        ];
        for secret in &secrets {
            for config in [
                WireGuardConfig {
                    private_key: secret.clone(),
                    ..config()
                },
                WireGuardConfig {
                    peer_public_key: secret.clone(),
                    ..config()
                },
            ] {
                let error = refused(&config);
                assert!(
                    !error.to_string().contains(secret.as_str()),
                    "{error} repeats the key"
                );
                assert!(!format!("{error:?}").contains(secret.as_str()));
            }
        }
    }
}
