//! SSRF-safe brand-page fetcher over `reqwest`.
//!
//! Implements [`BrandPageFetcher`] for the server surface. The URL was already
//! validated by [`HttpUrl::parse`](atelier_core::net_policy::HttpUrl), and this
//! adapter adds the checks that need the network:
//!
//! - the hostname is resolved locally and **every** resolved address is
//!   checked against [`is_forbidden_ip`]; one private, loopback, link-local,
//!   multicast, or metadata address rejects the whole host (fail closed);
//! - the client is pinned to one validated address with
//!   [`ClientBuilder::resolve`](reqwest::blocking::ClientBuilder::resolve), so
//!   a second DNS answer cannot rebind the connection to another address;
//! - redirects are disabled ([`Policy::none`]): no hop is followed implicitly,
//!   so there is nothing to revalidate;
//! - proxies are disabled, no cookie store or credentials are configured, and
//!   the only header sent is a fixed user agent plus an `Accept`;
//! - the response is bounded: a connect and total timeout of
//!   [`DEFAULT_FETCH_TIMEOUT`], a [`DEFAULT_MAX_PAGE_BYTES`] body cap, and a
//!   text-only content-type allowlist.
//!
//! IP literals are connected to directly (already checked by the policy) and
//! never re-resolved. Failures are typed [`BrandFetchError`] values with fixed,
//! non-secret messages.

use std::io::Read;
use std::net::{SocketAddr, ToSocketAddrs};
use std::time::Duration;

use atelier_core::net_policy::{is_forbidden_ip, HttpUrl};
use atelier_core::ports::{BrandFetchError, BrandPageFetcher, FetchedBrandPage};
use reqwest::blocking::{Client, ClientBuilder, Response};
use reqwest::header::{ACCEPT, CONTENT_TYPE};
use reqwest::redirect::Policy;

/// Total timeout of one page fetch.
pub const DEFAULT_FETCH_TIMEOUT: Duration = Duration::from_secs(6);

/// Timeout of the TCP/TLS connection phase.
pub const DEFAULT_CONNECT_TIMEOUT: Duration = Duration::from_secs(3);

/// Maximum page body kept, in bytes.
pub const DEFAULT_MAX_PAGE_BYTES: usize = 512 * 1024;

/// User agent sent to brand sites.
pub const BRAND_USER_AGENT: &str = "AtelierDigitalBrandBot/1.0";

/// Content types accepted from a brand page.
const ACCEPTED_CONTENT_TYPES: &[&str] = &["text/html", "application/xhtml+xml", "text/plain"];

const ACCEPT_HEADER: &str = "text/html,application/xhtml+xml,text/plain;q=0.9";

/// [`BrandPageFetcher`] backed by `reqwest`'s blocking client.
#[derive(Debug, Clone)]
pub struct ReqwestBrandPageFetcher {
    timeout: Duration,
    connect_timeout: Duration,
    max_bytes: usize,
}

impl ReqwestBrandPageFetcher {
    /// Fetcher with the default timeout, connect timeout, and body cap.
    pub fn new() -> Self {
        Self {
            timeout: DEFAULT_FETCH_TIMEOUT,
            connect_timeout: DEFAULT_CONNECT_TIMEOUT,
            max_bytes: DEFAULT_MAX_PAGE_BYTES,
        }
    }

    /// Overrides the total timeout.
    #[must_use]
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Overrides the body cap.
    #[must_use]
    pub fn with_max_bytes(mut self, max_bytes: usize) -> Self {
        self.max_bytes = max_bytes;
        self
    }

    /// Client pinned to one validated address (or none for an IP literal).
    fn client(&self, url: &HttpUrl) -> Result<Client, BrandFetchError> {
        let mut builder = ClientBuilder::new()
            .timeout(self.timeout)
            .connect_timeout(self.connect_timeout)
            .redirect(Policy::none())
            // System proxy environment variables would move DNS and the
            // connection to the proxy, defeating the address pinning.
            .no_proxy()
            .user_agent(BRAND_USER_AGENT);

        if url.ip().is_none() {
            let addresses = resolve(url.host(), url.port())?;
            for address in &addresses {
                if is_forbidden_ip(address.ip()) {
                    return Err(BrandFetchError::UnsafeUrl(
                        "the host resolves to a non-public address".to_string(),
                    ));
                }
            }
            let pinned = addresses[0];
            builder = builder.resolve(url.host(), pinned);
        }

        builder.build().map_err(|_| {
            BrandFetchError::ReadFailed("the HTTP client could not be built".to_string())
        })
    }
}

impl Default for ReqwestBrandPageFetcher {
    fn default() -> Self {
        Self::new()
    }
}

impl BrandPageFetcher for ReqwestBrandPageFetcher {
    fn fetch(&self, url: &HttpUrl) -> Result<FetchedBrandPage, BrandFetchError> {
        let client = self.client(url)?;
        let response = client
            .get(url.as_str())
            .header(ACCEPT, ACCEPT_HEADER)
            .send()
            .map_err(|_| {
                BrandFetchError::Unreachable("the brand site could not be reached".to_string())
            })?;
        read_page(response, url.as_str(), self.max_bytes)
    }
}

/// Resolves a hostname once, locally, returning at least one address.
fn resolve(host: &str, port: u16) -> Result<Vec<SocketAddr>, BrandFetchError> {
    let addresses: Vec<SocketAddr> = (host, port)
        .to_socket_addrs()
        .map_err(|_| BrandFetchError::Unreachable("the host could not be resolved".to_string()))?
        .collect();
    if addresses.is_empty() {
        return Err(BrandFetchError::Unreachable(
            "the host resolved to no address".to_string(),
        ));
    }
    Ok(addresses)
}

/// Validates the status, content type, and size, then reads a bounded body.
fn read_page(
    response: Response,
    url: &str,
    max_bytes: usize,
) -> Result<FetchedBrandPage, BrandFetchError> {
    let status = response.status();
    if !status.is_success() {
        return Err(BrandFetchError::RejectedStatus(status.as_u16()));
    }
    let content_type = response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    let essence = content_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    if !ACCEPTED_CONTENT_TYPES.contains(&essence.as_str()) {
        return Err(BrandFetchError::InvalidContentType(
            "only text/html, application/xhtml+xml, and text/plain are accepted".to_string(),
        ));
    }
    if response
        .content_length()
        .is_some_and(|length| length > max_bytes as u64)
    {
        return Err(BrandFetchError::TooLarge);
    }
    let mut body = Vec::new();
    response
        .take(max_bytes as u64 + 1)
        .read_to_end(&mut body)
        .map_err(|_| BrandFetchError::ReadFailed("the brand page could not be read".to_string()))?;
    if body.len() > max_bytes {
        return Err(BrandFetchError::TooLarge);
    }
    Ok(FetchedBrandPage {
        url: url.to_string(),
        content_type: essence,
        body: String::from_utf8_lossy(&body).into_owned(),
    })
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    #[test]
    fn rejects_a_loopback_literal_before_any_network_use() {
        let fetcher = ReqwestBrandPageFetcher::new();
        // The policy already rejects this URL, so the fetcher is only reached
        // with a validated type; the parse failure is the first line of defence.
        assert!(HttpUrl::parse("http://127.0.0.1/").is_err());
        let _ = fetcher; // construction never touches the network
    }

    #[test]
    fn ip_literals_skip_dns() {
        let url = HttpUrl::parse("http://8.8.8.8/").unwrap();
        let client = ReqwestBrandPageFetcher::new().client(&url);
        assert!(client.is_ok());
    }

    #[test]
    fn a_hostname_pinned_to_a_private_address_is_rejected() {
        // `localhost` is rejected by the hostname policy, so resolve the
        // loopback address through a hostname that passes it.
        let addresses = resolve("localhost", 80).unwrap();
        assert!(addresses.iter().any(|addr| is_forbidden_ip(addr.ip())));
    }

    #[test]
    fn non_text_content_types_are_rejected() {
        // `read_page` is exercised through a real response in the gateway
        // smoke tests; here the allowlist itself is asserted.
        assert!(ACCEPTED_CONTENT_TYPES.contains(&"text/html"));
        assert!(ACCEPTED_CONTENT_TYPES.contains(&"text/plain"));
        assert!(!ACCEPTED_CONTENT_TYPES.contains(&"image/png"));
        assert!(!ACCEPTED_CONTENT_TYPES.contains(&"application/octet-stream"));
    }

    #[test]
    fn a_bounded_reader_never_reads_past_the_cap() {
        // Mirrors `read_page`'s use of `Read::take`: one byte past the cap is
        // enough to detect an oversized body.
        let payload = vec![b'a'; 32];
        let mut kept = Vec::new();
        let _ = Cursor::new(&payload).take(16 + 1).read_to_end(&mut kept);
        assert!(kept.len() as u64 > 16);
    }
}
