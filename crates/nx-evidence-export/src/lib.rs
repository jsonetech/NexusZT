#![forbid(unsafe_code)]
//! Evidence export from the A0 journal to a ZeroTrust D2 checkpoint bundle.
//!
//! RFC 9162 Merkle tree (fix C1); layout is strictly probe-gated via the
//! ZeroTrust WI-11 oracle. This crate never claims production evidence on its
//! own: the report marks every bundle as `SYNTHETIC` until real wiring (L4).

pub mod bundle;
pub mod journal;
pub mod merkle;
pub mod note;

pub use bundle::{export, BundleSchema, ExportInput, ExportReport, ReceiptArtifacts};
pub use journal::{sha256_hex, Entry};
pub use note::{ExportError, NoteLayout, SigLine};
