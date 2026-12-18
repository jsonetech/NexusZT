//! Pure brand-page digestion for the brand extractor.
//!
//! When the brand source is a public URL, the server adapter fetches the page
//! and this module turns the (already bounded) response into the compact digest
//! the AI gateway sends to the model. It ports `stripHtmlToText` of the
//! TypeScript oracle: title, meta description, detected hex colors, and a
//! whitespace-collapsed excerpt with scripts, styles, and tags removed.
//!
//! No network, no HTML parser dependency: a small, deliberately forgiving
//! scanner over the markup.

use crate::tokens::is_hex_color;

/// Longest content excerpt kept from a page, in characters.
pub const MAX_EXCERPT_CHARS: usize = 2_600;

/// Most hex colors kept from a page.
pub const MAX_PAGE_COLORS: usize = 12;

/// Condensed view of one fetched brand page.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BrandPageDigest {
    /// Text of the `<title>` element, trimmed.
    pub title: String,
    /// Content of `<meta name="description">`, trimmed.
    pub meta_description: String,
    /// Distinct `#RRGGBB` colors found in the markup, in document order.
    pub colors: Vec<String>,
    /// Visible text, whitespace-collapsed and capped at [`MAX_EXCERPT_CHARS`].
    pub excerpt: String,
}

/// Builds the digest of one HTML (or plain-text) page body.
pub fn digest_brand_page(body: &str) -> BrandPageDigest {
    BrandPageDigest {
        title: element_text(body, "title").unwrap_or_default(),
        meta_description: meta_description(body).unwrap_or_default(),
        colors: hex_colors(body, MAX_PAGE_COLORS),
        excerpt: excerpt(body, MAX_EXCERPT_CHARS),
    }
}

// ── Extraction ────────────────────────────────────────────────────────

/// Text of the first `<tag>` element, case-insensitively.
fn element_text(html: &str, tag: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let open = format!("<{tag}");
    let close = format!("</{tag}");
    let start = lower.find(&open)?;
    let content_start = start + lower[start..].find('>')? + 1;
    let content_end = content_start + lower[content_start..].find(&close)?;
    let text = html.get(content_start..content_end)?.trim();
    (!text.is_empty()).then(|| text.to_string())
}

/// Content of the first `<meta name="description">` tag.
fn meta_description(html: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let mut search_from = 0;
    while let Some(offset) = lower[search_from..].find("<meta") {
        let start = search_from + offset;
        let tag_end = start + lower[start..].find('>')?;
        let tag = html.get(start..=tag_end)?;
        if attribute(tag, "name").is_some_and(|name| name.eq_ignore_ascii_case("description")) {
            let content = attribute(tag, "content").unwrap_or_default();
            let content = content.trim();
            return (!content.is_empty()).then(|| content.to_string());
        }
        search_from = tag_end + 1;
    }
    None
}

/// Value of `name` in one tag, parsing quoted or unquoted attributes.
fn attribute(tag: &str, name: &str) -> Option<String> {
    let bytes = tag.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        while index < bytes.len() && (bytes[index].is_ascii_whitespace() || bytes[index] == b'/') {
            index += 1;
        }
        let name_start = index;
        while index < bytes.len()
            && !bytes[index].is_ascii_whitespace()
            && !matches!(bytes[index], b'=' | b'>' | b'/')
        {
            index += 1;
        }
        if name_start == index {
            index += 1;
            continue;
        }
        let attribute_name = &tag[name_start..index];
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        if bytes.get(index) != Some(&b'=') {
            continue;
        }
        index += 1;
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        let value = match bytes.get(index) {
            Some(&quote @ (b'"' | b'\'')) => {
                index += 1;
                let value_start = index;
                while index < bytes.len() && bytes[index] != quote {
                    index += 1;
                }
                let value = tag.get(value_start..index).unwrap_or_default();
                index += 1;
                value
            }
            _ => {
                let value_start = index;
                while index < bytes.len()
                    && !bytes[index].is_ascii_whitespace()
                    && !matches!(bytes[index], b'>')
                {
                    index += 1;
                }
                tag.get(value_start..index).unwrap_or_default()
            }
        };
        if attribute_name.eq_ignore_ascii_case(name) {
            return Some(value.to_string());
        }
    }
    None
}

/// Distinct `#RRGGBB` colors, capped at `limit`.
fn hex_colors(html: &str, limit: usize) -> Vec<String> {
    let bytes = html.as_bytes();
    let mut colors: Vec<String> = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'#' && index + 7 <= bytes.len() {
            let candidate = &html[index..index + 7];
            if is_hex_color(candidate) {
                let next = bytes.get(index + 7).copied();
                let boundary =
                    next.is_none_or(|byte| !byte.is_ascii_alphanumeric() && byte != b'_');
                if boundary && !colors.iter().any(|seen| seen == candidate) {
                    colors.push(candidate.to_string());
                    if colors.len() == limit {
                        break;
                    }
                }
                index += 7;
                continue;
            }
        }
        index += 1;
    }
    colors
}

/// Visible text of the page, whitespace-collapsed and capped.
fn excerpt(html: &str, max_chars: usize) -> String {
    collapse_whitespace(&strip_markup(html))
        .chars()
        .take(max_chars)
        .collect()
}

/// Removes script/style elements and every tag, leaving text nodes separated.
fn strip_markup(html: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let bytes = html.as_bytes();
    let mut out = String::with_capacity(html.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'<' {
            if lower[index..].starts_with("<script") {
                index = skip_element(&lower, index, "script");
                out.push(' ');
                continue;
            }
            if lower[index..].starts_with("<style") {
                index = skip_element(&lower, index, "style");
                out.push(' ');
                continue;
            }
            match lower[index..].find('>') {
                Some(offset) => index += offset + 1,
                None => index = bytes.len(),
            }
            out.push(' ');
            continue;
        }
        match html[index..].chars().next() {
            Some(character) => {
                out.push(character);
                index += character.len_utf8();
            }
            None => break,
        }
    }
    out
}

/// Index just past the closing tag of `tag`, or the end of input.
fn skip_element(lower: &str, start: usize, tag: &str) -> usize {
    let Some(open_end) = lower[start..].find('>') else {
        return lower.len();
    };
    let content_start = start + open_end + 1;
    let close = format!("</{tag}");
    match lower[content_start..].find(&close) {
        Some(offset) => {
            let close_start = content_start + offset;
            match lower[close_start..].find('>') {
                Some(end) => close_start + end + 1,
                None => lower.len(),
            }
        }
        None => lower.len(),
    }
}

fn collapse_whitespace(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        if character.is_whitespace() {
            if !out.ends_with(' ') {
                out.push(' ');
            }
        } else {
            out.push(character);
        }
    }
    out.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r##"<!doctype html>
<html><head>
<title>  Café Lunar — Tostado artesanal </title>
<meta content="Café de especialidad" name="description">
<style>.brand { color: #AABBCC; }</style>
<script>const secret = "#DEADBE";</script>
</head>
<body><h1 style="color:#112233">Hola</h1>
<p>Somos   una marca
de café &amp; pan.</p></body></html>"##;

    #[test]
    fn digest_extracts_title_meta_colors_and_excerpt() {
        let digest = digest_brand_page(PAGE);
        assert_eq!(digest.title, "Café Lunar — Tostado artesanal");
        assert_eq!(digest.meta_description, "Café de especialidad");
        // Like the oracle, colors are scanned over the raw markup, so the
        // style and script blocks contribute too.
        assert_eq!(
            digest.colors,
            vec![
                "#AABBCC".to_string(),
                "#DEADBE".to_string(),
                "#112233".to_string()
            ]
        );
        assert!(digest.excerpt.contains("Hola"));
        assert!(digest
            .excerpt
            .contains("Somos una marca de café &amp; pan."));
        assert!(!digest.excerpt.contains("secret"));
        assert!(!digest.excerpt.contains('<'));
    }

    #[test]
    fn colors_are_distinct_bounded_and_boundary_checked() {
        let html = "#111111 #111111 #222222 #1234567 #33333g #ABCDEF";
        assert_eq!(
            hex_colors(html, 12),
            vec![
                "#111111".to_string(),
                "#222222".to_string(),
                "#ABCDEF".to_string()
            ]
        );
        assert_eq!(hex_colors(html, 1), vec!["#111111".to_string()]);
    }

    #[test]
    fn excerpt_is_capped_and_collapsed() {
        let html = format!("<p>{}</p>", "x ".repeat(MAX_EXCERPT_CHARS));
        assert_eq!(
            excerpt(&html, MAX_EXCERPT_CHARS).chars().count(),
            MAX_EXCERPT_CHARS
        );
        assert!(!excerpt(&html, 10).contains("  "));
    }

    #[test]
    fn missing_fields_default_to_empty() {
        let digest = digest_brand_page("plain text, no markup");
        assert_eq!(digest.title, "");
        assert_eq!(digest.meta_description, "");
        assert!(digest.colors.is_empty());
        assert_eq!(digest.excerpt, "plain text, no markup");
    }

    #[test]
    fn unterminated_markup_is_tolerated() {
        let digest = digest_brand_page("<script>never closed #123456");
        assert!(!digest.excerpt.contains("never closed"));
        assert_eq!(digest.colors, vec!["#123456".to_string()]);
    }

    #[test]
    fn hex_colors_are_validated() {
        assert!(is_hex_color("#A1b2C3"));
        assert!(!is_hex_color("#A1b2C"));
        assert!(!is_hex_color("A1b2C3"));
        assert!(!is_hex_color("#A1b2C3 "));
        assert!(!is_hex_color("#GGGGGG"));
    }
}
