//! Cryptographic providers for the NEXUS-ZT gateway.
//!
//! This crate wraps the process-wide rustls crypto provider backed by
//! `aws-lc-rs` and the audit-signing primitives used by the gateway. It is the
//! v5.0 replacement for the v3/v4 `ring` + `ed25519-dalek` stack, adding
//! FIPS 140-3 support (opt-in) and post-quantum key exchange (X25519MLKEM768)
//! without changing the rustls API.
//!
//! # Provider installation
//!
//! rustls requires exactly one process-wide [`rustls::crypto::CryptoProvider`]
//! to be installed before any TLS configuration is built. Call
//! [`install_crypto_provider`] once at process start. A second call is handled
//! gracefully with [`CryptoError::ProviderAlreadyInstalled`] rather than a
//! panic.
//!
//! # Post-quantum key exchange
//!
//! The `aws-lc-rs` default provider lists `X25519MLKEM768` as its first
//! (preferred) key-exchange group, so hybrid post-quantum key exchange is
//! negotiated by default. [`build_pqc_client_config`] and
//! [`build_pqc_server_config_with`] verify that the supplied provider actually
//! offers a post-quantum group and return [`CryptoError::PqcUnsupported`]
//! otherwise instead of fabricating a configuration knob.
//!
//! # Signing
//!
//! Audit entries are signed and verified with the same algorithm, ECDSA P-256
//! SHA-256, via [`AuditSigner`] and [`verify_audit_entry`]. This fixes the
//! roadmap defect that signed with ECDSA but verified with ML-DSA.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod ml_dsa;
mod signing;
mod tls;

pub use signing::{verify_audit_entry, verify_ed25519_receipt, AuditSigner, Ed25519ReceiptSigner};
pub use tls::{
    build_pqc_client_config, build_pqc_client_config_with, build_pqc_server_config_with,
    crypto_provider, install_crypto_provider,
};

/// Errors produced by the cryptographic layer.
#[derive(Debug, thiserror::Error)]
pub enum CryptoError {
    /// A process-wide crypto provider was already installed. The provider is a
    /// process singleton, so a second installation is a no-op reported as an
    /// error rather than a panic.
    #[error("a process-wide rustls crypto provider is already installed")]
    ProviderAlreadyInstalled,

    /// FIPS mode was requested, but this build was not compiled with the
    /// `fips` feature. Rebuild with `--features fips`, which requires `cmake`
    /// and a C toolchain to build the FIPS-validated AWS-LC module.
    #[error(
        "FIPS mode requested but this build lacks the `fips` feature; \
         rebuild with `--features fips` (requires cmake and a C toolchain)"
    )]
    FipsNotEnabled,

    /// The supplied key material was rejected by `aws-lc-rs`.
    #[error("cryptographic key rejected: {0}")]
    KeyRejected(String),

    /// Key generation failed.
    #[error("cryptographic key generation failed")]
    KeyGenerationFailed,

    /// Producing a signature failed.
    #[error("failed to produce signature")]
    SigningFailed,

    /// Verifying a signature failed.
    #[error("failed to verify signature")]
    VerificationFailed,

    /// The supplied crypto provider does not offer a post-quantum key-exchange
    /// group, so a post-quantum configuration cannot be built.
    #[error(
        "crypto provider does not offer a post-quantum key-exchange group \
         (X25519MLKEM768)"
    )]
    PqcUnsupported,

    /// A server certificate chain and private key could not be paired.
    #[error("server certificate and private key were rejected")]
    CertificateRejected,

    /// The TLS configuration could not be built with safe default protocol
    /// versions.
    #[error("failed to build TLS configuration with safe default protocol versions")]
    Configuration,

    /// No trust anchors could be loaded from the platform-native certificate
    /// store, so a verifying client configuration cannot be built.
    ///
    /// Returned instead of silently building a client that trusts nothing (or
    /// panicking) when the environment exposes no root certificates — for
    /// example a minimal container with an empty `SSL_CERT_FILE`.
    #[error("no trust anchors could be loaded from the platform-native certificate store")]
    NoTrustAnchors,
}
