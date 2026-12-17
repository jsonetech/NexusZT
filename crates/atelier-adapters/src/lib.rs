//! I/O adapters for the Atelier stack.
//!
//! Boundary: this crate implements outbound ports behind traits for SQLite and
//! filesystem persistence, the AI gateway, WASM `localStorage`, and the Tauri
//! platform surface. It depends only on `upa-core` and `atelier-core`; it holds
//! no domain rules and never depends on the server or UI crates. Swapping a
//! backend (native vs. WASM vs. desktop) must not change the domain crates.

#![forbid(unsafe_code)]

pub mod projects;
pub mod resources;

pub use projects::SqliteProjectRepository;
pub use resources::FilesystemResourceCatalog;

// The dependency edge is part of the architecture contract (ADR 0007). Keep it
// referenced until a UPA-backed adapter lands.
use upa_core as _;
