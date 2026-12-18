//! Public-surface SSRF and input-validation cases of the AI ports.
//!
//! The exhaustive tables live in the module unit tests; this file pins the
//! contract external crates (the server, the gateway) consume: the
//! [`HttpUrl`] parser, the address denylist, the brand-source classifier, and
//! the brand-page digest.

use std::net::IpAddr;

use atelier_core::brand::digest_brand_page;
use atelier_core::net_policy::{
    is_forbidden_ip, validate_brand_source, validate_compose_brief, BrandSource, HttpScheme,
    HttpUrl,
};
use atelier_core::ports::AiError;
use atelier_core::tokens::is_hex_color;

#[test]
fn public_http_urls_parse_and_normalize() {
    let url = HttpUrl::parse("https://Example.COM./landing?utm=1").unwrap();
    assert_eq!(url.scheme(), HttpScheme::Https);
    assert_eq!(url.host(), "example.com");
    assert_eq!(url.port(), 443);
    assert_eq!(url.as_str(), "https://Example.COM./landing?utm=1");
    assert!(url.ip().is_none());

    let literal = HttpUrl::parse("http://[2606:4700:4700::1111]:80/").unwrap();
    assert!(literal.ip().is_some());
}

#[test]
fn unsafe_urls_are_rejected_by_category() {
    let cases: &[(&str, &str)] = &[
        // scheme
        ("ftp://example.com", "scheme"),
        ("file:///etc/passwd", "scheme"),
        ("data://text/plain,hi", "scheme"),
        // credentials
        ("http://user:pass@example.com", "credentials"),
        ("http://token@example.com", "credentials"),
        // port
        ("http://example.com:8080", "port"),
        // hostname
        ("http://localhost", "localhost"),
        ("http://app.localhost", "localhost"),
        ("http://metadata.google.internal", "metadata"),
        // IPv4 forms
        ("http://127.0.0.1", "loopback"),
        ("http://127.1", "loopback shorthand"),
        ("http://2130706433", "loopback decimal"),
        ("http://0x7f.0.0.1", "loopback hex"),
        ("http://0177.0.0.1", "loopback octal"),
        ("http://10.0.0.1", "private"),
        ("http://192.168.0.1", "private"),
        ("http://169.254.169.254", "link-local metadata"),
        ("http://100.100.100.200", "metadata"),
        ("http://192.0.0.192", "metadata"),
        ("http://224.0.0.1", "multicast"),
        ("http://0.0.0.0", "unspecified"),
        // IPv6 forms
        ("http://[::1]", "loopback"),
        ("http://[::]", "unspecified"),
        ("http://[fe80::1]", "link-local"),
        ("http://[fc00::1]", "unique local"),
        ("http://[fd00:ec2::254]", "metadata"),
        ("http://[ff02::1]", "multicast"),
        ("http://[::ffff:127.0.0.1]", "mapped loopback"),
        ("http://[64:ff9b::a9fe:a9fe]", "NAT64 metadata"),
    ];
    for (raw, category) in cases {
        assert!(
            matches!(HttpUrl::parse(raw), Err(AiError::UnsafeUrl(_))),
            "{category}: {raw} must be rejected"
        );
    }
}

#[test]
fn the_address_denylist_is_public_and_exhaustive() {
    for allowed in ["8.8.8.8", "1.1.1.1", "2001:4860:4860::8888"] {
        let ip: IpAddr = allowed.parse().unwrap();
        assert!(!is_forbidden_ip(ip), "{allowed} must be allowed");
    }
    for forbidden in [
        "127.0.0.1",
        "10.0.0.1",
        "172.16.0.1",
        "192.168.0.1",
        "169.254.169.254",
        "100.100.100.200",
        "0.0.0.0",
        "224.0.0.1",
        "::1",
        "::",
        "fe80::1",
        "fd00:ec2::254",
        "ff02::1",
        "::ffff:169.254.169.254",
    ] {
        let ip: IpAddr = forbidden.parse().unwrap();
        assert!(is_forbidden_ip(ip), "{forbidden} must be rejected");
    }
}

#[test]
fn brand_sources_are_text_or_url() {
    assert_eq!(
        validate_brand_source("  Café Lunar  ").unwrap(),
        BrandSource::Text("Café Lunar".to_string())
    );
    assert_eq!(
        validate_brand_source("Nota: marca de café").unwrap(),
        BrandSource::Text("Nota: marca de café".to_string())
    );
    assert!(matches!(
        validate_brand_source("https://example.com").unwrap(),
        BrandSource::Url(_)
    ));
    assert!(matches!(
        validate_brand_source("http://127.0.0.1"),
        Err(AiError::UnsafeUrl(_))
    ));
    assert!(matches!(
        validate_brand_source("  "),
        Err(AiError::InvalidRequest(_))
    ));
}

#[test]
fn briefs_are_bounded() {
    assert!(validate_compose_brief("Launch").is_ok());
    assert!(matches!(
        validate_compose_brief(""),
        Err(AiError::InvalidRequest(_))
    ));
    let too_long = "a".repeat(atelier_core::net_policy::MAX_BRIEF_CHARS + 1);
    assert!(matches!(
        validate_compose_brief(&too_long),
        Err(AiError::InvalidRequest(_))
    ));
}

#[test]
fn brand_pages_digest_without_markup() {
    let digest = digest_brand_page(
        "<title>Lunar</title><meta name=\"description\" content=\"Night\">\
         <script>alert(1)</script><p style=\"color:#112233\">Skin rituals</p>",
    );
    assert_eq!(digest.title, "Lunar");
    assert_eq!(digest.meta_description, "Night");
    assert_eq!(digest.colors, vec!["#112233".to_string()]);
    assert_eq!(digest.excerpt, "Lunar Skin rituals");
    assert!(is_hex_color("#A1b2C3"));
    assert!(!is_hex_color("#A1b2C"));
}
