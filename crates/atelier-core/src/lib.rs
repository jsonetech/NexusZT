//! Pure Atelier product domain.
//!
//! Boundary: this crate owns the product model and rules only: the catalog,
//! styles, design tokens, compatibility, bundles, licenses, studio projects,
//! growth aggregation, QR payloads, the HTML/CSS/JSON/SVG/prompt exporters, and
//! the Paged Media builder. It performs no I/O, depends on no platform or
//! storage crate, and is shared unchanged by the server, the UI, the desktop
//! shell, and tests.

#![forbid(unsafe_code)]

pub mod export;
pub mod growth;
pub mod model;

pub use export::*;
pub use growth::*;
pub use model::*;
