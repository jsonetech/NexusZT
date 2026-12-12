//! Provider clients for web sessions and API-key based endpoints.
//!
//! This crate ships the v5.0 Kimi K3.1 Pro integration: a typed, async client
//! for the NVIDIA-compatible `/chat/completions` endpoint
//! ([`NvidiaKimiClient`]). Every failure is reported as a [`ProviderError`];
//! production paths contain no `unwrap`, `expect`, `panic!`, or `unsafe`.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod nvidia_kimi;
pub mod web_session;

pub use nvidia_kimi::{
    ChatMessage, ChatOutcome, NvidiaKimiClient, ProviderError, Usage, CONNECT_TIMEOUT,
    DEFAULT_KIMI_MODEL, DEFAULT_MAX_TOKENS, DEFAULT_REQUEST_TIMEOUT,
};
pub use web_session::{
    build_cookie_header, parse_cookie_jar, CapturedCookie, WebProviderKind, WebSessionClient,
};
