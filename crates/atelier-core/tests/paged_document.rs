//! Parity tests for the Paged Media document shell (`src/paged/document.rs`).
//!
//! The byte goldens are produced by `fixtures/system-doc/oracle.mjs`, which
//! evaluates the original TypeScript template literals in Node with the pattern
//! markup stubbed (P1-8a ships the shell only). See the fixture README for
//! provenance and regeneration.

use atelier_core::{
    build_system_doc_html, resolve_theme_id_for_style, sanitize_snippet_html, ColorSchemeMode,
    InkCoverageMode, PaperFormat, SystemDocRenderInput, SystemDocSubMode,
};

const INPUT: &str = include_str!("fixtures/system-doc/input.json");
const PRODUCTS: &str = include_str!("fixtures/atelier-angular/products.json");
const EDITORIAL_GOLDEN: &str = include_str!("fixtures/system-doc/editorial.html");
const INTERACTIVE_GOLDEN: &str = include_str!("fixtures/system-doc/interactive.html");
const PATTERN_GOLDEN: &str = include_str!("fixtures/system-doc/pattern.html");
const SANITIZER_GOLDENS: &str = include_str!("fixtures/system-doc/sanitizer-goldens.json");

/// The fixed input with the first catalog product injected.
fn fixture_input() -> SystemDocRenderInput {
    let mut input: serde_json::Value = serde_json::from_str(INPUT).expect("input.json parses");
    let products: serde_json::Value = serde_json::from_str(PRODUCTS).expect("products.json parses");
    input["product"] = products["INFOPRODUCT_CATALOG"][0].clone();
    serde_json::from_value(input).expect("input.json matches SystemDocRenderInput")
}

fn in_mode(sub_mode: SystemDocSubMode, paper: PaperFormat) -> SystemDocRenderInput {
    let mut input = fixture_input();
    input.sub_mode = sub_mode;
    input.paper = paper;
    input
}

#[test]
fn editorial_mode_matches_the_byte_golden() {
    let html = build_system_doc_html(&in_mode(SystemDocSubMode::EditorialDoc, PaperFormat::A4));
    assert_eq!(html, EDITORIAL_GOLDEN);
}

#[test]
fn interactive_mode_matches_the_byte_golden() {
    let html = build_system_doc_html(&in_mode(
        SystemDocSubMode::InteractiveCss,
        PaperFormat::Letter,
    ));
    assert_eq!(html, INTERACTIVE_GOLDEN);
}

#[test]
fn pattern_mode_matches_the_byte_golden() {
    let html = build_system_doc_html(&in_mode(
        SystemDocSubMode::PatternShowcase,
        PaperFormat::Landscape,
    ));
    assert_eq!(html, PATTERN_GOLDEN);
}

#[test]
fn sanitizer_matches_every_typescript_golden() {
    let cases: Vec<serde_json::Value> =
        serde_json::from_str(SANITIZER_GOLDENS).expect("sanitizer goldens parse");
    assert!(!cases.is_empty());
    for case in cases {
        let input = case["input"].as_str().expect("input is a string");
        let expected = case["expected"].as_str().expect("expected is a string");
        assert_eq!(
            sanitize_snippet_html(input),
            expected,
            "sanitizing {input:?}"
        );
    }
}

#[test]
fn sanitizer_is_idempotent_for_every_golden() {
    let cases: Vec<serde_json::Value> =
        serde_json::from_str(SANITIZER_GOLDENS).expect("sanitizer goldens parse");
    for case in cases {
        let input = case["input"].as_str().expect("input is a string");
        let once = sanitize_snippet_html(input);
        assert_eq!(
            sanitize_snippet_html(&once),
            once,
            "second pass over {input:?}"
        );
    }
}

#[test]
fn sanitizer_removes_scripts_and_event_attributes_from_hostile_markup() {
    let hostile = [
        "<script>alert(1)</script><p>keep</p>",
        "<SCRIPT type=\"text/javascript\">x</SCRIPT><p>keep</p>",
        "<div onclick=\"alert(1)\">x</div>",
        "<div ONCLICK='alert(1)' data-x=\"1\">x</div>",
        "<div onmouseover=alert(1)>x</div>",
        "<img src=x onerror=alert(1)//>",
        "<div\tonkeyup = \"a b\" >x</div>",
        "<div\u{a0}onclick=\"x\">y</div>",
        "<div\u{feff}onclick=\"x\">y</div>",
        "<div title=\" onclick='gone' keep\">x</div>",
    ];
    for markup in hostile {
        let sanitized = sanitize_snippet_html(markup);
        assert!(
            !sanitized.to_ascii_lowercase().contains("<script"),
            "script survived in {sanitized:?}"
        );
        assert!(
            !contains_event_attribute(&sanitized),
            "event attribute survived in {sanitized:?}"
        );
        assert!(
            !sanitized.to_ascii_lowercase().contains("alert"),
            "handler body survived in {sanitized:?}"
        );
    }
}

#[test]
fn article_attributes_follow_the_paper_and_orientation_contract() {
    let cases = [
        (PaperFormat::A4, "data-paper=\"A4\"", false),
        (PaperFormat::Letter, "data-paper=\"Letter\"", false),
        (PaperFormat::Legal, "data-paper=\"Legal\"", false),
        (PaperFormat::A5, "data-paper=\"A5\"", false),
        (PaperFormat::A3, "data-paper=\"A3\"", false),
        (
            PaperFormat::Landscape,
            "data-paper=\"A4\" data-orientation=\"landscape\"",
            true,
        ),
    ];
    for (paper, expected, landscape) in cases {
        let html = build_system_doc_html(&in_mode(SystemDocSubMode::PatternShowcase, paper));
        assert!(
            html.contains(&format!("<article data-component=\"doc\" {expected} ")),
            "article attributes for {paper:?}"
        );
        assert_eq!(
            html.contains("data-orientation="),
            landscape,
            "orientation presence for {paper:?}"
        );
        let label = match paper {
            PaperFormat::A4 => "A4",
            PaperFormat::Letter => "Letter",
            PaperFormat::Legal => "Legal",
            PaperFormat::A5 => "A5",
            PaperFormat::A3 => "A3",
            PaperFormat::Landscape => "landscape",
        };
        assert!(
            html.contains(&format!(
                "data-footer-note=\"Atelier Digital · Tema 133 · Formato {label}\""
            )),
            "footer note for {paper:?}"
        );
    }
}

#[test]
fn theme_id_is_the_mapped_style_theme() {
    let mut input = in_mode(SystemDocSubMode::EditorialDoc, PaperFormat::A4);
    // Styles 134..136 share theme 133.
    input.theme_id = resolve_theme_id_for_style("134");
    input.bundle.theme_id = input.theme_id.clone();
    let html = build_system_doc_html(&input);
    assert_eq!(input.theme_id, "133");
    assert!(html.contains("<html lang=\"es\" data-theme=\"133\""));
    assert!(html.contains("data-part=\"folio\">TEMA 133 · A4</span>"));
    assert!(html.contains("PAGED MEDIA · 133"));
}

#[test]
fn shell_keeps_the_font_stack_scheme_ink_and_print_override() {
    let mut input = in_mode(SystemDocSubMode::PatternShowcase, PaperFormat::A4);
    input.scheme = ColorSchemeMode::Light;
    input.ink_coverage = InkCoverageMode::High;
    let html = build_system_doc_html(&input);

    assert!(html.starts_with("<!DOCTYPE html>\n<html lang=\"es\""));
    assert!(html.ends_with("</html>"));
    assert!(html.contains("data-scheme=\"light\" data-ink-coverage=\"high\">"));
    assert_eq!(html.matches("family=").count(), 9, "nine font families");
    assert!(html.contains(
        "@media print {\n  body { padding: 0; background: none; }\n}\n.atelier-snippet-stage {"
    ));
}

#[test]
fn snippet_css_is_included_only_when_a_snippet_exists() {
    let with_snippet =
        build_system_doc_html(&in_mode(SystemDocSubMode::EditorialDoc, PaperFormat::A4));
    let tokens = with_snippet
        .find(".atelier-tokens { --demo: 1; }")
        .expect("tokens css present");
    let layout = with_snippet
        .find(".atelier-layout { display: block; }")
        .expect("layout css present");
    let component = with_snippet
        .find(".demo { color: var(--sys-accent); }")
        .expect("component css present");
    assert!(tokens < layout && layout < component);

    let mut input = in_mode(SystemDocSubMode::EditorialDoc, PaperFormat::A4);
    input.snippet = None;
    let html = build_system_doc_html(&input);
    assert!(!html.contains(".atelier-tokens"));
    assert!(!html.contains("id=\"sec-04\""));
    // The sandbox stage CSS belongs to the shell and stays.
    assert!(html.contains(".atelier-snippet-stage {"));
}

#[test]
fn editorial_sections_keep_their_landmarks() {
    let html = EDITORIAL_GOLDEN;

    // Table of contents entries with real leaders and page numbers.
    assert!(html.contains("<a href=\"#sec-01\" data-part=\"entry\" data-level=\"1\">"));
    assert!(html.contains("<span data-part=\"leader\"></span>"));
    assert!(html.contains("<span data-part=\"page\">02</span>"));

    // KPI deltas: 14 + index * 9.
    assert!(html.contains("+14% verificado"));
    assert!(html.contains("+23% verificado"));
    assert!(html.contains("+32% verificado"));

    // WCAG callout.
    assert!(html.contains("Sistema Auditado WCAG AA y Paged Media"));
    assert!(html.contains("<code>light-dark()</code>"));

    // Invoice unit and totals: 1997 / 4 rounds to 499.
    assert!(html.contains("<td data-part=\"unit\">€499</td>"));
    assert!(html.contains("<dd>€1997.00</dd>"));
    assert!(html.contains("<dd data-part=\"grand\">€1997.00</dd>"));

    // Print checkbox, signature, and footer.
    assert!(html.contains(
        "<label data-component=\"checkbox-print\">\n          <input type=\"checkbox\" checked />"
    ));
    assert!(html.contains(
        "<div data-part=\"label\">Firma Autorizada · Meridian &amp; Partners &lt;Lab&gt;</div>"
    ));
    assert!(html.contains("<span data-part=\"folio\">ATELIER DIGITAL · PÁG. 01</span>"));

    // Sanitized snippet: the stage keeps legitimate content, drops handlers.
    assert!(html.contains("<span>Hola &amp; adiós</span>"));
    assert!(!html.contains("onclick"));
    assert!(!html.contains("<script"));
}

/// Simplified ASCII detector for `\son[a-z]+\s*=` in already-sanitized output.
fn contains_event_attribute(html: &str) -> bool {
    let chars: Vec<char> = html.chars().collect();
    (0..chars.len()).any(|index| {
        let whitespace = chars[index].is_whitespace() || chars[index] == '\u{feff}';
        if !whitespace {
            return false;
        }
        let is_on = chars
            .get(index + 1)
            .is_some_and(|ch| ch.eq_ignore_ascii_case(&'o'))
            && chars
                .get(index + 2)
                .is_some_and(|ch| ch.eq_ignore_ascii_case(&'n'));
        if !is_on {
            return false;
        }
        let mut cursor = index + 3;
        let mut letters = 0;
        while chars.get(cursor).is_some_and(|ch| ch.is_ascii_alphabetic()) {
            cursor += 1;
            letters += 1;
        }
        if letters == 0 {
            return false;
        }
        while chars.get(cursor).is_some_and(|ch| ch.is_whitespace()) {
            cursor += 1;
        }
        chars.get(cursor) == Some(&'=')
    })
}
