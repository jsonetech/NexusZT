//! Shared application state for the gateway.

use nexus_core::config::Config;

/// Immutable, cloneable state shared by every handler and middleware layer.
#[derive(Clone, Debug)]
pub struct AppState {
    /// Loaded gateway configuration.
    pub config: Config,
}

impl AppState {
    /// Create the shared state from a loaded configuration.
    pub fn new(config: Config) -> Self {
        Self { config }
    }
}
