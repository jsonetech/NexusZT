//! Pure input and network-source policy for the AI ports.
//!
//! The AI gateway accepts a free-form brief and the brand extractor accepts
//! either a description or a public URL. This module owns the decisions that
//! must not depend on the environment:
//!
//! - text bounds ([`validate_compose_brief`], [`validate_brand_source`]),
//! - http(s) URL parsing and normalization ([`HttpUrl`]),
//! - the SSRF address denylist ([`is_forbidden_ip`]).
//!
//! The address denylist rejects loopback, private, link-local, multicast,
//! unspecified, reserved, documentation, carrier-grade NAT, and the well-known
//! cloud metadata endpoints (numeric and IPv4-embedded in IPv6). It is the
//! single policy used both on URL literals here and on every DNS-resolved
//! address by the server adapter: DNS resolution is I/O, so it stays out of
//! this crate, but a resolved address is always fed back into
//! [`is_forbidden_ip`] before a connection is made.
//!
//! Hostnames that only *look* local are rejected too (`localhost` and its
//! subdomains, `.local`, `.internal`, `metadata`, `instance-data`, and
//! single-label names), but a public hostname that resolves to a private
//! address can only be caught after resolution, in the adapter.

use std::fmt;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use crate::ports::AiError;

/// Longest accepted creative brief, in characters.
pub const MAX_BRIEF_CHARS: usize = 8_000;

/// Longest accepted brand input (URL or description), in characters.
pub const MAX_BRAND_INPUT_CHARS: usize = 2_048;

/// Longest accepted URL, in characters.
pub const MAX_URL_CHARS: usize = 2_048;

/// Scheme of a validated http(s) URL.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HttpScheme {
    /// Plain HTTP.
    Http,
    /// HTTP over TLS.
    Https,
}

impl HttpScheme {
    /// Lowercase scheme name (`http` or `https`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Http => "http",
            Self::Https => "https",
        }
    }

    /// Default port of the scheme.
    pub fn default_port(self) -> u16 {
        match self {
            Self::Http => 80,
            Self::Https => 443,
        }
    }
}

/// An http(s) URL that passed the SSRF policy.
///
/// Construction ([`HttpUrl::parse`]) validates the scheme, the authority, and
/// the literal host address, so an instance never carries credentials, a
/// non-standard port, or a non-public address. The raw (trimmed) URL is kept
/// for the actual request; the parsed components drive the policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpUrl {
    raw: String,
    scheme: HttpScheme,
    host: String,
    explicit_port: Option<u16>,
    ip: Option<IpAddr>,
}

impl HttpUrl {
    /// Validates and parses an http(s) URL.
    ///
    /// # Errors
    ///
    /// Returns [`AiError::InvalidRequest`] when the URL is empty or too long,
    /// and [`AiError::UnsafeUrl`] when it carries credentials, a non-standard
    /// port, whitespace or control characters, a non-public host, or is not a
    /// well-formed http(s) URL.
    pub fn parse(raw: &str) -> Result<Self, AiError> {
        let raw = raw.trim();
        if raw.is_empty() {
            return Err(AiError::InvalidRequest("URL must not be empty".to_string()));
        }
        if raw.chars().count() > MAX_URL_CHARS {
            return Err(AiError::InvalidRequest("URL is too long".to_string()));
        }
        if raw
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || c == '\\')
        {
            return Err(unsafe_url(
                "URL contains whitespace, control characters, or backslashes",
            ));
        }

        let scheme = detect_http_scheme(raw)?;
        let rest = &raw[scheme.as_str().len() + 3..]; // skip "scheme://"
        let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        let authority = &rest[..authority_end];
        if authority.is_empty() {
            return Err(unsafe_url("URL has no host"));
        }
        if authority.contains('@') {
            return Err(unsafe_url("credentials in URLs are not allowed"));
        }

        let (host_part, port_part) = split_authority(authority)?;
        if host_part.is_empty() {
            return Err(unsafe_url("URL has no host"));
        }
        if host_part.contains('%') {
            return Err(unsafe_url("percent-encoded hosts are not allowed"));
        }

        let explicit_port = match port_part {
            Some(port) => {
                let port: u16 = port
                    .parse()
                    .map_err(|_| unsafe_url("URL port is not a valid number"))?;
                if port == 0 || port != scheme.default_port() {
                    return Err(unsafe_url("URL uses a non-standard port"));
                }
                Some(port)
            }
            None => None,
        };

        let host = normalize_host(host_part)?;
        let ip = classify_host(&host)?;
        if let Some(ip) = ip {
            ensure_allowed_ip(ip)?;
        }

        Ok(Self {
            raw: raw.to_string(),
            scheme,
            host,
            explicit_port,
            ip,
        })
    }

    /// The trimmed original URL, used as the request target.
    pub fn as_str(&self) -> &str {
        &self.raw
    }

    /// The URL scheme.
    pub fn scheme(&self) -> HttpScheme {
        self.scheme
    }

    /// Normalized, lowercase host without brackets.
    pub fn host(&self) -> &str {
        &self.host
    }

    /// The port explicitly present in the URL, if any.
    pub fn explicit_port(&self) -> Option<u16> {
        self.explicit_port
    }

    /// The effective port: the explicit one or the scheme default.
    pub fn port(&self) -> u16 {
        self.explicit_port
            .unwrap_or_else(|| self.scheme.default_port())
    }

    /// The literal address of the host, when it is an IP literal.
    pub fn ip(&self) -> Option<IpAddr> {
        self.ip
    }
}

impl fmt::Display for HttpUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.raw)
    }
}

/// A brand-extractor input that passed the policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrandSource {
    /// A free-form brand description.
    Text(String),
    /// A validated public http(s) URL.
    Url(HttpUrl),
}

/// Validates a creative brief and returns it trimmed.
///
/// # Errors
///
/// Returns [`AiError::InvalidRequest`] when the brief is empty or longer than
/// [`MAX_BRIEF_CHARS`] characters.
pub fn validate_compose_brief(brief: &str) -> Result<String, AiError> {
    validate_text(brief, MAX_BRIEF_CHARS, "brief")
}

/// Validates a brand-extractor input and classifies it as text or URL.
///
/// A string whose leading scheme is `http` or `https` must be a valid public
/// URL; any other leading scheme followed by `://` is rejected. Everything else
/// is treated as a plain description.
///
/// # Errors
///
/// Returns [`AiError::InvalidRequest`] when the input is empty or too long, and
/// [`AiError::UnsafeUrl`] when it looks like a URL that the policy rejects.
pub fn validate_brand_source(input: &str) -> Result<BrandSource, AiError> {
    let trimmed = validate_text(input, MAX_BRAND_INPUT_CHARS, "input")?;
    match leading_scheme(&trimmed) {
        Some(scheme)
            if scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https") =>
        {
            Ok(BrandSource::Url(HttpUrl::parse(&trimmed)?))
        }
        Some(scheme) if trimmed[scheme.len()..].starts_with("://") => {
            Err(unsafe_url("only http and https URLs are supported"))
        }
        _ => Ok(BrandSource::Text(trimmed)),
    }
}

/// Whether `ip` is outside the public unicast space and must not be fetched.
///
/// IPv4-mapped, IPv4-compatible, NAT64, and 6to4 IPv6 addresses are checked
/// against the embedded IPv4 policy.
pub fn is_forbidden_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => is_forbidden_ipv4(ip),
        IpAddr::V6(ip) => is_forbidden_ipv6(ip),
    }
}

/// Rejects an address that is not public.
///
/// # Errors
///
/// Returns [`AiError::UnsafeUrl`] with a non-address-specific message.
pub fn ensure_allowed_ip(ip: IpAddr) -> Result<(), AiError> {
    if is_forbidden_ip(ip) {
        Err(unsafe_url("the host is not a public address"))
    } else {
        Ok(())
    }
}

// ── Text validation ────────────────────────────────────────────────────

fn validate_text(value: &str, max_chars: usize, label: &str) -> Result<String, AiError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AiError::InvalidRequest(format!(
            "{label} must not be empty"
        )));
    }
    if trimmed.chars().count() > max_chars {
        return Err(AiError::InvalidRequest(format!(
            "{label} must be at most {max_chars} characters"
        )));
    }
    Ok(trimmed.to_string())
}

/// The leading URL scheme of `input`, if it starts with `scheme:`.
fn leading_scheme(input: &str) -> Option<&str> {
    let colon = input.find(':')?;
    let scheme = &input[..colon];
    let mut chars = scheme.chars();
    let first = chars.next()?;
    if !first.is_ascii_alphabetic() {
        return None;
    }
    if !chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.')) {
        return None;
    }
    Some(scheme)
}

// ── URL parsing ────────────────────────────────────────────────────────

fn detect_http_scheme(raw: &str) -> Result<HttpScheme, AiError> {
    let rest = raw
        .get(..7)
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    if rest.starts_with("http") && raw.get(4..7) == Some("://") {
        return Ok(HttpScheme::Http);
    }
    let rest = raw
        .get(..8)
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    if rest.starts_with("https") && raw.get(5..8) == Some("://") {
        return Ok(HttpScheme::Https);
    }
    Err(unsafe_url("URL must start with http:// or https://"))
}

/// Splits `host[:port]` or `[ipv6][:port]` without decoding anything.
fn split_authority(authority: &str) -> Result<(&str, Option<&str>), AiError> {
    if let Some(rest) = authority.strip_prefix('[') {
        let close = rest
            .find(']')
            .ok_or_else(|| unsafe_url("IPv6 host is missing its closing bracket"))?;
        let host = &rest[..close];
        let remainder = &rest[close + 1..];
        if remainder.is_empty() {
            return Ok((host, None));
        }
        let port = remainder
            .strip_prefix(':')
            .ok_or_else(|| unsafe_url("invalid URL authority"))?;
        if port.is_empty() {
            return Err(unsafe_url("URL port is empty"));
        }
        return Ok((host, Some(port)));
    }

    match authority.rsplit_once(':') {
        Some((host, port)) => {
            if port.is_empty() {
                return Err(unsafe_url("URL port is empty"));
            }
            if !port.chars().all(|c| c.is_ascii_digit()) {
                return Err(unsafe_url("URL port is not a number"));
            }
            if host.contains(':') {
                return Err(unsafe_url("IPv6 hosts must be bracketed"));
            }
            Ok((host, Some(port)))
        }
        None => Ok((authority, None)),
    }
}

/// Lowercases the host and drops a single trailing dot.
fn normalize_host(host: &str) -> Result<String, AiError> {
    if !host.is_ascii() {
        return Err(unsafe_url("internationalized hosts are not supported"));
    }
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty() {
        return Err(unsafe_url("URL has no host"));
    }
    if host.contains(' ') {
        return Err(unsafe_url("URL host contains spaces"));
    }
    Ok(host)
}

/// Resolves the normalized host to a literal address when it is one, and
/// applies the hostname denylist otherwise.
fn classify_host(host: &str) -> Result<Option<IpAddr>, AiError> {
    if let Ok(ip) = host.parse::<IpAddr>() {
        return Ok(Some(ip));
    }
    if let Some(ip) = parse_ipv4_whatwg(host) {
        return Ok(Some(IpAddr::V4(ip)));
    }
    if last_label_is_numeric(host) {
        return Err(unsafe_url("numeric host is not a valid address"));
    }
    if is_forbidden_hostname(host) {
        return Err(unsafe_url("the host is not a public hostname"));
    }
    Ok(None)
}

/// Whether the final label looks like a number, so a browser could parse the
/// host as an IPv4 address we failed to normalize.
fn last_label_is_numeric(host: &str) -> bool {
    let last = host.rsplit('.').next().unwrap_or(host);
    !last.is_empty()
        && (last.chars().all(|c| c.is_ascii_digit())
            || last
                .strip_prefix("0x")
                .or_else(|| last.strip_prefix("0X"))
                .is_some_and(|hex| !hex.is_empty() && hex.chars().all(|c| c.is_ascii_hexdigit())))
}

/// Obvious local or metadata hostnames. Anything else is re-checked after DNS.
fn is_forbidden_hostname(host: &str) -> bool {
    host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host.ends_with(".internal")
        || host == "metadata"
        || host == "instance-data"
        || host == "ip6-localhost"
        || host == "ip6-loopback"
        // Single-label names resolve through search domains, which are
        // private by nature; public sites always carry a dot.
        || !host.contains('.')
}

/// Parses a host as IPv4 using the WHATWG URL rules, so shorthand and
/// non-decimal forms (`127.1`, `0x7f.0.0.1`, `0177.0.0.1`, `2130706433`) are
/// normalized exactly like a browser would before the denylist sees them.
fn parse_ipv4_whatwg(host: &str) -> Option<Ipv4Addr> {
    let mut parts: Vec<&str> = host.split('.').collect();
    if parts.last() == Some(&"") {
        parts.pop();
    }
    if parts.is_empty() || parts.len() > 4 {
        return None;
    }
    let mut numbers = Vec::with_capacity(parts.len());
    for part in &parts {
        numbers.push(parse_ipv4_number(part)?);
    }

    let mut value: u32 = 0;
    let last_index = numbers.len() - 1;
    for (index, number) in numbers.iter().enumerate() {
        if index == last_index {
            let remaining_bytes = 4 - index;
            let limit = 256_u64.pow(remaining_bytes as u32);
            if *number >= limit {
                return None;
            }
            value = value.wrapping_add(*number as u32);
        } else {
            if *number > 255 {
                return None;
            }
            value = value.wrapping_add((*number as u32) << (8 * (3 - index)));
        }
    }
    Some(Ipv4Addr::from(value))
}

fn parse_ipv4_number(part: &str) -> Option<u64> {
    if part.is_empty() {
        return None;
    }
    let (digits, radix) =
        if let Some(hex) = part.strip_prefix("0x").or_else(|| part.strip_prefix("0X")) {
            (hex, 16)
        } else if part.len() > 1 && part.starts_with('0') {
            (&part[1..], 8)
        } else {
            (part, 10)
        };
    if digits.is_empty() {
        return Some(0);
    }
    if !digits.chars().all(|c| c.is_digit(radix)) {
        return None;
    }
    u64::from_str_radix(digits, radix).ok()
}

// ── Address denylist ───────────────────────────────────────────────────

fn is_forbidden_ipv4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_multicast()
        || ip.is_unspecified()
        || ip.is_broadcast()
        || ip.is_documentation()
        // 0.0.0.0/8 "this network".
        || a == 0
        // 100.64.0.0/10 carrier-grade NAT (includes 100.100.100.200).
        || (a == 100 && (64..=127).contains(&b))
        // 192.0.0.0/24 IETF protocol assignments (includes 192.0.0.192).
        || (a == 192 && b == 0 && c == 0)
        // 198.18.0.0/15 benchmarking.
        || (a == 198 && (b == 18 || b == 19))
        // 240.0.0.0/4 reserved and broadcast.
        || a >= 240
}

fn is_forbidden_ipv6(ip: Ipv6Addr) -> bool {
    if let Some(embedded) = embedded_ipv4(ip) {
        if is_forbidden_ipv4(embedded) {
            return true;
        }
    }
    let segments = ip.segments();
    ip.is_loopback()
        || ip.is_unspecified()
        || ip.is_multicast()
        // fc00::/7 unique local (includes fd00:ec2::254).
        || (segments[0] & 0xfe00) == 0xfc00
        // fe80::/10 link-local.
        || (segments[0] & 0xffc0) == 0xfe80
        // fec0::/10 deprecated site-local.
        || (segments[0] & 0xffc0) == 0xfec0
        // 2001:db8::/32 documentation.
        || (segments[0] == 0x2001 && segments[1] == 0x0db8)
}

/// IPv4 address embedded in an IPv6 one, for the transition forms that route
/// to it: IPv4-mapped, IPv4-compatible, NAT64, and 6to4.
fn embedded_ipv4(ip: Ipv6Addr) -> Option<Ipv4Addr> {
    let s = ip.segments();
    let from_pair = |high: u16, low: u16| {
        Ipv4Addr::new((high >> 8) as u8, high as u8, (low >> 8) as u8, low as u8)
    };
    // ::ffff:a.b.c.d
    if s[0..5].iter().all(|&part| part == 0) && s[5] == 0xffff {
        return Some(from_pair(s[6], s[7]));
    }
    // ::a.b.c.d (IPv4-compatible, deprecated), excluding :: and ::1.
    if s[0..6].iter().all(|&part| part == 0) && (s[6] != 0 || s[7] > 1) {
        return Some(from_pair(s[6], s[7]));
    }
    // 64:ff9b::/96 NAT64 well-known prefix.
    if s[0] == 0x0064 && s[1] == 0xff9b && s[2..6].iter().all(|&part| part == 0) {
        return Some(from_pair(s[6], s[7]));
    }
    // 2002:a.b.c.d::/48 6to4.
    if s[0] == 0x2002 {
        return Some(from_pair(s[1], s[2]));
    }
    None
}

fn unsafe_url(detail: &str) -> AiError {
    AiError::UnsafeUrl(detail.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_unsafe(raw: &str) {
        let result = HttpUrl::parse(raw);
        assert!(
            matches!(result, Err(AiError::UnsafeUrl(_))),
            "{raw}: {result:?}"
        );
    }

    fn assert_allowed(raw: &str) {
        let url = HttpUrl::parse(raw).unwrap_or_else(|err| panic!("{raw}: {err}"));
        assert_eq!(url.as_str(), raw.trim());
    }

    #[test]
    fn public_urls_are_accepted() {
        assert_allowed("https://example.com/path?q=1#frag");
        assert_allowed("http://example.com");
        assert_allowed("http://example.com:80/");
        assert_allowed("https://example.com:443/");
        assert_allowed("http://8.8.8.8/");
        assert_allowed("https://[2001:4860:4860::8888]/");
        assert_allowed("http://[2606:4700:4700::1111]:80/");
    }

    #[test]
    fn scheme_and_authority_are_normalized() {
        let url = HttpUrl::parse("HTTPS://Example.COM./A").unwrap();
        assert_eq!(url.host(), "example.com");
        assert_eq!(url.scheme(), HttpScheme::Https);
        assert_eq!(url.port(), 443);
        assert_eq!(url.explicit_port(), None);
        assert_eq!(url.ip(), None);
    }

    #[test]
    fn non_http_schemes_are_rejected() {
        for raw in [
            "ftp://example.com",
            "file:///etc/passwd",
            "javascript://alert(1)",
            "data://text/html,hi",
            "ws://example.com",
        ] {
            assert_unsafe(raw);
        }
    }

    #[test]
    fn credentials_are_rejected() {
        for raw in [
            "http://user:pass@example.com/",
            "https://user@example.com/",
            "http://example.com@127.0.0.1/",
        ] {
            assert_unsafe(raw);
        }
    }

    #[test]
    fn non_standard_ports_are_rejected() {
        for raw in [
            "http://example.com:8080/",
            "https://example.com:8443/",
            "http://example.com:443/",
            "https://example.com:80/",
            "http://example.com:0/",
            "http://example.com:99999/",
        ] {
            assert_unsafe(raw);
        }
    }

    #[test]
    fn localhost_names_are_rejected() {
        for raw in [
            "http://localhost/",
            "http://LOCALHOST./",
            "http://app.localhost/",
            "http://printer.local/",
            "http://metadata.google.internal/",
            "http://metadata/",
            "http://intranet/",
        ] {
            assert_unsafe(raw);
        }
    }

    #[test]
    fn loopback_ipv4_is_rejected_in_every_numeric_form() {
        for raw in [
            "http://127.0.0.1/",
            "http://127.1/",
            "http://2130706433/",
            "http://0x7f000001/",
            "http://0x7f.0.0.1/",
            "http://0177.0.0.1/",
            "http://127.0.0.1./",
        ] {
            assert_unsafe(raw);
        }
    }

    #[test]
    fn private_and_reserved_ipv4_are_rejected() {
        for raw in [
            "http://10.0.0.1/",
            "http://172.16.0.1/",
            "http://192.168.1.1/",
            "http://169.254.169.254/",
            "http://100.100.100.200/",
            "http://192.0.0.192/",
            "http://0.0.0.0/",
            "http://224.0.0.1/",
            "http://255.255.255.255/",
            "http://198.18.0.1/",
        ] {
            assert_unsafe(raw);
        }
    }

    #[test]
    fn ipv6_loopback_private_link_local_and_metadata_are_rejected() {
        for raw in [
            "http://[::1]/",
            "http://[::]/",
            "http://[fe80::1]/",
            "http://[fc00::1]/",
            "http://[fd00:ec2::254]/",
            "http://[ff02::1]/",
            "http://[::ffff:127.0.0.1]/",
            "http://[::ffff:169.254.169.254]/",
            "http://[64:ff9b::a9fe:a9fe]/",
            "http://[2002:7f00:1::]/",
            "http://[2001:db8::1]/",
        ] {
            assert_unsafe(raw);
        }
    }

    #[test]
    fn zone_identifiers_and_malformed_authorities_are_rejected() {
        for raw in [
            "http://[fe80::1%25eth0]/",
            "http://[::1/",
            "http://example.com:/",
            "http://example.com:abc/",
            "http://example.com:80:90/",
            "http://exa mple.com/",
            "http://example.com\\@evil.com/",
            "http:///path",
        ] {
            assert_unsafe(raw);
        }
    }

    #[test]
    fn is_forbidden_ip_covers_the_denylist() {
        for allowed in ["8.8.8.8", "1.1.1.1", "2606:4700:4700::1111"] {
            assert!(!is_forbidden_ip(allowed.parse().unwrap()), "{allowed}");
        }
        for forbidden in [
            "127.0.0.1",
            "10.1.2.3",
            "169.254.169.254",
            "100.100.100.200",
            "0.0.0.0",
            "224.0.0.1",
            "::1",
            "fe80::1",
            "fd00:ec2::254",
            "::ffff:192.168.0.1",
        ] {
            assert!(is_forbidden_ip(forbidden.parse().unwrap()), "{forbidden}");
        }
    }

    #[test]
    fn briefs_must_be_non_empty_and_bounded() {
        assert_eq!(validate_compose_brief("  Launch  ").unwrap(), "Launch");
        assert!(matches!(
            validate_compose_brief("   "),
            Err(AiError::InvalidRequest(_))
        ));
        let long = "a".repeat(MAX_BRIEF_CHARS + 1);
        assert!(matches!(
            validate_compose_brief(&long),
            Err(AiError::InvalidRequest(_))
        ));
        let max = "a".repeat(MAX_BRIEF_CHARS);
        assert!(validate_compose_brief(&max).is_ok());
    }

    #[test]
    fn brand_sources_are_classified() {
        assert_eq!(
            validate_brand_source("  Café Lunar, tostado artesanal  ").unwrap(),
            BrandSource::Text("Café Lunar, tostado artesanal".to_string())
        );
        // A colon in prose is not a URL scheme.
        assert!(matches!(
            validate_brand_source("Nota: marca de café"),
            Ok(BrandSource::Text(_))
        ));
        assert!(matches!(
            validate_brand_source("https://example.com"),
            Ok(BrandSource::Url(_))
        ));
        assert!(matches!(
            validate_brand_source("   "),
            Err(AiError::InvalidRequest(_))
        ));
        assert!(matches!(
            validate_brand_source("ftp://example.com"),
            Err(AiError::UnsafeUrl(_))
        ));
        assert!(matches!(
            validate_brand_source("http://127.0.0.1"),
            Err(AiError::UnsafeUrl(_))
        ));
    }
}
