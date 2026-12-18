//! Axum HTTP router library for Atelier.
//!
//! Boundary: this crate exposes the Atelier HTTP surface as a router that
//! `nexus-gateway` mounts into its own server. It composes `upa-core` and
//! `atelier-core` use cases through the ports implemented by
//! `atelier-adapters`; it contains no domain rules of its own and no binary
//! entry point.

#![forbid(unsafe_code)]

mod ai;
mod freelancer;
mod growth;
mod projects;
mod rate_limit;
mod resources;
pub mod router;
pub mod state;

pub use rate_limit::{RateLimitPolicy, RateLimiter};
pub use router::{all_routes, public_router, router};
pub use state::AtelierState;

/// Request body cap of the AI routes.
pub use ai::AI_BODY_LIMIT;

// The dependency edges are part of the architecture contract (ADR 0007). Keep
// them referenced until the remaining routes land.
use atelier_adapters as _;
use upa_core as _;
