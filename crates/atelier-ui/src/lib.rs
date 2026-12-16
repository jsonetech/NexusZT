//! Leptos UI for Atelier.
//!
//! Boundary: this crate owns the user interface for server-side rendering,
//! hydration, the WASM client bundle, and the Tauri webview. It renders state
//! and dispatches intents; it holds no domain rules and reaches persistence
//! only through the server HTTP API or Tauri commands. It has no internal path
//! dependencies yet; shared types must come from WASM-safe crates when added.

#![forbid(unsafe_code)]
