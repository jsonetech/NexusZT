//! Shared state of the Atelier router.
//!
//! [`AtelierState`] carries the ports the HTTP handlers need: the resource
//! catalog and the project library. Runtime configuration reaches the router
//! through the adapters that implement those ports, so the state stays a thin,
//! cloneable handle.

use std::sync::Arc;

use atelier_core::ports::{ProjectRepository, ResourceCatalogPort};

/// Clonable handle to the Atelier ports used by the HTTP handlers.
#[derive(Clone)]
pub struct AtelierState {
    resources: Arc<dyn ResourceCatalogPort>,
    projects: Arc<dyn ProjectRepository>,
}

impl AtelierState {
    /// Creates the state from the resource catalog and project library ports.
    pub fn new(
        resources: Arc<dyn ResourceCatalogPort>,
        projects: Arc<dyn ProjectRepository>,
    ) -> Self {
        Self {
            resources,
            projects,
        }
    }

    /// Resource catalog used by `/api/resources/*`.
    pub fn resources(&self) -> &Arc<dyn ResourceCatalogPort> {
        &self.resources
    }

    /// Project library used by `/api/atelier/*`.
    pub fn projects(&self) -> &Arc<dyn ProjectRepository> {
        &self.projects
    }
}
