//! Filesystem-backed design-system resource catalog.
//!
//! Implements [`ResourceCatalogPort`] over the static `aistudio` asset tree.
//! The asset index (themes, patterns, core layers, design blocks) is built
//! lazily on first use and cached for the life of the adapter; every read is
//! confined to the configured root.
//!
//! The parsing rules mirror the Atelier browser server exactly: theme metadata
//! comes from the first CSS line, pattern metadata from the header comment, and
//! style snippets from the design-block Markdown. Unknown bundle identifiers
//! fall back to `001` / `split`, as in the original server.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;

use atelier_core::model::resource::{
    InkCoverageMode, ResourceBundlePayload, ResourceCatalogPayload, ResourcePatternMeta,
    ResourceThemeMeta, StyleSnippetResult,
};
use atelier_core::ports::{ResourceCatalogPort, ResourceError};

/// Core CSS layers of the design system, in cascade order.
///
/// Kept identical to the Atelier server so the catalog and the bundle expose
/// the same subset and the same concatenation order.
const CORE_LAYER_PREFIXES: [&str; 21] = [
    "core.entry",
    "reset",
    "properties",
    "ref",
    "sys.base",
    "cmp",
    "a11y",
    "typography",
    "elements",
    "primitives",
    "_tones",
    "data",
    "content",
    "emphasis",
    "document",
    "forms",
    "identity",
    "utilities",
    "page",
    "pagination",
    "fallbacks",
];

/// Filesystem adapter of [`ResourceCatalogPort`].
///
/// The root is the `aistudio` asset directory (`public/assets/aistudio` in the
/// web build), supplied by the caller so no absolute path is hardcoded. The
/// index is built once and shared across threads.
#[derive(Debug)]
pub struct FilesystemResourceCatalog {
    root: PathBuf,
    index: OnceLock<ResourceIndex>,
}

impl FilesystemResourceCatalog {
    /// Creates the adapter over `root`.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            index: OnceLock::new(),
        }
    }

    /// Configured asset root.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Returns the cached index, building it on first use.
    fn index(&self) -> Result<&ResourceIndex, ResourceError> {
        if let Some(index) = self.index.get() {
            return Ok(index);
        }
        let built = ResourceIndex::build(&self.root)?;
        Ok(self.index.get_or_init(|| built))
    }
}

impl ResourceCatalogPort for FilesystemResourceCatalog {
    fn catalog(&self) -> Result<ResourceCatalogPayload, ResourceError> {
        let index = self.index()?;
        Ok(ResourceCatalogPayload {
            themes: index
                .themes
                .values()
                .map(|theme| ResourceThemeMeta {
                    id: theme.id.clone(),
                    title: theme.title.clone(),
                    contrast_note: theme.contrast_note.clone(),
                    ink_coverage: theme.ink_coverage,
                })
                .collect(),
            patterns: index
                .patterns
                .values()
                .map(|pattern| ResourcePatternMeta {
                    id: pattern.id.clone(),
                    name: pattern.name.clone(),
                    style_hint: pattern.style_hint.clone(),
                    description: pattern.description.clone(),
                })
                .collect(),
            core_layers: CORE_LAYER_PREFIXES
                .iter()
                .filter(|layer| index.core_files.contains_key(**layer))
                .map(|layer| (*layer).to_string())
                .collect(),
        })
    }

    fn bundle(
        &self,
        theme_id: &str,
        pattern_id: &str,
        include_core: bool,
    ) -> Result<ResourceBundlePayload, ResourceError> {
        let index = self.index()?;

        // Identifiers are trimmed and validated here so the adapter behaves
        // like the original route even when a caller passes raw values.
        let raw_theme = theme_id.trim();
        let raw_pattern = pattern_id.trim();

        let safe_theme = if is_theme_id(raw_theme) && index.themes.contains_key(raw_theme) {
            raw_theme.to_string()
        } else {
            "001".to_string()
        };
        let safe_pattern =
            if is_pattern_slug(raw_pattern) && index.patterns.contains_key(raw_pattern) {
                raw_pattern.to_string()
            } else {
                "split".to_string()
            };

        let theme_entry = index.themes.get(&safe_theme);
        let pattern_entry = index.patterns.get(&safe_pattern);

        let theme_css = match theme_entry {
            Some(theme) => read_asset(&self.root, &theme.file)?,
            None => String::new(),
        };
        let pattern_css = match pattern_entry {
            Some(pattern) => read_asset(&self.root, &pattern.file)?,
            None => String::new(),
        };

        let core_css = if include_core {
            let mut parts = Vec::new();
            for layer in CORE_LAYER_PREFIXES {
                if let Some(file) = index.core_files.get(layer) {
                    let css = read_asset(&self.root, file)?;
                    if !css.is_empty() {
                        parts.push(css);
                    }
                }
            }
            parts.join("\n\n")
        } else {
            String::new()
        };

        let theme_title = match theme_entry {
            Some(theme) => theme.title.clone(),
            None => format!("Estilo {safe_theme}"),
        };
        let pattern_title = match pattern_entry {
            Some(pattern) => pattern.name.clone(),
            None => safe_pattern.clone(),
        };

        Ok(ResourceBundlePayload {
            theme_id: safe_theme,
            theme_title,
            theme_css,
            pattern_id: safe_pattern,
            pattern_title,
            pattern_css,
            core_css,
        })
    }

    fn snippet(&self, style_id: &str) -> Result<StyleSnippetResult, ResourceError> {
        let index = self.index()?;
        let raw = style_id.trim();

        let numeric =
            resolve_style_number(raw).ok_or_else(|| ResourceError::InvalidId(raw.to_string()))?;
        let padded = format!("{numeric:03}");
        let block = block_number_for_style(numeric);

        let block_file = index
            .block_files
            .get(&block)
            .ok_or_else(|| ResourceError::NotFound(format!("design block {block}")))?;
        let markdown = read_asset(&self.root, block_file)?;

        parse_style_snippet(&markdown, &padded, block)
            .ok_or_else(|| ResourceError::NotFound(format!("style {padded}")))
    }
}

/// Cached asset index of one root directory.
#[derive(Debug, Default)]
struct ResourceIndex {
    themes: BTreeMap<String, ThemeEntry>,
    patterns: BTreeMap<String, PatternEntry>,
    core_files: BTreeMap<String, String>,
    block_files: BTreeMap<u32, String>,
}

#[derive(Debug)]
struct ThemeEntry {
    id: String,
    file: String,
    title: String,
    contrast_note: String,
    ink_coverage: InkCoverageMode,
}

#[derive(Debug)]
struct PatternEntry {
    id: String,
    file: String,
    name: String,
    style_hint: String,
    description: String,
}

impl ResourceIndex {
    /// Scans `root` once. A missing root yields an empty index, matching the
    /// original server; any other I/O failure is reported.
    fn build(root: &Path) -> Result<Self, ResourceError> {
        let mut index = Self::default();

        let entries = match fs::read_dir(root) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(index),
            Err(_) => return Err(read_failed("resource directory")),
        };

        let mut files = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|_| read_failed("resource directory entry"))?;
            if let Ok(name) = entry.file_name().into_string() {
                files.push(name);
            }
        }
        files.sort();

        for file in &files {
            if let Some(id) = theme_id(file) {
                let raw = read_asset(root, file)?;
                let first_line = raw.split('\n').next().unwrap_or("");
                let title = theme_title(first_line, id);
                let contrast_note = find_contrast(&raw)
                    .unwrap_or("WCAG AA Auditado")
                    .to_string();
                index.themes.insert(
                    id.to_string(),
                    ThemeEntry {
                        id: id.to_string(),
                        file: file.clone(),
                        title,
                        contrast_note,
                        ink_coverage: find_ink_coverage(&raw),
                    },
                );
                continue;
            }

            if let Some(prefix) = pattern_prefix(file) {
                if CORE_LAYER_PREFIXES.contains(&prefix) {
                    index.core_files.insert(prefix.to_string(), file.clone());
                } else {
                    let raw = read_asset(root, file)?;
                    let first_line = raw.split('\n').next().unwrap_or("");
                    let style_hint = find_style_hint(first_line)
                        .map(str::trim)
                        .filter(|hint| !hint.is_empty())
                        .unwrap_or("Patrón estructural")
                        .to_string();
                    let second_line = strip_line_comment(raw.split('\n').nth(2).unwrap_or(""));
                    let description = if second_line.is_empty() {
                        "Patrón estructural nativo con soporte Print/PDF.".to_string()
                    } else {
                        second_line.to_string()
                    };
                    index.patterns.insert(
                        prefix.to_string(),
                        PatternEntry {
                            id: prefix.to_string(),
                            file: file.clone(),
                            name: pattern_name(prefix),
                            style_hint,
                            description,
                        },
                    );
                }
            } else if let Some(block) = block_number(file) {
                index.block_files.insert(block, file.clone());
            }
        }

        Ok(index)
    }
}

// ── File-name classification ──────────────────────────────────────────────

/// Matches `^(\d{3})_[a-f0-9]+\.css$`.
fn theme_id(file: &str) -> Option<&str> {
    let stem = file.strip_suffix(".css")?;
    let (id, hash) = stem.split_once('_')?;
    let valid_id = id.len() == 3 && id.bytes().all(|byte| byte.is_ascii_digit());
    let valid_hash = !hash.is_empty()
        && hash
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'));
    (valid_id && valid_hash).then_some(id)
}

/// Matches `^([a-z0-9_.-]+)_[a-f0-9]+\.css$` case-insensitively, greedy on the
/// prefix, and returns the prefix.
fn pattern_prefix(file: &str) -> Option<&str> {
    let stem = file.strip_suffix(".css")?;
    for (index, _) in stem.rmatch_indices('_') {
        let (prefix, hash_with_separator) = stem.split_at(index);
        let hash = &hash_with_separator[1..];
        if prefix.is_empty() || hash.is_empty() {
            continue;
        }
        let valid_prefix = prefix
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'));
        let valid_hash = hash.bytes().all(|byte| byte.is_ascii_hexdigit());
        if valid_prefix && valid_hash {
            return Some(prefix);
        }
    }
    None
}

/// Matches `^design_bloque_(\d+)_` on a `.md` file and returns the block number.
fn block_number(file: &str) -> Option<u32> {
    if !file.ends_with(".md") {
        return None;
    }
    let rest = file.strip_prefix("design_bloque_")?;
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 || rest.as_bytes().get(digits) != Some(&b'_') {
        return None;
    }
    rest[..digits].parse().ok()
}

fn is_theme_id(id: &str) -> bool {
    id.len() == 3 && id.bytes().all(|byte| byte.is_ascii_digit())
}

fn is_pattern_slug(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

// ── Safe resolution ──────────────────────────────────────────────────────

/// Joins `filename` under `root`, rejecting absolute paths, `..`, separators
/// inside the name, and symlinks that resolve outside the root.
fn resolve_asset(root: &Path, filename: &str) -> Result<PathBuf, ResourceError> {
    let mut components = Path::new(filename).components();
    match (components.next(), components.next()) {
        (Some(Component::Normal(_)), None) => {}
        _ => return Err(ResourceError::InvalidId(filename.to_string())),
    }

    let canonical_root = root
        .canonicalize()
        .map_err(|_| read_failed("resource root"))?;
    let canonical = root
        .join(filename)
        .canonicalize()
        .map_err(|_| read_failed(filename))?;

    if !canonical.starts_with(&canonical_root) {
        return Err(ResourceError::ReadFailed(format!(
            "asset escapes the resource root: {filename}"
        )));
    }
    Ok(canonical)
}

fn read_asset(root: &Path, filename: &str) -> Result<String, ResourceError> {
    let path = resolve_asset(root, filename)?;
    fs::read_to_string(path).map_err(|_| read_failed(filename))
}

fn read_failed(detail: &str) -> ResourceError {
    ResourceError::ReadFailed(format!("could not read {detail}"))
}

// ── Metadata parsing ─────────────────────────────────────────────────────

/// `\d{3}\.css\s+—\s+([^.]+)\.` on the first line, falling back to the id.
fn theme_title(first_line: &str, id: &str) -> String {
    match find_theme_title(first_line)
        .map(str::trim)
        .filter(|title| !title.is_empty())
    {
        Some(title) => title.to_string(),
        None => format!("Estilo {id}"),
    }
}

fn find_theme_title(line: &str) -> Option<&str> {
    let bytes = line.as_bytes();
    let mut index = 0;
    while index + 3 <= bytes.len() {
        if bytes[index..index + 3].iter().all(u8::is_ascii_digit) {
            if let Some(wildcard) = line[index + 3..].chars().next() {
                let after_wildcard = index + 3 + wildcard.len_utf8();
                if line[after_wildcard..].starts_with("css") {
                    let after_css = &line[after_wildcard + 3..];
                    let trimmed = after_css.trim_start();
                    if trimmed.len() < after_css.len() {
                        if let Some(after_dash) = trimmed.strip_prefix('—') {
                            let capture = after_dash.trim_start();
                            if let Some(dot) = capture.find('.') {
                                if dot > 0 {
                                    return Some(&capture[..dot]);
                                }
                            }
                        }
                    }
                }
            }
        }
        index += 1;
    }
    None
}

/// `Contraste[^*\n]+`, trimmed.
fn find_contrast(raw: &str) -> Option<&str> {
    const MARKER: &str = "Contraste";
    let mut search = 0;
    while let Some(relative) = raw[search..].find(MARKER) {
        let start = search + relative;
        let after = start + MARKER.len();
        let mut end = after;
        for (offset, character) in raw[after..].char_indices() {
            if character == '*' || character == '\n' {
                break;
            }
            end = after + offset + character.len_utf8();
        }
        if end > after {
            return Some(raw[start..end].trim());
        }
        search = start + 1;
    }
    None
}

/// `--sys-ink-coverage:\s*(low|medium|high)`, defaulting to `low`.
fn find_ink_coverage(raw: &str) -> InkCoverageMode {
    const MARKER: &str = "--sys-ink-coverage:";
    let mut search = 0;
    while let Some(relative) = raw[search..].find(MARKER) {
        let start = search + relative + MARKER.len();
        let rest = raw[start..].trim_start();
        if rest.starts_with("low") {
            return InkCoverageMode::Low;
        }
        if rest.starts_with("medium") {
            return InkCoverageMode::Medium;
        }
        if rest.starts_with("high") {
            return InkCoverageMode::High;
        }
        search = start;
    }
    InkCoverageMode::Low
}

/// `structural pattern for ([^.]+)\.` case-insensitively.
fn find_style_hint(first_line: &str) -> Option<&str> {
    const NEEDLE: &str = "structural pattern for ";
    let mut search = 0;
    while let Some(relative) = find_ascii_case_insensitive(&first_line[search..], NEEDLE) {
        let start = search + relative + NEEDLE.len();
        let rest = &first_line[start..];
        if let Some(dot) = rest.find('.') {
            if dot > 0 {
                return Some(&rest[..dot]);
            }
        }
        search = start;
    }
    None
}

/// `^\s*\*?\s*` followed by `trim`.
fn strip_line_comment(line: &str) -> &str {
    let trimmed = line.trim_start();
    let without_star = trimmed.strip_prefix('*').unwrap_or(trimmed);
    without_star.trim()
}

/// `prefix.split('-').map(capitalize).join(' ')`.
fn pattern_name(prefix: &str) -> String {
    prefix
        .split('-')
        .map(|word| {
            let mut characters = word.chars();
            match characters.next() {
                Some(first) => first.to_uppercase().collect::<String>() + characters.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

// ── Style snippets ──────────────────────────────────────────────────────

/// `S2-\d{2}` maps to `161 + n`; `\d{3}` is clamped to `1..=184`.
fn resolve_style_number(raw: &str) -> Option<u32> {
    if is_theme_id(raw) {
        return Some(raw.parse::<u32>().ok()?.clamp(1, 184));
    }
    if raw
        .get(..3)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("S2-"))
    {
        let digits = &raw[3..];
        if digits.len() == 2 && digits.bytes().all(|byte| byte.is_ascii_digit()) {
            let offset: u32 = digits.parse().ok()?;
            return Some((161 + offset).min(184));
        }
    }
    None
}

/// `num <= 15 -> 1`, `num <= 180 -> ceil(num / 15)`, otherwise `13`.
fn block_number_for_style(style: u32) -> u32 {
    if style <= 15 {
        1
    } else if style <= 180 {
        style.div_ceil(15)
    } else {
        13
    }
}

struct Heading<'a> {
    end: usize,
    title: &'a str,
}

/// Parses the `## NNN. Title` section of one style into a snippet.
fn parse_style_snippet(
    markdown: &str,
    style_number: &str,
    block: u32,
) -> Option<StyleSnippetResult> {
    let heading = find_heading(markdown, style_number)?;
    let rest = &markdown[heading.end..];
    let section = match find_next_heading(rest) {
        Some(next) => &rest[..next],
        None => rest,
    };

    let title = strip_interactive_suffix(heading.title).trim().to_string();
    let subtitle = find_meta(section, "**Subtítulo:**")
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("Sistema de componentes interactivos en CSS Vanilla puro")
        .to_string();
    let category = find_meta(section, "**Categoría:**")
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("CSS Vanilla · Paged Media")
        .to_string();

    let html_blocks = code_blocks(section, "html");
    let css_blocks = code_blocks(section, "css");

    let (tokens_css, layout_css, component_css) = if block == 1 {
        (String::new(), String::new(), css_blocks.join("\n\n"))
    } else {
        let tokens = css_blocks.first().cloned().unwrap_or_default();
        let layout = css_blocks.get(1).cloned().unwrap_or_default();
        let joined = css_blocks
            .iter()
            .skip(2)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n\n");
        let component = if joined.is_empty() {
            css_blocks.last().cloned().unwrap_or_default()
        } else {
            joined
        };
        (tokens, layout, component)
    };

    Some(StyleSnippetResult {
        style_id: style_number.to_string(),
        title,
        subtitle,
        category,
        tokens_css,
        layout_css,
        component_html: html_blocks.join("\n\n"),
        component_css,
        source_block: format!("Bloque {block}"),
    })
}

/// `^## {style_number}.\s+(.+)$` on one line (the dot is a wildcard).
fn find_heading<'a>(markdown: &'a str, style_number: &str) -> Option<Heading<'a>> {
    let mut start = 0;
    for line in markdown.split('\n') {
        if let Some(after) = line.strip_prefix("## ") {
            if let Some(after_id) = after.strip_prefix(style_number) {
                if let Some(wildcard) = after_id.chars().next() {
                    let after_wildcard = &after_id[wildcard.len_utf8()..];
                    let trimmed = after_wildcard.trim_start();
                    if trimmed.len() < after_wildcard.len() {
                        let title = trimmed.split('\r').next().unwrap_or("");
                        if !title.is_empty() {
                            let end = start
                                + 3
                                + style_number.len()
                                + wildcard.len_utf8()
                                + (after_wildcard.len() - trimmed.len())
                                + title.len();
                            return Some(Heading { end, title });
                        }
                    }
                }
            }
        }
        start += line.len() + 1;
    }
    None
}

/// `\n## \d{3}.\s+`: byte offset of the newline that starts the next heading.
fn find_next_heading(rest: &str) -> Option<usize> {
    let mut search = 0;
    while let Some(relative) = rest[search..].find("\n## ") {
        let start = search + relative;
        let after = &rest[start + 4..];
        let bytes = after.as_bytes();
        if bytes.len() >= 3 && bytes[..3].iter().all(u8::is_ascii_digit) {
            if let Some(wildcard) = after[3..].chars().next() {
                let tail = &after[3 + wildcard.len_utf8()..];
                if tail.len() != tail.trim_start().len() {
                    return Some(start);
                }
            }
        }
        search = start + 1;
    }
    None
}

/// `\*\*Marker:\*\*\s*(.+)` within the section, capturing one line.
fn find_meta<'a>(section: &'a str, marker: &str) -> Option<&'a str> {
    let mut search = 0;
    while let Some(relative) = section[search..].find(marker) {
        let after = search + relative + marker.len();
        let rest = section[after..].trim_start();
        let end = rest.find(['\n', '\r']).unwrap_or(rest.len());
        let captured = &rest[..end];
        if !captured.is_empty() {
            return Some(captured);
        }
        search = after;
    }
    None
}

/// All fenced ```` ```lang ```` blocks of one language, trimmed.
fn code_blocks(section: &str, language: &str) -> Vec<String> {
    let opener = format!("```{language}");
    let mut blocks = Vec::new();
    let mut position = 0;

    while let Some(relative) = section[position..].find(&opener) {
        let open = position + relative;
        let after = open + opener.len();
        let content_start = if section[after..].starts_with("\r\n") {
            after + 2
        } else if section[after..].starts_with('\n') {
            after + 1
        } else {
            position = after;
            continue;
        };
        match section[content_start..].find("```") {
            Some(close) => {
                let end = content_start + close;
                blocks.push(section[content_start..end].trim().to_string());
                position = end + 3;
            }
            None => position = after,
        }
    }

    blocks
}

/// `\s*—\s*Componentes Interactivos$` (case-insensitive) removal.
fn strip_interactive_suffix(title: &str) -> &str {
    const SUFFIX: &str = "componentes interactivos";
    let Some(prefix) = title.len().checked_sub(SUFFIX.len()) else {
        return title;
    };
    let Some(candidate) = title.get(prefix..) else {
        return title;
    };
    if !candidate.eq_ignore_ascii_case(SUFFIX) {
        return title;
    }
    let before = title[..prefix].trim_end();
    match before.strip_suffix('—') {
        Some(stripped) => stripped.trim_end(),
        None => title,
    }
}

/// Case-insensitive search of an ASCII needle.
fn find_ascii_case_insensitive(haystack: &str, needle: &str) -> Option<usize> {
    haystack
        .as_bytes()
        .windows(needle.len())
        .position(|window| window.eq_ignore_ascii_case(needle.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_asset_rejects_unsafe_names() {
        let root = std::env::temp_dir();
        assert!(matches!(
            resolve_asset(&root, "../escape.css"),
            Err(ResourceError::InvalidId(_))
        ));
        assert!(matches!(
            resolve_asset(&root, "nested/file.css"),
            Err(ResourceError::InvalidId(_))
        ));
        assert!(matches!(
            resolve_asset(&root, ".."),
            Err(ResourceError::InvalidId(_))
        ));
    }

    #[cfg(unix)]
    #[test]
    fn resolve_asset_rejects_absolute_unix_paths() {
        let root = std::env::temp_dir();
        assert!(matches!(
            resolve_asset(&root, "/etc/passwd"),
            Err(ResourceError::InvalidId(_))
        ));
    }

    #[cfg(windows)]
    #[test]
    fn resolve_asset_rejects_absolute_windows_paths() {
        let root = std::env::temp_dir();
        assert!(matches!(
            resolve_asset(&root, r"C:\Windows\win.ini"),
            Err(ResourceError::InvalidId(_))
        ));
    }

    #[test]
    fn block_number_mapping_matches_the_browser_server() {
        assert_eq!(block_number_for_style(1), 1);
        assert_eq!(block_number_for_style(15), 1);
        assert_eq!(block_number_for_style(16), 2);
        assert_eq!(block_number_for_style(180), 12);
        assert_eq!(block_number_for_style(181), 13);
        assert_eq!(block_number_for_style(184), 13);
    }

    #[test]
    fn style_number_resolution_clamps_like_the_browser_server() {
        assert_eq!(resolve_style_number("001"), Some(1));
        assert_eq!(resolve_style_number("000"), Some(1));
        assert_eq!(resolve_style_number("184"), Some(184));
        assert_eq!(resolve_style_number("999"), Some(184));
        assert_eq!(resolve_style_number("S2-01"), Some(162));
        assert_eq!(resolve_style_number("s2-23"), Some(184));
        assert_eq!(resolve_style_number("S2-1"), None);
        assert_eq!(resolve_style_number("abc"), None);
        assert_eq!(resolve_style_number(""), None);
    }
}
