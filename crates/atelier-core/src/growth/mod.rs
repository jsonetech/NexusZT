//! Growth utilities shared by the UTM and SDK exporters.
//!
//! Ports the pure helpers of `growth-service.ts`: `sanitizeExternalUrl`,
//! `buildUtmCsv`, `buildTrackerScriptTag`, and the `encodeURIComponent` calls
//! they depend on. Browser state (`window.location.origin`) is never read: the
//! origin is a parameter.

pub mod sdk;
pub mod utm;

pub use sdk::{build_sdk_snippet, SdkSnippet};
pub use utm::{
    build_tracker_script_tag, build_utm_csv, sanitize_external_url,
    sanitize_external_url_with_fallback, DEFAULT_URL_FALLBACK,
};
