//! Typed error surface for the durable runtime.
//!
//! Every failure mode is reported as a [`DurableBackendError`] value. No
//! production path unwraps, expects, panics, or uses `unsafe`.

/// Result alias used throughout the durable layer.
pub type DurableResult<T> = Result<T, DurableBackendError>;

/// Errors produced while running a durable step.
#[derive(Debug, thiserror::Error)]
pub enum DurableBackendError {
    /// The underlying `agentscope-durable` runtime reported a failure.
    ///
    /// This covers lease loss (a writer was fenced), conflicts, invalid
    /// requests, and storage/transport faults surfaced by the ledger.
    #[error("durable runtime error [{code:?}]: {message}")]
    Runtime {
        /// Stable, transport-independent error code from the runtime.
        code: agentscope_durable::ErrorCode,
        /// Human-readable failure description.
        message: String,
    },

    /// A step was not admitted into the ledger, so no durable record exists.
    #[error("step {name} was not admitted into the durable ledger")]
    NotAdmitted {
        /// Step name that failed to admit.
        name: String,
    },

    /// A claimed record carried no lease, so the caller cannot own the write.
    #[error("step {name} was claimed without a lease")]
    MissingLease {
        /// Step name that lost its lease.
        name: String,
    },

    /// A record settled without producing a result value.
    #[error("step {name} settled without a committed result")]
    MissingResult {
        /// Step name whose result is absent.
        name: String,
    },

    /// The directory that holds the ledger database could not be created.
    #[error("failed to create durable store directory {path}: {source}")]
    Io {
        /// Directory that could not be created.
        path: std::path::PathBuf,
        /// Underlying I/O error.
        #[source]
        source: std::io::Error,
    },
}

impl From<agentscope_durable::DurableError> for DurableBackendError {
    fn from(error: agentscope_durable::DurableError) -> Self {
        Self::Runtime {
            code: error.code(),
            message: error.message().to_owned(),
        }
    }
}
