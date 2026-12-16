//! QR code generation shared by the growth exporters.
//!
//! Ports the QR helpers of `growth-service.ts`: GF(256) Reed-Solomon error
//! correction, the fixed version 4/6 matrix encoder, and the SVG exporter.
//! Everything here is pure: no external QR crate, no I/O, no browser APIs.

pub mod galois;
pub mod matrix;
pub mod svg;

pub use galois::{gf_mul, rs_compute_ec, rs_generator, Gf256, PRIMITIVE_POLYNOMIAL};
pub use matrix::{encode_qr_matrix, QR_V4_MAX_BYTES};
pub use svg::{
    generate_qr_svg, generate_qr_svg_sized, get_qr_matrix, QrCell, QrMatrixView,
    DEFAULT_QR_SVG_SIZE, QR_DARK_COLOR, QR_DEFAULT_TEXT, QR_LIGHT_COLOR, QR_QUIET_ZONE,
};
