//! Pure Atelier product domain.
//!
//! Boundary: this crate owns the product model and rules only: the catalog,
//! styles, design tokens, compatibility, bundles, licenses, studio projects,
//! growth aggregation, QR payloads, the HTML/CSS/JSON/SVG/prompt exporters, and
//! the Paged Media builder. It performs no I/O, depends on no platform or
//! storage crate, and is shared unchanged by the server, the UI, the desktop
//! shell, and tests.

#![forbid(unsafe_code)]

pub mod brand;
pub mod export;
pub mod growth;
pub mod model;
pub mod net_policy;
pub mod paged;
pub mod ports;
pub mod qr;
pub mod studio_logic;
pub mod theme_map;
pub mod tokens;

pub use brand::*;
pub use export::*;
pub use growth::*;
pub use model::*;
pub use net_policy::*;
pub use paged::*;
pub use ports::*;
pub use qr::{
    encode_qr_matrix, generate_qr_svg, generate_qr_svg_sized, get_qr_matrix, gf_mul, rs_compute_ec,
    rs_generator, Gf256, QrCell, QrMatrixView, DEFAULT_QR_SVG_SIZE, PRIMITIVE_POLYNOMIAL,
    QR_DARK_COLOR, QR_DEFAULT_TEXT, QR_LIGHT_COLOR, QR_QUIET_ZONE, QR_V4_MAX_BYTES,
};
pub use studio_logic::*;
pub use theme_map::*;
pub use tokens::*;
