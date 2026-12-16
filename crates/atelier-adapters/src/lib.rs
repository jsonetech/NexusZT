//! I/O adapters for the Atelier stack.
//!
//! Boundary: this crate implements outbound ports behind traits for SQLite and
//! filesystem persistence, the AI gateway, WASM `localStorage`, and the Tauri
//! platform surface. It depends only on `upa-core` and `atelier-core`; it holds
//! no domain rules and never depends on the server or UI crates. Swapping a
//! backend (native vs. WASM vs. desktop) must not change the domain crates.

#![forbid(unsafe_code)]

// The dependency edges are part of the architecture contract (ADR 0007). Keep
// them referenced until the first adapter implementations land.
use atelier_core as _;
use upa_core as _;
