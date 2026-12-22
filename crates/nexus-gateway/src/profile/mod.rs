//! Industry profiles as data (blueprint §4, B2.2): the typed document with
//! its closed sets ([`schema`]), the widget registry ([`registry`]) and the
//! embedded catalog ([`loader`]).
//!
//! The kernel and the UI are industry-agnostic; what an industry enables,
//! labels and composes lives in `config/profiles/<id>.toml` and is compiled in
//! by the loader. Nothing here branches on a specific profile.

pub mod loader;
pub mod registry;
pub mod schema;
