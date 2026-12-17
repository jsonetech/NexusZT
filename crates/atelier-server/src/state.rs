//! Shared state of the Atelier router.
//!
//! [`AtelierState`] carries the ports the HTTP handlers need. It starts with
//! the resource catalog and is expected to grow with the other Atelier ports
//! (projects, growth, freelancer, AI, platform) as their routes land. Runtime
//! configuration reaches the router through the adapters that implement those
//! ports, so the state stays a thin, cloneable handle.

use std::sync::Arc;

use atelier_core::ports::ResourceCatalogPort;

/// Clonable handle to the Atelier ports used by the HTTP handlers.
#[derive(Clone)]
pub struct AtelierState {
    resources: Arc<dyn ResourceCatalogPort>,
}

impl AtelierState {
    /// Creates the state from the resource catalog port.
    pub fn new(resources: Arc<dyn ResourceCatalogPort>) -> Self {
        Self { resources }
    }

    /// Resource catalog used by `/api/resources/*`.
    pub fn resources(&self) -> &Arc<dyn ResourceCatalogPort> {
        &self.resources
    }
}
