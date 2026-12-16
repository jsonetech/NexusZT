//! Style-to-resource mapping for the Paged Media system.
//!
//! Ports `DesignSystemResources.resolveThemeIdForStyle` and
//! `DesignSystemResources.resolvePatternForStyle`. Both are pure lookups: the
//! Angular service only wraps them in signals and caches.

/// Resolves the system theme identifier of a visual style.
///
/// Rules, in order:
///
/// - A three-digit ASCII id is numeric: `134`, `135`, and `136` map to `133`
///   because they share its theme, and every other three-digit id maps to
///   itself (leading zeros preserved).
/// - `S2-nn` (case-insensitive `s`, two digits) maps to `min(184, 161 + nn)`
///   zero-padded to three digits, so `S2-01` is `162` and `S2-23` is `184`.
/// - Anything else maps to `001`.
pub fn resolve_theme_id_for_style(style_id: &str) -> String {
    if is_three_digits(style_id) {
        let number: u32 = style_id
            .parse()
            .expect("three ASCII digits always parse as u32");
        if number == 134 || number == 135 || number == 136 {
            return "133".to_string();
        }
        return style_id.to_string();
    }

    if let Some(suffix) = s2_suffix(style_id) {
        let mapped = (161 + suffix).min(184);
        return format!("{mapped:03}");
    }

    "001".to_string()
}

/// Resolves the structural pattern identifier of a visual style.
///
/// Ports the literal map of `resolvePatternForStyle`; unknown ids fall back to
/// `split`, including the default of the Angular service.
pub fn resolve_pattern_for_style(style_id: &str) -> &'static str {
    match style_id {
        "003" => "split",
        "021" => "isometric",
        "047" => "mondrian",
        "056" => "print-marks",
        "057" => "comic-panels",
        "066" => "golden-grid",
        "067" => "isometric",
        "085" => "spectrum-band",
        "086" => "metaballs",
        "090" => "celestial-chart",
        "096" => "detector-radial",
        "102" => "gear-train",
        "109" => "chessboard",
        "119" => "synchrotron-ring",
        "120" => "circos",
        "121" => "cosmic-web",
        "123" => "mycelial",
        "127" => "gear-train",
        "131" => "talmudic",
        "132" => "vertical-cjk",
        "133" => "radial-yantra",
        "137" => "tokamak",
        "138" => "seismic",
        "141" => "supernova",
        "144" => "nurbs",
        "148" => "ops-map",
        "149" => "celestial-chart",
        "150" => "syntax-tree",
        "151" => "peirce",
        "153" => "ticker-tape",
        "154" => "diamond-facets",
        "156" => "couture-pattern",
        "160" => "telemetry",
        "161" => "memory-theatre",
        "169" => "talmudic",
        "170" => "tokamak",
        "171" => "seismic",
        "172" => "supernova",
        "173" => "genome-tracks",
        "175" => "nurbs",
        "179" => "talmudic",
        "184" => "radial-yantra",
        "S2-08" => "talmudic",
        "S2-09" => "tokamak",
        "S2-10" => "seismic",
        "S2-11" => "supernova",
        "S2-14" => "nurbs",
        "S2-18" => "talmudic",
        "S2-19" => "vertical-cjk",
        "S2-23" => "radial-yantra",
        _ => "split",
    }
}

/// Whether `value` is exactly three ASCII digits (`/^\d{3}$/`).
fn is_three_digits(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 3 && bytes.iter().all(u8::is_ascii_digit)
}

/// Numeric suffix of an `S2-nn` id (`/^S2-(\d{2})$/i`), if it matches.
fn s2_suffix(value: &str) -> Option<u32> {
    let bytes = value.as_bytes();
    if bytes.len() != 5
        || !bytes[0].eq_ignore_ascii_case(&b'S')
        || bytes[1] != b'2'
        || bytes[2] != b'-'
        || !bytes[3].is_ascii_digit()
        || !bytes[4].is_ascii_digit()
    {
        return None;
    }
    Some(u32::from(bytes[3] - b'0') * 10 + u32::from(bytes[4] - b'0'))
}
