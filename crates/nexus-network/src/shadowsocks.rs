//! Shadowsocks outbound proxy configuration and validation (`shadowsocks-rust`).
//!
//! This build validates the settings only: it never connects to the server, so
//! [`ShadowsocksProxy::is_active`] is always `false` and no request is sent
//! through it.

use nexus_core::config::ShadowsocksConfig;

use crate::NetworkError;

/// Supported Shadowsocks AEAD ciphers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShadowsocksCipher {
    /// `aes-256-gcm`
    Aes256Gcm,
    /// `aes-128-gcm`
    Aes128Gcm,
    /// `chacha20-ietf-poly1305`
    ChaCha20IetfPoly1305,
    /// `2022-blake3-aes-128-gcm`
    Blake3Aes128Gcm,
    /// `2022-blake3-aes-256-gcm`
    Blake3Aes256Gcm,
}

impl ShadowsocksCipher {
    /// Parse a Shadowsocks cipher method name.
    ///
    /// # Errors
    ///
    /// Returns [`NetworkError::UnsupportedCipher`] for unknown methods.
    pub fn parse(method: &str) -> Result<Self, NetworkError> {
        match method.trim().to_ascii_lowercase().as_str() {
            "aes-256-gcm" => Ok(Self::Aes256Gcm),
            "aes-128-gcm" => Ok(Self::Aes128Gcm),
            "chacha20-ietf-poly1305" => Ok(Self::ChaCha20IetfPoly1305),
            "2022-blake3-aes-128-gcm" => Ok(Self::Blake3Aes128Gcm),
            "2022-blake3-aes-256-gcm" => Ok(Self::Blake3Aes256Gcm),
            _ => Err(NetworkError::UnsupportedCipher(method.to_owned())),
        }
    }
}

/// Validated Shadowsocks outbound proxy descriptor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShadowsocksProxy {
    server: String,
    cipher: ShadowsocksCipher,
}

impl ShadowsocksProxy {
    /// Validate `config` (non-empty server, password, and supported AEAD cipher).
    ///
    /// # Errors
    ///
    /// Returns [`NetworkError`] if server, password, or cipher method is invalid.
    pub fn from_config(config: &ShadowsocksConfig) -> Result<Self, NetworkError> {
        if config.server.trim().is_empty() {
            return Err(NetworkError::InvalidEndpoint(
                "shadowsocks server is empty".to_owned(),
            ));
        }
        if config.password.is_empty() {
            return Err(NetworkError::InvalidKey(
                "shadowsocks password is empty".to_owned(),
            ));
        }
        let cipher = ShadowsocksCipher::parse(&config.method)?;
        let _ = shadowsocks_rust::VERSION;
        Ok(Self {
            // Checked trimmed, so stored trimmed: a trailing newline from a file or a `${VAR}`
            // would otherwise end up inside the address.
            server: config.server.trim().to_owned(),
            cipher,
        })
    }

    /// Configured proxy server address (`host:port`).
    #[must_use]
    pub fn server(&self) -> &str {
        &self.server
    }

    /// Validated Shadowsocks cipher.
    #[must_use]
    pub const fn cipher(&self) -> ShadowsocksCipher {
        self.cipher
    }

    /// Whether the proxy carries traffic. Always `false`: nothing in this build
    /// connects to the server, so outbound requests do not go through it.
    #[must_use]
    pub const fn is_active(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> ShadowsocksConfig {
        ShadowsocksConfig {
            server: "203.0.113.9:8388".to_owned(),
            password: "correct horse battery staple".to_owned(),
            method: "aes-256-gcm".to_owned(),
        }
    }

    #[test]
    fn every_supported_method_parses_to_its_own_cipher() {
        for (name, cipher) in [
            ("aes-256-gcm", ShadowsocksCipher::Aes256Gcm),
            ("aes-128-gcm", ShadowsocksCipher::Aes128Gcm),
            (
                "chacha20-ietf-poly1305",
                ShadowsocksCipher::ChaCha20IetfPoly1305,
            ),
            (
                "2022-blake3-aes-128-gcm",
                ShadowsocksCipher::Blake3Aes128Gcm,
            ),
            (
                "2022-blake3-aes-256-gcm",
                ShadowsocksCipher::Blake3Aes256Gcm,
            ),
        ] {
            assert_eq!(
                ShadowsocksCipher::parse(name).expect(name),
                cipher,
                "{name}"
            );
        }
    }

    #[test]
    fn method_names_ignore_case_and_surrounding_space() {
        assert_eq!(
            ShadowsocksCipher::parse("  AES-256-GCM\n").expect("valid"),
            ShadowsocksCipher::Aes256Gcm
        );
        assert_eq!(
            ShadowsocksCipher::parse("ChaCha20-IETF-Poly1305").expect("valid"),
            ShadowsocksCipher::ChaCha20IetfPoly1305
        );
    }

    #[test]
    fn legacy_and_unknown_methods_are_refused_with_the_name_as_written() {
        // Stream ciphers and the like have no integrity protection: only AEAD methods pass.
        for bad in [
            "",
            "rc4-md5",
            "aes-256-cfb",
            "chacha20",
            "table",
            " Aes256Gcm ",
        ] {
            match ShadowsocksCipher::parse(bad) {
                Err(NetworkError::UnsupportedCipher(name)) => assert_eq!(name, bad),
                other => panic!("{bad:?}: expected UnsupportedCipher, got {other:?}"),
            }
        }
    }

    #[test]
    fn a_valid_config_keeps_the_server_and_the_cipher_and_carries_no_traffic() {
        // Not the first method in the list, so that a cipher that was not kept would show.
        let config = ShadowsocksConfig {
            method: "2022-blake3-aes-128-gcm".to_owned(),
            ..config()
        };
        let proxy = ShadowsocksProxy::from_config(&config).expect("valid");
        assert_eq!(proxy.server(), "203.0.113.9:8388");
        assert_eq!(proxy.cipher(), ShadowsocksCipher::Blake3Aes128Gcm);
        assert!(!proxy.is_active());
    }

    #[test]
    fn a_server_is_stored_without_the_whitespace_it_was_checked_without() {
        let config = ShadowsocksConfig {
            server: " 203.0.113.9:8388\r\n".to_owned(),
            ..config()
        };
        let proxy = ShadowsocksProxy::from_config(&config).expect("valid");
        assert_eq!(proxy.server(), "203.0.113.9:8388");
    }

    #[test]
    fn an_empty_or_blank_server_is_refused() {
        for bad in ["", " ", "\t\n"] {
            let config = ShadowsocksConfig {
                server: bad.to_owned(),
                ..config()
            };
            assert!(
                matches!(
                    ShadowsocksProxy::from_config(&config),
                    Err(NetworkError::InvalidEndpoint(_))
                ),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn an_empty_password_is_refused() {
        let config = ShadowsocksConfig {
            password: String::new(),
            ..config()
        };
        match ShadowsocksProxy::from_config(&config) {
            Err(NetworkError::InvalidKey(message)) => assert!(message.contains("password")),
            other => panic!("expected InvalidKey, got {other:?}"),
        }
    }

    #[test]
    fn an_unsupported_method_is_reported_after_the_server_and_password_pass() {
        let config = ShadowsocksConfig {
            method: "rc4-md5".to_owned(),
            ..config()
        };
        assert!(matches!(
            ShadowsocksProxy::from_config(&config),
            Err(NetworkError::UnsupportedCipher(name)) if name == "rc4-md5"
        ));
    }

    #[test]
    fn the_password_is_neither_kept_nor_shown() {
        let config = config();
        let proxy = ShadowsocksProxy::from_config(&config).expect("valid");
        // The descriptor holds no password; if a field is ever added for it, this fails until
        // its Debug output is redacted.
        assert!(!format!("{proxy:?}").contains(&config.password));

        let refused = ShadowsocksConfig {
            method: "rc4-md5".to_owned(),
            ..config.clone()
        };
        let error = ShadowsocksProxy::from_config(&refused).expect_err("refused");
        assert!(!error.to_string().contains(&config.password));
    }
}
