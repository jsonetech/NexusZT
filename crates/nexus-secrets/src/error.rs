//! Typed error surface for the secret layer.
//!
//! Every failure mode is reported as a [`SecretsError`] value; no production
//! path panics, unwraps, or blocks the process at startup.

use std::path::PathBuf;

/// Result alias used throughout the secret layer.
pub type SecretsResult<T> = Result<T, SecretsError>;

/// Errors produced while resolving secrets from the broker.
#[derive(Debug, thiserror::Error)]
pub enum SecretsError {
    /// The broker socket path does not exist on disk.
    ///
    /// This is the common local-development case: no Basil broker is running.
    #[error("broker socket not found at {path}")]
    SocketNotFound {
        /// Path that was probed.
        path: PathBuf,
    },

    /// The broker socket exists but the transport could not be built or the
    /// connection could not be established.
    #[error("broker transport error for {path}: {message}")]
    Transport {
        /// Path that was probed.
        path: PathBuf,
        /// Human-readable transport failure.
        message: String,
    },

    /// The broker was reached but returned a gRPC status error.
    #[error("broker returned status [{code:?}]: {message}")]
    BrokerStatus {
        /// Canonical gRPC code, rendered via its `Debug` form.
        code: tonic::Code,
        /// Broker-provided message.
        message: String,
    },

    /// A request did not complete within the configured timeout.
    #[error("broker request timed out after {timeout_secs}s")]
    Timeout {
        /// Timeout that elapsed, in seconds.
        timeout_secs: u64,
    },

    /// A secret that must be textual was not valid UTF-8.
    #[error("broker returned a non-UTF-8 value for a text credential")]
    InvalidUtf8,

    /// Unix domain sockets are unavailable on this platform.
    ///
    /// Returned instead of attempting a connection on targets where
    /// `tokio::net::UnixStream` does not exist (e.g. Windows).
    #[error("unix domain sockets are not supported on this platform")]
    UnsupportedPlatform,
}

/// Result alias for the encrypted capture store.
pub type StoreResult<T> = Result<T, StoreError>;

/// Errors produced by the encrypted on-disk capture store.
///
/// The store is the broker-less fallback for persisting captured session
/// cookies. Every failure is typed; no path panics, unwraps, or blocks startup.
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    /// No master encryption key could be obtained.
    ///
    /// Returned when the configured key source (OS keyring or key file) is
    /// unavailable — for example a headless host with no keyring backend and no
    /// key file on disk.
    #[error("capture store unavailable: {0}")]
    StoreUnavailable(String),

    /// The key material was present but was not a valid 32-byte
    /// XChaCha20-Poly1305 master key.
    #[error("capture store master key is not a valid 32-byte XChaCha20-Poly1305 key")]
    InvalidKey,

    /// The on-disk store could not be read or written.
    #[error("capture store I/O error at {path}: {source}")]
    Io {
        /// Path of the store file.
        path: PathBuf,
        /// Underlying I/O error.
        #[source]
        source: std::io::Error,
    },

    /// The on-disk store contents were not valid JSON.
    #[error("capture store contents are corrupt: {0}")]
    Corrupt(String),

    /// A stored ciphertext could not be authenticated/decrypted.
    #[error("capture store decryption failed (tampered or wrong key)")]
    Decrypt,

    /// Plaintext could not be sealed for storage.
    #[error("capture store encryption failed")]
    Encrypt,
}
