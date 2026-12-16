//! Parity tests for the Paged Media pattern markup (`src/paged/pattern.rs`).
//!
//! The byte goldens are produced by `fixtures/system-doc/oracle.mjs`, which
//! evaluates the original TypeScript templates in Node with the fixed input
//! fixture. See the fixture README for provenance and regeneration.

use atelier_core::{build_pattern_markup, SystemDocRenderInput};

const INPUT: &str = include_str!("fixtures/system-doc/input.json");
const PRODUCTS: &str = include_str!("fixtures/atelier-angular/products.json");

const SPLIT: &str = include_str!("fixtures/system-doc/pattern-split.html");
const MONDRIAN: &str = include_str!("fixtures/system-doc/pattern-mondrian.html");
const GOLDEN_GRID: &str = include_str!("fixtures/system-doc/pattern-golden-grid.html");
const ISOMETRIC: &str = include_str!("fixtures/system-doc/pattern-isometric.html");
const COMIC_PANELS: &str = include_str!("fixtures/system-doc/pattern-comic-panels.html");
const PRINT_MARKS: &str = include_str!("fixtures/system-doc/pattern-print-marks.html");
const TALMUDIC: &str = include_str!("fixtures/system-doc/pattern-talmudic.html");
const TELEMETRY: &str = include_str!("fixtures/system-doc/pattern-telemetry.html");
const TOKAMAK: &str = include_str!("fixtures/system-doc/pattern-tokamak.html");
const CHESSBOARD: &str = include_str!("fixtures/system-doc/pattern-chessboard.html");
const TICKER_TAPE: &str = include_str!("fixtures/system-doc/pattern-ticker-tape.html");
const VERTICAL_CJK: &str = include_str!("fixtures/system-doc/pattern-vertical-cjk.html");
const SPECTRUM_BAND: &str = include_str!("fixtures/system-doc/pattern-spectrum-band.html");
const METABALLS: &str = include_str!("fixtures/system-doc/pattern-metaballs.html");
const PEIRCE: &str = include_str!("fixtures/system-doc/pattern-peirce.html");
const RADIAL_YANTRA: &str = include_str!("fixtures/system-doc/pattern-radial-yantra.html");
const GENERIC: &str = include_str!("fixtures/system-doc/pattern-generic.html");

/// The fixed input with the first catalog product injected.
fn fixture_input() -> SystemDocRenderInput {
    let mut input: serde_json::Value = serde_json::from_str(INPUT).expect("input.json parses");
    let products: serde_json::Value = serde_json::from_str(PRODUCTS).expect("products.json parses");
    input["product"] = products["INFOPRODUCT_CATALOG"][0].clone();
    serde_json::from_value(input).expect("input.json matches SystemDocRenderInput")
}

#[test]
fn every_named_pattern_matches_its_byte_golden() {
    let input = fixture_input();
    let cases = [
        ("split", SPLIT),
        ("mondrian", MONDRIAN),
        ("golden-grid", GOLDEN_GRID),
        ("isometric", ISOMETRIC),
        ("comic-panels", COMIC_PANELS),
        ("print-marks", PRINT_MARKS),
        ("talmudic", TALMUDIC),
        ("telemetry", TELEMETRY),
        ("tokamak", TOKAMAK),
        ("chessboard", CHESSBOARD),
        ("ticker-tape", TICKER_TAPE),
        ("vertical-cjk", VERTICAL_CJK),
        ("spectrum-band", SPECTRUM_BAND),
        ("metaballs", METABALLS),
        ("peirce", PEIRCE),
        ("radial-yantra", RADIAL_YANTRA),
    ];
    for (pattern_id, expected) in cases {
        assert_eq!(
            build_pattern_markup(pattern_id, &input),
            expected,
            "pattern {pattern_id}"
        );
    }
}

#[test]
fn unknown_pattern_falls_back_to_the_generic_diagram() {
    let input = fixture_input();
    assert_eq!(
        build_pattern_markup("constellation-generic", &input),
        GENERIC
    );
}

#[test]
fn talmudic_keeps_the_author_raw_and_escapes_locals_once() {
    let mut input = fixture_input();
    input.author = "<img src=x onerror=\"alert('author')\">".to_string();
    input.brand_name = "A & B <C>".to_string();

    let markup = build_pattern_markup("talmudic", &input);

    assert!(
        markup.contains(&format!("Edición Crítica · {}", input.author)),
        "author must stay raw: {markup}"
    );
    assert!(
        markup.contains("Texto Principal · A &amp; B &lt;C&gt;"),
        "brand must be escaped once: {markup}"
    );
    assert!(
        !markup.contains("A &amp;amp; B"),
        "brand must not be escaped twice: {markup}"
    );
    assert!(
        !markup.contains("&lt;img src=x"),
        "author must not be escaped: {markup}"
    );
}

#[test]
fn print_marks_keeps_the_theme_id_raw_and_escapes_locals_once() {
    let mut input = fixture_input();
    input.theme_id = "\"><script>alert('theme')</script>".to_string();
    input.brand_name = "A & B".to_string();

    let markup = build_pattern_markup("print-marks", &input);

    assert!(
        markup.contains(&format!("REGISTRO {} · A &amp; B", input.theme_id)),
        "theme id must stay raw: {markup}"
    );
    assert!(
        !markup.contains("&lt;script>alert"),
        "theme id must not be escaped: {markup}"
    );
    assert!(
        !markup.contains("A &amp;amp; B"),
        "brand must not be escaped twice: {markup}"
    );
}

#[test]
fn vertical_cjk_seal_slices_utf16_code_units() {
    let mut input = fixture_input();

    // U+1D538 is a surrogate pair: the two UTF-16 code units fit exactly.
    input.brand_name = "𝔸BC".to_string();
    let markup = build_pattern_markup("vertical-cjk", &input);
    assert!(
        markup.contains("<span data-part=\"seal\">𝔸</span>"),
        "a full surrogate pair must survive the slice: {markup}"
    );

    // The boundary falls inside the pair: the dangling surrogate is dropped
    // because a lone surrogate has no UTF-8 encoding.
    input.brand_name = "A𝔸".to_string();
    let markup = build_pattern_markup("vertical-cjk", &input);
    assert!(
        markup.contains("<span data-part=\"seal\">A</span>"),
        "a split surrogate pair must drop the dangling half: {markup}"
    );
}
