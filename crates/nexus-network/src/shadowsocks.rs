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
            server: config.server.clone(),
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
