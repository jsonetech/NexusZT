//! Integration tests of the filesystem resource catalog.
//!
//! Each test builds a throwaway `aistudio` tree under a unique temporary
//! directory and removes it on drop. Standard library only.

#![cfg(feature = "server")]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use atelier_adapters::FilesystemResourceCatalog;
use atelier_core::model::InkCoverageMode;
use atelier_core::ports::{ResourceCatalogPort, ResourceError};

const CORE_ENTRY: &str = ":root{--core:entry}";
const RESET: &str = "*{margin:0}";
const PROPERTIES: &str = ":root{--core:props}";

const THEME_001: &str =
    "001.css \u{2014} Minimal Editorial.\nContraste WCAG AA verificado\n--sys-ink-coverage: medium";
const THEME_087: &str = "087.css\n--sys-ink-coverage: high";

const PATTERN_SPLIT: &str =
    "/* Structural pattern for Split Layout. */\n/* comment */\n* Balanced two-column composition.";
const PATTERN_PRINT: &str =
    "/* Structural pattern for Print Marks. */\n\n* Crop marks and registration.";

const BLOCK_ONE: &str = r#"# Bloque 1

## 001. Editorial Base

**Subtítulo:** Base editorial
**Categoría:** Editorial

```html
<section class="hero">Hero</section>
```

```css
:root { --tokens: 1; }
```

```css
.layout { display: grid; }
```

```css
.component { color: red; }
```

## 002. Second Style

**Subtítulo:** Segunda
**Categoría:** Editorial

```html
<article>Second</article>
```

```css
.second { color: blue; }
```
"#;

const BLOCK_SIX: &str = r#"# Bloque 6

## 076. Block Six Style

**Subtítulo:** Sexto
**Categoría:** Sistema

```html
<div class="six">Six</div>
```

```css
.tokens-six { --x: 1; }
```

```css
.layout-six { display: flex; }
```

```css
.component-six { color: green; }
```

```css
.extra-six { border: 0; }
```
"#;

// ── Temporary tree ────────────────────────────────────────────────────────

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempTree {
    root: PathBuf,
}

impl TempTree {
    fn new(label: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "atelier-adapters-{label}-{}-{nanos}-{counter}",
            std::process::id()
        ));
        fs::create_dir_all(&root).unwrap();
        Self { root }
    }
}

impl Drop for TempTree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

// ── Fixture ──────────────────────────────────────────────────────────────

fn write(path: &Path, contents: &str) {
    fs::write(path, contents).unwrap();
}

/// Builds the `aistudio` tree and returns its path.
fn fixture(tree: &TempTree) -> PathBuf {
    let assets = tree.root.join("aistudio");
    fs::create_dir_all(&assets).unwrap();

    write(&assets.join("core.entry_0a1b2c.css"), CORE_ENTRY);
    write(&assets.join("reset_0a1b2c.css"), RESET);
    write(&assets.join("properties_0a1b2c.css"), PROPERTIES);
    write(&assets.join("split_0a1b2c.css"), PATTERN_SPLIT);
    write(&assets.join("print-marks_ffeedd.css"), PATTERN_PRINT);
    write(&assets.join("001_aa11bb.css"), THEME_001);
    write(&assets.join("087_bb22cc.css"), THEME_087);
    write(&assets.join("design_bloque_1_abc.md"), BLOCK_ONE);
    write(&assets.join("design_bloque_6_def.md"), BLOCK_SIX);
    // Ignored noise: not CSS and not a design block.
    write(&assets.join("notes.txt"), "ignore me");

    assets
}

fn catalog(label: &str) -> (TempTree, FilesystemResourceCatalog) {
    let tree = TempTree::new(label);
    let assets = fixture(&tree);
    let catalog = FilesystemResourceCatalog::new(&assets);
    (tree, catalog)
}

// ── Catalog ─────────────────────────────────────────────────────────────

#[test]
fn catalog_lists_themes_patterns_and_core_layers() {
    let (_tree, catalog) = catalog("catalog");

    let payload = catalog.catalog().unwrap();

    let theme_ids: Vec<&str> = payload
        .themes
        .iter()
        .map(|theme| theme.id.as_str())
        .collect();
    assert_eq!(theme_ids, ["001", "087"]);
    assert_eq!(payload.themes[0].title, "Minimal Editorial");
    assert_eq!(
        payload.themes[0].contrast_note,
        "Contraste WCAG AA verificado"
    );
    assert_eq!(payload.themes[0].ink_coverage, InkCoverageMode::Medium);
    assert_eq!(payload.themes[1].title, "Estilo 087");
    assert_eq!(payload.themes[1].contrast_note, "WCAG AA Auditado");
    assert_eq!(payload.themes[1].ink_coverage, InkCoverageMode::High);

    let pattern_ids: Vec<&str> = payload
        .patterns
        .iter()
        .map(|pattern| pattern.id.as_str())
        .collect();
    assert_eq!(pattern_ids, ["print-marks", "split"]);
    let split = payload
        .patterns
        .iter()
        .find(|pattern| pattern.id == "split")
        .unwrap();
    assert_eq!(split.name, "Split");
    assert_eq!(split.style_hint, "Split Layout");
    assert_eq!(split.description, "Balanced two-column composition.");
    let print = payload
        .patterns
        .iter()
        .find(|pattern| pattern.id == "print-marks")
        .unwrap();
    assert_eq!(print.name, "Print Marks");
    assert_eq!(print.description, "Crop marks and registration.");

    assert_eq!(payload.core_layers, ["core.entry", "reset", "properties"]);
}

#[test]
fn missing_root_yields_an_empty_catalog() {
    let tree = TempTree::new("empty");
    let catalog = FilesystemResourceCatalog::new(tree.root.join("absent"));

    let payload = catalog.catalog().unwrap();
    assert!(payload.themes.is_empty());
    assert!(payload.patterns.is_empty());
    assert!(payload.core_layers.is_empty());
}

#[test]
fn index_is_shared_across_threads() {
    let tree = TempTree::new("threads");
    let assets = fixture(&tree);
    let catalog = Arc::new(FilesystemResourceCatalog::new(assets));

    let handles: Vec<_> = (0..4)
        .map(|_| {
            let catalog = Arc::clone(&catalog);
            std::thread::spawn(move || catalog.catalog().unwrap().themes.len())
        })
        .collect();

    for handle in handles {
        assert_eq!(handle.join().unwrap(), 2);
    }
}

// ── Bundle ──────────────────────────────────────────────────────────────

#[test]
fn bundle_resolves_theme_pattern_and_core() {
    let (_tree, catalog) = catalog("bundle");

    let bundle = catalog.bundle("001", "split", true).unwrap();
    assert_eq!(bundle.theme_id, "001");
    assert_eq!(bundle.theme_title, "Minimal Editorial");
    assert_eq!(bundle.theme_css, THEME_001);
    assert_eq!(bundle.pattern_id, "split");
    assert_eq!(bundle.pattern_title, "Split");
    assert_eq!(bundle.pattern_css, PATTERN_SPLIT);
    assert_eq!(
        bundle.core_css,
        format!("{CORE_ENTRY}\n\n{RESET}\n\n{PROPERTIES}")
    );

    let without_core = catalog.bundle("001", "split", false).unwrap();
    assert!(without_core.core_css.is_empty());
}

#[test]
fn bundle_falls_back_to_defaults_for_unknown_ids() {
    let (_tree, catalog) = catalog("bundle-fallback");

    let bundle = catalog.bundle("999", "does-not-exist", true).unwrap();
    assert_eq!(bundle.theme_id, "001");
    assert_eq!(bundle.pattern_id, "split");

    // Traversal-shaped identifiers never reach the filesystem: they fail the
    // id grammar and are replaced by the defaults.
    let traversal = catalog.bundle("../001", "..\\split", true).unwrap();
    assert_eq!(traversal.theme_id, "001");
    assert_eq!(traversal.pattern_id, "split");

    let empty = catalog.bundle("", "", true).unwrap();
    assert_eq!(empty.theme_id, "001");
    assert_eq!(empty.pattern_id, "split");
}

// ── Snippet ─────────────────────────────────────────────────────────────

#[test]
fn snippet_parses_block_one_style() {
    let (_tree, catalog) = catalog("snippet-one");

    let snippet = catalog.snippet("001").unwrap();
    assert_eq!(snippet.style_id, "001");
    assert_eq!(snippet.title, "Editorial Base");
    assert_eq!(snippet.subtitle, "Base editorial");
    assert_eq!(snippet.category, "Editorial");
    assert!(snippet.tokens_css.is_empty());
    assert!(snippet.layout_css.is_empty());
    assert_eq!(
        snippet.component_html,
        r#"<section class="hero">Hero</section>"#
    );
    assert_eq!(
        snippet.component_css,
        ":root { --tokens: 1; }\n\n.layout { display: grid; }\n\n.component { color: red; }"
    );
    assert_eq!(snippet.source_block, "Bloque 1");

    // The adapter trims identifiers, like the original route.
    assert_eq!(catalog.snippet(" 001 ").unwrap().style_id, "001");
}

#[test]
fn snippet_parses_later_block_css_roles() {
    let (_tree, catalog) = catalog("snippet-six");

    let snippet = catalog.snippet("076").unwrap();
    assert_eq!(snippet.style_id, "076");
    assert_eq!(snippet.title, "Block Six Style");
    assert_eq!(snippet.tokens_css, ".tokens-six { --x: 1; }");
    assert_eq!(snippet.layout_css, ".layout-six { display: flex; }");
    assert_eq!(
        snippet.component_css,
        ".component-six { color: green; }\n\n.extra-six { border: 0; }"
    );
    assert_eq!(snippet.source_block, "Bloque 6");
}

#[test]
fn snippet_rejects_invalid_ids() {
    let (_tree, catalog) = catalog("snippet-invalid");

    for id in ["", "abc", "S2-1", "../../etc/passwd", "001; rm -rf", "12"] {
        assert!(
            matches!(catalog.snippet(id), Err(ResourceError::InvalidId(_))),
            "id {id:?} should be rejected"
        );
    }
}

#[test]
fn snippet_reports_missing_blocks_and_specs() {
    let (_tree, catalog) = catalog("snippet-missing");

    // S2-01 -> style 162 -> block 11, absent from the fixture tree.
    assert!(matches!(
        catalog.snippet("S2-01"),
        Err(ResourceError::NotFound(_))
    ));
    // 016 -> block 2, absent from the fixture tree.
    assert!(matches!(
        catalog.snippet("016"),
        Err(ResourceError::NotFound(_))
    ));
    // 003 lives in block 1, which exists, but has no Markdown section.
    assert!(matches!(
        catalog.snippet("003"),
        Err(ResourceError::NotFound(_))
    ));
}

// ── Traversal ──────────────────────────────────────────────────────────

#[cfg(unix)]
fn try_symlink_file(target: &Path, link: &Path) -> bool {
    std::os::unix::fs::symlink(target, link).is_ok()
}

#[cfg(windows)]
fn try_symlink_file(target: &Path, link: &Path) -> bool {
    std::os::windows::fs::symlink_file(target, link).is_ok()
}

#[cfg(not(any(unix, windows)))]
fn try_symlink_file(_target: &Path, _link: &Path) -> bool {
    false
}

#[test]
fn rejects_symlinked_assets_that_escape_the_root() {
    let tree = TempTree::new("symlink");
    let assets = tree.root.join("aistudio");
    fs::create_dir_all(&assets).unwrap();

    let outside = tree.root.join("outside.css");
    write(&outside, "secret");

    let link = assets.join("001_aa11.css");
    if !try_symlink_file(&outside, &link) {
        // The platform (or its security policy) does not allow symlinks.
        return;
    }

    let catalog = FilesystemResourceCatalog::new(&assets);
    assert!(matches!(
        catalog.catalog(),
        Err(ResourceError::ReadFailed(_))
    ));
    assert!(matches!(
        catalog.bundle("001", "split", true),
        Err(ResourceError::ReadFailed(_))
    ));
}
