//! Domain errors returned by the ports.
//!
//! Every variant carries only non-secret context: an identifier, a path, a
//! status, or a short message produced by the adapter. Adapters must never put
//! API keys, bearer tokens, passwords, or other credentials into these
//! messages; the [`Display`](std::fmt::Display) output is stable and safe to
//! log, show in the UI, or persist.
//!
//! Each error implements [`std::error::Error`] by hand, so the port layer adds
//! no dependency of its own.

use std::fmt;

/// Failure while resolving a design-system resource.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResourceError {
    /// The requested theme, pattern, snippet, or design block does not exist.
    NotFound(String),
    /// The caller supplied an identifier the resource layer rejects.
    InvalidId(String),
    /// The underlying resource source could not be read.
    ReadFailed(String),
}

impl fmt::Display for ResourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(id) => write!(f, "resource not found: {id}"),
            Self::InvalidId(id) => write!(f, "invalid resource identifier: {id}"),
            Self::ReadFailed(detail) => write!(f, "resource read failed: {detail}"),
        }
    }
}

impl std::error::Error for ResourceError {}

/// Failure while reading or writing persisted studio, brand, or freelancer
/// state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreError {
    /// No record exists for the requested identifier.
    NotFound(String),
    /// The stored payload could not be read.
    ReadFailed(String),
    /// The payload could not be written.
    WriteFailed(String),
    /// The stored or imported payload is malformed.
    InvalidPayload(String),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(id) => write!(f, "stored item not found: {id}"),
            Self::ReadFailed(detail) => write!(f, "storage read failed: {detail}"),
            Self::WriteFailed(detail) => write!(f, "storage write failed: {detail}"),
            Self::InvalidPayload(detail) => write!(f, "invalid stored payload: {detail}"),
        }
    }
}

impl std::error::Error for StoreError {}

/// Failure while collecting or reporting growth analytics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GrowthError {
    /// The incoming event payload is not usable.
    InvalidEvent(String),
    /// The owner identifier is not usable.
    InvalidOwner(String),
    /// The site identifier is not usable.
    InvalidSiteId(String),
    /// The growth site does not exist or is not owned by the caller.
    ///
    /// Both cases share this variant on purpose: a caller must not be able to
    /// tell somebody else's site from a missing one.
    SiteNotFound(String),
    /// A growth site with this identifier is already registered.
    SiteAlreadyExists(String),
    /// The event store could not be read or written.
    StorageFailed(String),
    /// The aggregate report could not be produced.
    ReportFailed(String),
}

impl fmt::Display for GrowthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidEvent(detail) => write!(f, "invalid growth event: {detail}"),
            Self::InvalidOwner(detail) => write!(f, "invalid growth owner: {detail}"),
            Self::InvalidSiteId(detail) => write!(f, "invalid growth site id: {detail}"),
            Self::SiteNotFound(site_id) => write!(f, "growth site not found: {site_id}"),
            Self::SiteAlreadyExists(site_id) => write!(f, "growth site already exists: {site_id}"),
            Self::StorageFailed(detail) => write!(f, "growth storage failed: {detail}"),
            Self::ReportFailed(detail) => write!(f, "growth report failed: {detail}"),
        }
    }
}

impl std::error::Error for GrowthError {}

/// Failure while calling the creative-agent or brand-extractor model.
///
/// The variants never carry the provider credential. [`Self::ProviderFailed`]
/// holds a message supplied by the adapter, which is responsible for keeping
/// keys, request headers, and raw upstream bodies out of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AiError {
    /// No provider credential or endpoint is configured.
    NotConfigured,
    /// The request is missing required fields or is otherwise invalid.
    InvalidRequest(String),
    /// The brand source URL is not an allowed public http(s) URL.
    UnsafeUrl(String),
    /// The brand source URL could not be fetched safely.
    SourceUnavailable(String),
    /// The provider rejected the request or could not be reached.
    ProviderFailed(String),
    /// The provider answered with a payload that could not be parsed.
    InvalidResponse,
}

impl fmt::Display for AiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotConfigured => write!(f, "AI provider is not configured"),
            Self::InvalidRequest(detail) => write!(f, "invalid AI request: {detail}"),
            Self::UnsafeUrl(detail) => write!(f, "brand source URL is not allowed: {detail}"),
            Self::SourceUnavailable(detail) => {
                write!(f, "brand source could not be read: {detail}")
            }
            Self::ProviderFailed(detail) => write!(f, "AI provider request failed: {detail}"),
            Self::InvalidResponse => write!(f, "AI provider returned an invalid response"),
        }
    }
}

impl std::error::Error for AiError {}

/// Failure while fetching the public page of a brand URL.
///
/// Adapters keep credentials, resolved addresses, and raw upstream bodies out
/// of these messages; the HTTP layer never serializes them to a client.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrandFetchError {
    /// The URL scheme or shape is not supported by the fetcher.
    Unsupported(String),
    /// The URL or one of its resolved addresses fails the SSRF policy.
    UnsafeUrl(String),
    /// The host could not be resolved or connected to.
    Unreachable(String),
    /// The brand site answered with a non-success HTTP status.
    RejectedStatus(u16),
    /// The response is not a text page.
    InvalidContentType(String),
    /// The response exceeds the configured size cap.
    TooLarge,
    /// The response body could not be read.
    ReadFailed(String),
}

impl fmt::Display for BrandFetchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported(detail) => write!(f, "brand source is not supported: {detail}"),
            Self::UnsafeUrl(detail) => write!(f, "brand source URL is not allowed: {detail}"),
            Self::Unreachable(detail) => write!(f, "brand source could not be reached: {detail}"),
            Self::RejectedStatus(status) => {
                write!(f, "brand source answered with HTTP status {status}")
            }
            Self::InvalidContentType(detail) => {
                write!(f, "brand source is not a text page: {detail}")
            }
            Self::TooLarge => write!(f, "brand source exceeds the size limit"),
            Self::ReadFailed(detail) => write!(f, "brand source could not be read: {detail}"),
        }
    }
}

impl std::error::Error for BrandFetchError {}

/// Failure while using a platform storage, clipboard, download, or print
/// capability.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StorageError {
    /// The platform capability is not available in this environment.
    Unavailable(String),
    /// The platform rejected or failed the operation.
    OperationFailed(String),
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable(detail) => write!(f, "storage is unavailable: {detail}"),
            Self::OperationFailed(detail) => write!(f, "storage operation failed: {detail}"),
        }
    }
}

impl std::error::Error for StorageError {}
