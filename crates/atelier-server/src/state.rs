//! Shared state of the Atelier router.
//!
//! [`AtelierState`] carries the ports the HTTP handlers need: the resource
//! catalog, the project library, and the freelancer workspace. Runtime
//! configuration reaches the router through the adapters that implement those
//! ports, so the state stays a thin, cloneable handle.

use std::sync::Arc;

use atelier_core::ports::{FreelancerRepository, ProjectRepository, ResourceCatalogPort};

/// Clonable handle to the Atelier ports used by the HTTP handlers.
#[derive(Clone)]
pub struct AtelierState {
    resources: Arc<dyn ResourceCatalogPort>,
    projects: Arc<dyn ProjectRepository>,
    freelancer: Arc<dyn FreelancerRepository>,
}

impl AtelierState {
    /// Creates the state from the resource catalog, project library, and
    /// freelancer workspace ports.
    pub fn new(
        resources: Arc<dyn ResourceCatalogPort>,
        projects: Arc<dyn ProjectRepository>,
        freelancer: Arc<dyn FreelancerRepository>,
    ) -> Self {
        Self {
            resources,
            projects,
            freelancer,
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

    /// Freelancer workspace used by `/api/atelier/freelancer/*`.
    pub fn freelancer(&self) -> &Arc<dyn FreelancerRepository> {
        &self.freelancer
    }
}
