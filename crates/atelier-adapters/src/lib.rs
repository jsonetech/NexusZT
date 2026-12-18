//! I/O adapters for the Atelier stack.
//!
//! Boundary: this crate implements outbound ports behind traits for SQLite and
//! filesystem persistence, the AI gateway, WASM `localStorage`, and the Tauri
//! platform surface. It depends only on `upa-core` and `atelier-core`; it holds
//! no domain rules and never depends on the server or UI crates. Swapping a
//! backend (native vs. WASM vs. desktop) must not change the domain crates.
//!
//! Feature layout (no feature is enabled by default):
//! - `server`: native adapters ([`SqliteProjectRepository`],
//!   [`SqliteFreelancerRepository`], [`SqliteGrowthRepository`],
//!   [`FilesystemResourceCatalog`], the `nexus-providers` backed
//!   [`ProviderAiGateway`] and the SSRF-safe [`ReqwestBrandPageFetcher`]) used
//!   by `atelier-server` and the gateway.
//! - `wasm`: browser-hosted adapters ([`BrowserPlatformStorage`],
//!   [`LocalStorageFreelancerRepository`]) for WASM builds. This feature is for
//!   platform capabilities, not UI business logic: `atelier-ui` never depends
//!   on this crate; it reaches persistence through the server HTTP API or Tauri
//!   commands (ADR 0007).
//!
//! [`platform`] stays available with every feature combination because its
//! rules are pure and shared by the native and browser adapters.

#![forbid(unsafe_code)]

#[cfg(feature = "server")]
pub mod ai;
#[cfg(feature = "server")]
pub mod brand_fetch;
#[cfg(feature = "server")]
pub mod freelancer;
#[cfg(feature = "wasm")]
pub mod freelancer_wasm;
#[cfg(feature = "server")]
pub mod growth;
pub mod platform;
#[cfg(feature = "wasm")]
pub mod platform_wasm;
#[cfg(feature = "server")]
pub mod projects;
#[cfg(feature = "server")]
pub mod resources;

#[cfg(feature = "server")]
pub use ai::{AiProviderConfig, ProviderAiGateway, DEFAULT_AI_MODEL};
#[cfg(feature = "server")]
pub use brand_fetch::ReqwestBrandPageFetcher;
#[cfg(feature = "server")]
pub use freelancer::SqliteFreelancerRepository;
#[cfg(feature = "wasm")]
pub use freelancer_wasm::LocalStorageFreelancerRepository;
#[cfg(feature = "server")]
pub use growth::SqliteGrowthRepository;
#[cfg(feature = "wasm")]
pub use platform_wasm::BrowserPlatformStorage;
#[cfg(feature = "server")]
pub use projects::SqliteProjectRepository;
#[cfg(feature = "server")]
pub use resources::FilesystemResourceCatalog;

// The dependency edge is part of the architecture contract (ADR 0007). Keep it
// referenced until a UPA-backed adapter lands.
use upa_core as _;
