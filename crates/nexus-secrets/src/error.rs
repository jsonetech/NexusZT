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

    /// A user id or provider name cannot be part of a secret id.
    ///
    /// Raised before the broker is contacted. See [`validate_user_id`](crate::validate_user_id)
    /// and [`validate_provider`](crate::validate_provider) for the rules.
    #[error("the {what} {reason}")]
    InvalidIdentifier {
        /// What was checked: `"user id"` or `"provider"`.
        what: &'static str,
        /// What is wrong with it, for example `"contains a path separator"`.
        reason: &'static str,
    },

    /// Unix domain sockets are unavailable on this platform.
    ///
    /// Returned instead of attempting a connection on targets where
    /// `tokio::net::UnixStream` does not exist (e.g. Windows).
    #[error("unix domain sockets are not supported on this platform")]
    UnsupportedPlatform,
}
