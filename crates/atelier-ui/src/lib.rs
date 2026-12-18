//! Leptos UI for Atelier.
//!
//! Boundary: this crate owns the user interface for server-side rendering,
//! hydration, the WASM client bundle, and the Tauri webview. It renders state
//! and dispatches intents; it holds no domain rules and reaches persistence
//! only through the server HTTP API or Tauri commands. Design-token resolution
//! and every exporter live in `atelier-core`.
//!
//! Render modes are exclusive features:
//!
//! - `ssr` (default): render to an HTML string on the server and in native tests.
//! - `hydrate`: attach interactivity in the browser. Build the WASM client with
//!   `--no-default-features --features hydrate`.
//!
//! `tauri` is an addition to `hydrate`, not a render mode: it enables the IPC
//! export bridge for the desktop shell (`--features hydrate,tauri`).
//!
//! Exactly one mode must be active per build target.

#![forbid(unsafe_code)]

#[cfg(all(feature = "ssr", feature = "hydrate"))]
compile_error!("enable exactly one of the `ssr` or `hydrate` features");

#[cfg(not(any(feature = "ssr", feature = "hydrate")))]
compile_error!("enable one of the `ssr` or `hydrate` features");

pub mod api;
pub mod catalog;
pub mod components;
/// Explicitly labeled sample data. Compiled only for tests, never shipped.
#[cfg(test)]
pub mod demo;
pub mod export;
pub mod platform;
pub mod store;

#[cfg(feature = "ssr")]
pub use api::MockApiClient;
pub use api::{
    provide_api_client, provide_config, use_api_client, use_config, ApiClient, ApiError, Config,
    SharedApiClient,
};
pub use catalog::{
    provide_catalog_source, use_catalog_source, CatalogError, CatalogSource, CatalogTransport,
    HttpCatalogSource, SharedCatalogSource, StaticCatalogSource,
};
pub use components::export_drawer::ExportDrawer;
pub use components::shell::{AppShell, WorkspaceOutlet};
pub use components::studio::StudioWorkspace;
pub use export::{compute_export, ExportOutput, ExportTab};
pub use platform::{
    default_export_platform, export_platform_for, provide_export_platform, select_export_platform,
    use_export_platform, ExportPlatform, ExportPlatformError, ExportPlatformKind,
    SharedExportPlatform,
};
#[cfg(feature = "tauri")]
pub use platform::{tauri_export_available, TauriExportPlatform};
pub use store::{provide_studio_store, use_studio_store, StudioStore};
