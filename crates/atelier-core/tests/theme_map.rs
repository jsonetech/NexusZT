//! Exhaustive and spot-check parity tests for the style-to-resource mapping.

use atelier_core::{resolve_pattern_for_style, resolve_theme_id_for_style};

#[test]
fn theme_id_is_exhaustively_checked_for_numeric_styles() {
    for number in 0..=184u32 {
        let style_id = format!("{number:03}");
        let expected = if matches!(number, 134..=136) {
            "133".to_string()
        } else {
            style_id.clone()
        };
        assert_eq!(
            resolve_theme_id_for_style(&style_id),
            expected,
            "theme id for style {style_id}"
        );
    }
}

#[test]
fn theme_id_maps_s2_styles_with_a_cap_at_184() {
    for suffix in 1..=25u32 {
        let style_id = format!("S2-{suffix:02}");
        let expected = format!("{:03}", (161 + suffix).min(184));
        assert_eq!(
            resolve_theme_id_for_style(&style_id),
            expected,
            "theme id for style {style_id}"
        );
    }
}

#[test]
fn theme_id_s2_match_is_case_insensitive_on_the_prefix() {
    assert_eq!(resolve_theme_id_for_style("s2-01"), "162");
    assert_eq!(resolve_theme_id_for_style("S2-01"), "162");
    assert_eq!(resolve_theme_id_for_style("s2-23"), "184");
}

#[test]
fn theme_id_falls_back_to_001_for_invalid_styles() {
    for style_id in [
        "", "1", "12", "1234", "abc", "S2-1", "S2-008", "S3-08", "s2-8", "-1", " 001", "001 ",
        "٠٠١",
    ] {
        assert_eq!(
            resolve_theme_id_for_style(style_id),
            "001",
            "invalid style {style_id:?}"
        );
    }
}

#[test]
fn pattern_map_spot_checks() {
    let cases = [
        ("003", "split"),
        ("021", "isometric"),
        ("047", "mondrian"),
        ("056", "print-marks"),
        ("057", "comic-panels"),
        ("066", "golden-grid"),
        ("067", "isometric"),
        ("085", "spectrum-band"),
        ("086", "metaballs"),
        ("090", "celestial-chart"),
        ("096", "detector-radial"),
        ("102", "gear-train"),
        ("109", "chessboard"),
        ("119", "synchrotron-ring"),
        ("120", "circos"),
        ("121", "cosmic-web"),
        ("123", "mycelial"),
        ("127", "gear-train"),
        ("131", "talmudic"),
        ("132", "vertical-cjk"),
        ("133", "radial-yantra"),
        ("137", "tokamak"),
        ("138", "seismic"),
        ("141", "supernova"),
        ("144", "nurbs"),
        ("148", "ops-map"),
        ("149", "celestial-chart"),
        ("150", "syntax-tree"),
        ("151", "peirce"),
        ("153", "ticker-tape"),
        ("154", "diamond-facets"),
        ("156", "couture-pattern"),
        ("160", "telemetry"),
        ("161", "memory-theatre"),
        ("169", "talmudic"),
        ("170", "tokamak"),
        ("171", "seismic"),
        ("172", "supernova"),
        ("173", "genome-tracks"),
        ("175", "nurbs"),
        ("179", "talmudic"),
        ("184", "radial-yantra"),
        ("S2-08", "talmudic"),
        ("S2-09", "tokamak"),
        ("S2-10", "seismic"),
        ("S2-11", "supernova"),
        ("S2-14", "nurbs"),
        ("S2-18", "talmudic"),
        ("S2-19", "vertical-cjk"),
        ("S2-23", "radial-yantra"),
    ];
    for (style_id, pattern) in cases {
        assert_eq!(resolve_pattern_for_style(style_id), pattern, "{style_id}");
    }
}

#[test]
fn pattern_map_defaults_to_split() {
    for style_id in ["001", "002", "050", "S2-01", "s2-08", "", "nope"] {
        assert_eq!(resolve_pattern_for_style(style_id), "split", "{style_id}");
    }
}
