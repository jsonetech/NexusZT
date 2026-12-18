//! Shared state of the Atelier router.
//!
//! [`AtelierState`] carries the ports the HTTP handlers need: the resource
//! catalog, the project library, the freelancer workspace, the optional growth
//! analytics store, the optional AI gateway, and the rate limiter of the AI
//! routes. Runtime configuration reaches the router through the adapters that
//! implement those ports, plus the CORS allowlist of the two public growth
//! endpoints, so the state stays a thin, cloneable handle.

use std::sync::Arc;

use atelier_core::ports::{
    AiGateway, FreelancerRepository, GrowthRepository, ProjectRepository, ResourceCatalogPort,
};

use crate::rate_limit::{RateLimitPolicy, RateLimiter};

/// Clonable handle to the Atelier ports used by the HTTP handlers.
#[derive(Clone)]
pub struct AtelierState {
    resources: Arc<dyn ResourceCatalogPort>,
    projects: Arc<dyn ProjectRepository>,
    freelancer: Arc<dyn FreelancerRepository>,
    growth: Option<Arc<dyn GrowthRepository>>,
    growth_public_origins: Arc<[String]>,
    ai: Option<Arc<dyn AiGateway>>,
    rate_limiter: Arc<RateLimiter>,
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
            growth: None,
            growth_public_origins: Arc::from(Vec::new()),
            ai: None,
            rate_limiter: Arc::new(RateLimiter::default()),
        }
    }

    /// Attaches the growth analytics store and the origins allowed to call its
    /// public collector and tracker endpoints.
    ///
    /// The owner of a protected growth request is not part of the state: the
    /// gateway's authentication layer inserts a `GrowthOwnerId` into the
    /// request extensions, so one state serves every caller. The allowlist is
    /// exact-match and intentional: the owner-scoped endpoints never receive
    /// CORS headers, and no endpoint ever answers
    /// `Access-Control-Allow-Origin: *`.
    #[must_use]
    pub fn with_growth(
        mut self,
        growth: Arc<dyn GrowthRepository>,
        public_origins: Vec<String>,
    ) -> Self {
        self.growth = Some(growth);
        self.growth_public_origins = Arc::from(public_origins);
        self
    }

    /// Attaches the AI gateway used by `/api/agent/compose` and
    /// `/api/brand/extract`.
    #[must_use]
    pub fn with_ai(mut self, ai: Arc<dyn AiGateway>) -> Self {
        self.ai = Some(ai);
        self
    }

    /// Replaces the rate-limit policy of the AI routes.
    #[must_use]
    pub fn with_ai_rate_limit(mut self, policy: RateLimitPolicy) -> Self {
        self.rate_limiter = Arc::new(RateLimiter::new(policy));
        self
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

    /// Growth analytics store used by `/api/growth/*`, when configured.
    pub fn growth(&self) -> Option<&Arc<dyn GrowthRepository>> {
        self.growth.as_ref()
    }

    /// Origins allowed to call the public growth collector and tracker.
    pub fn growth_public_origins(&self) -> &[String] {
        &self.growth_public_origins
    }

    /// AI gateway used by `/api/agent/compose` and `/api/brand/extract`, when
    /// configured.
    pub fn ai(&self) -> Option<&Arc<dyn AiGateway>> {
        self.ai.as_ref()
    }

    /// Rate limiter shared by the AI routes.
    pub fn rate_limiter(&self) -> &Arc<RateLimiter> {
        &self.rate_limiter
    }
}
