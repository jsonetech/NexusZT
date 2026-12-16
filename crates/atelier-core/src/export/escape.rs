//! HTML escaping shared by the exporters.
//!
//! Ports the private `CodeExporter.esc` from `code-exporter.ts`.

/// Escapes `&`, `<`, `>` and `"` for HTML text and attribute contexts.
///
/// The replacement order matches the TypeScript source: the ampersand runs
/// first, so already-escaped entities are escaped again (`&amp;` becomes
/// `&amp;amp;`). Single quotes are intentionally left untouched, exactly like
/// the source.
pub fn esc(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
