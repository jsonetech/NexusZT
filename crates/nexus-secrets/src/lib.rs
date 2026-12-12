//! Secret resolution for the NEXUS-ZT gateway.
//!
//! In the self-hosted profile the gateway never stores session cookies, provider
//! tokens, or the audit signing key on disk. Instead it asks a local Basil
//! broker for them on demand, behind the [`SecretProvider`] abstraction so the
//! broker can be swapped without touching callers.
//!
//! The broker is reached over its Unix domain socket. When no broker is running
//! (typical for local development on a workstation, and always the case on
//! platforms without Unix sockets) the provider degrades gracefully: it returns
//! a typed [`SecretsError`] instead of panicking or blocking startup.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod client;
mod error;
mod ident;
mod provider;

pub use client::BasilSecretProvider;
pub use error::{SecretsError, SecretsResult};
pub use ident::{validate_provider, validate_user_id};
pub use provider::{SecretProvider, StaticSecretProvider};
