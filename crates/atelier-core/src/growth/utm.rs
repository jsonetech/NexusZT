//! UTM link helpers.
//!
//! Ports `GrowthService.sanitizeExternalUrl`, `buildUtmCsv`, and
//! `buildTrackerScriptTag` from `growth-service.ts`.

use crate::model::UtmLinkRecord;

/// Fallback used by [`sanitize_external_url`], the default argument of the
/// TypeScript `sanitizeExternalUrl(raw, fallback = 'https://tusitio.com')`.
pub const DEFAULT_URL_FALLBACK: &str = "https://tusitio.com";

/// Sanitizes a user-supplied URL with the default fallback.
pub fn sanitize_external_url(raw: &str) -> String {
    sanitize_external_url_with_fallback(raw, DEFAULT_URL_FALLBACK)
}

/// Sanitizes a user-supplied URL.
///
/// Ports the TypeScript regular expressions without a regex dependency:
///
/// - empty or whitespace-only input returns `fallback`;
/// - `http://` and `https://` prefixes (ASCII case-insensitive) are kept as-is;
/// - `javascript:`, `data:` and `vbscript:` prefixes return `fallback`;
/// - anything else is prefixed with `https://` after stripping leading `/`.
///
/// Quirks of the source are preserved: `ftp://x` becomes `https://ftp://x`,
/// and `javascript` without a colon becomes `https://javascript`.
pub fn sanitize_external_url_with_fallback(raw: &str, fallback: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return fallback.to_string();
    }
    if starts_with_ignore_ascii_case(trimmed, "http://")
        || starts_with_ignore_ascii_case(trimmed, "https://")
    {
        return trimmed.to_string();
    }
    if has_dangerous_scheme(trimmed) {
        return fallback.to_string();
    }
    format!("https://{}", trimmed.trim_start_matches('/'))
}

/// ASCII case-insensitive `starts_with` that never splits a UTF-8 boundary.
fn starts_with_ignore_ascii_case(value: &str, prefix: &str) -> bool {
    value
        .get(..prefix.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
}

/// Matches the TypeScript `/^(javascript|data|vbscript):/i`.
fn has_dangerous_scheme(value: &str) -> bool {
    ["javascript", "data", "vbscript"].iter().any(|scheme| {
        starts_with_ignore_ascii_case(value, scheme)
            && value.as_bytes().get(scheme.len()) == Some(&b':')
    })
}

/// Escapes a string like the JavaScript `encodeURIComponent`.
///
/// Unreserved characters (`A-Z a-z 0-9 - _ . ! ~ * ' ( )`) are kept, every
/// other byte of the UTF-8 encoding becomes `%XX` uppercase hex.
pub(crate) fn encode_uri_component(input: &str) -> String {
    let mut encoded = String::with_capacity(input.len());
    for &byte in input.as_bytes() {
        if is_uri_component_unreserved(byte) {
            encoded.push(char::from(byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

/// Characters `encodeURIComponent` does not escape.
fn is_uri_component_unreserved(byte: u8) -> bool {
    byte.is_ascii_alphanumeric()
        || matches!(
            byte,
            b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
        )
}

/// Builds the CSV export of the saved UTM links.
///
/// The header is unquoted and every data cell is always wrapped in double
/// quotes with inner quotes doubled. Rows are joined with `\n` and there is no
/// trailing newline, exactly like the TypeScript source.
pub fn build_utm_csv(links: &[UtmLinkRecord]) -> String {
    let header = [
        "Nombre",
        "Source",
        "Medium",
        "Campaign",
        "Content",
        "Term",
        "URL Completa",
    ];
    let mut rows = Vec::with_capacity(links.len() + 1);
    rows.push(header.join(","));
    for link in links {
        let cells = [
            &link.label,
            &link.utm_source,
            &link.utm_medium,
            &link.utm_campaign,
            &link.utm_content,
            &link.utm_term,
            &link.full_url,
        ];
        let row = cells
            .iter()
            .map(|cell| format!("\"{}\"", cell.replace('"', "\"\"")))
            .collect::<Vec<_>>()
            .join(",");
        rows.push(row);
    }
    rows.join("\n")
}

/// Builds the async tracker `<script>` tag for a site.
///
/// `origin` replaces the browser-derived `getOriginUrl()` of the TypeScript
/// service, so this function stays pure.
pub fn build_tracker_script_tag(site_id: &str, origin: &str) -> String {
    format!(
        "<script async src=\"{origin}/api/growth/tracker.js?siteId={}\"></script>",
        encode_uri_component(site_id)
    )
}
