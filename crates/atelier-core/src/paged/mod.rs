//! Paged Media builder.
//!
//! Ports the document-rendering half of the Atelier Angular
//! `DesignSystemResources` service: the self-contained HTML document shell and
//! its three bodies (editorial, interactive CSS, pattern showcase).
//!
//! The structural pattern markup is a separate module so the sixteen pattern
//! markups can land without touching the shell.

pub mod document;
pub mod pattern;

pub use document::{build_system_doc_html, sanitize_snippet_html, SystemDocRenderInput};
pub use pattern::build_pattern_markup;
