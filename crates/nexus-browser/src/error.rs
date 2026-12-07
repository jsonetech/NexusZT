//! Typed error surface for the browser layer.
//!
//! Every failure mode — a missing Chrome binary, a failed launch, an unknown
//! instance port, a context that could not be created — is reported as a
//! [`BrowserError`]. No production path panics, unwraps, or blocks startup.

use std::path::PathBuf;

/// Result alias used throughout the browser layer.
pub type BrowserResult<T> = Result<T, BrowserError>;

/// Errors produced while driving the browser pool and context manager.
#[derive(Debug, thiserror::Error)]
pub enum BrowserError {
    /// No Chromium/Chrome executable could be resolved for an instance.
    ///
    /// This is the common self-hosted case: no Chrome binary is installed, so
    /// the pool degrades to "no instances" rather than failing startup.
    #[error("no chromium executable available for port {port}: {detail}")]
    ExecutableNotFound {
        /// Port of the instance that could not be launched.
        port: u16,
        /// Human-readable detail from the browser configuration.
        detail: String,
    },

    /// A configured executable path does not exist on disk.
    #[error("configured chromium executable not found at {path} (port {port})")]
    ConfiguredExecutableMissing {
        /// Port of the instance.
        port: u16,
        /// Path that was configured but is missing.
        path: PathBuf,
    },

    /// The browser process failed to launch or the CDP connection failed.
    #[error("failed to launch chromium on port {port}: {message}")]
    Launch {
        /// Port of the instance.
        port: u16,
        /// Underlying launch/transport error.
        message: String,
    },

    /// The requested instance port is not part of the pool.
    #[error("no chromium instance registered on port {port}")]
    UnknownPort {
        /// Port that was requested.
        port: u16,
    },

    /// A new page/context could not be created.
    #[error("failed to create page on port {port}: {message}")]
    PageCreation {
        /// Port of the instance.
        port: u16,
        /// Underlying CDP error.
        message: String,
    },

    /// Firefox/BiDi sidecar connection or protocol error.
    #[error("firefox sidecar error: {0}")]
    Sidecar(String),
}
