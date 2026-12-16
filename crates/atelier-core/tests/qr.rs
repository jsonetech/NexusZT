//! Tests for the QR encoder and SVG exporter.
//!
//! The SVG goldens were produced by executing the dependency-free QR
//! functions of `growth-service.ts` verbatim in Node 26 during implementation.
//! The committed suite does not run that oracle (`tmp/Atelier-Digital` has no
//! `node_modules`), so ongoing runtime-oracle confirmation stays pending.

use atelier_core::*;

const EMPTY_GOLDEN: &str = include_str!("fixtures/qr/empty.golden.svg");
const V4_GOLDEN: &str = include_str!("fixtures/qr/76.golden.svg");
const V6_77_GOLDEN: &str = include_str!("fixtures/qr/77.golden.svg");
const V6_GOLDEN: &str = include_str!("fixtures/qr/134.golden.svg");

fn repeated(text: &str, count: usize) -> String {
    text.repeat(count)
}

/// Divides a codeword polynomial by the generator, returning the remainder.
fn polynomial_remainder(codewords: &[u8], ec_len: usize) -> Vec<u8> {
    let generator = rs_generator(ec_len);
    let mut work = codewords.to_vec();
    let data_len = work.len() - ec_len;
    for index in 0..data_len {
        let coefficient = work[index];
        if coefficient != 0 {
            for (offset, &term) in generator.iter().enumerate() {
                work[index + offset] ^= gf_mul(term, coefficient);
            }
        }
    }
    work[data_len..].to_vec()
}

/// Asserts the 7x7 finder pattern and its light separator ring.
fn assert_finder(matrix: &[Vec<bool>], top: usize, left: usize) {
    let size = matrix.len();
    for row in 0..7 {
        for col in 0..7 {
            let expected = row == 0
                || row == 6
                || col == 0
                || col == 6
                || ((2..=4).contains(&row) && (2..=4).contains(&col));
            assert_eq!(
                matrix[top + row][left + col],
                expected,
                "finder at ({top},{left}) module ({row},{col})"
            );
        }
    }
    let row_end = (top + 7).min(size - 1);
    let col_end = (left + 7).min(size - 1);
    for (row, line) in matrix
        .iter()
        .enumerate()
        .take(row_end + 1)
        .skip(top.saturating_sub(1))
    {
        for (col, &dark) in line
            .iter()
            .enumerate()
            .take(col_end + 1)
            .skip(left.saturating_sub(1))
        {
            let inside = (top..top + 7).contains(&row) && (left..left + 7).contains(&col);
            if !inside {
                assert!(!dark, "separator at ({row},{col}) of finder ({top},{left})");
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Reed-Solomon over GF(256)
// ---------------------------------------------------------------------------

#[test]
fn rs_generator_has_ec_len_plus_one_coefficients() {
    for ec_len in [0, 1, 10, 13, 18, 20] {
        let generator = rs_generator(ec_len);
        assert_eq!(generator.len(), ec_len + 1, "degree for ec_len {ec_len}");
        assert_eq!(generator[0], 1, "leading coefficient for ec_len {ec_len}");
    }
}

#[test]
fn rs_known_vector_matches_the_qr_tutorial() {
    // "HELLO WORLD" version 1-Q data codewords and their published EC block.
    let data = [32u8, 91, 11, 120, 209, 114, 220, 77, 67, 64, 236, 17, 236];
    let expected = [168u8, 72, 22, 82, 217, 54, 156, 0, 46, 15, 180, 122, 16];
    assert_eq!(rs_compute_ec(&data, 13), expected);
}

#[test]
fn rs_zero_data_yields_zero_ec() {
    assert_eq!(rs_compute_ec(&[0u8; 16], 10), vec![0u8; 10]);
    assert_eq!(rs_compute_ec(&[], 5), vec![0u8; 5]);
}

#[test]
fn rs_appended_ec_has_zero_remainder() {
    for (data, ec_len) in [
        (
            vec![32u8, 91, 11, 120, 209, 114, 220, 77, 67, 64, 236, 17, 236],
            13,
        ),
        (
            (0..80)
                .map(|index| (index * 37 + 11) as u8)
                .collect::<Vec<_>>(),
            20,
        ),
        (
            (0..68)
                .map(|index| (index * 53 + 7) as u8)
                .collect::<Vec<_>>(),
            18,
        ),
    ] {
        let ec = rs_compute_ec(&data, ec_len);
        let mut codeword = data;
        codeword.extend_from_slice(&ec);
        assert_eq!(
            polynomial_remainder(&codeword, ec_len),
            vec![0u8; ec_len],
            "nonzero remainder for ec_len {ec_len}"
        );
    }
}

// ---------------------------------------------------------------------------
// Version selection, truncation, and UTF-8 byte length
// ---------------------------------------------------------------------------

#[test]
fn boundary_lengths_select_the_version() {
    for (length, size) in [(0, 33), (76, 33), (77, 41), (78, 41), (134, 41), (135, 41)] {
        assert_eq!(
            encode_qr_matrix(&repeated("A", length)).len(),
            size,
            "{length} bytes"
        );
    }
    assert_eq!(get_qr_matrix("").total, 37);
    assert_eq!(get_qr_matrix(&repeated("A", 134)).total, 45);
}

#[test]
fn payloads_above_capacity_minus_two_are_silently_truncated() {
    // 135 bytes are cut to the 134-byte capacity-2 payload.
    assert_eq!(
        encode_qr_matrix(&repeated("A", 135)),
        encode_qr_matrix(&repeated("A", 134))
    );
    // 78 bytes fit in version 6 and are not truncated.
    assert_ne!(
        encode_qr_matrix(&repeated("A", 78)),
        encode_qr_matrix(&repeated("A", 134))
    );
}

#[test]
fn utf8_length_is_measured_in_bytes() {
    let accented = "á";
    assert_eq!(accented.len(), 2);

    let seventy_six_bytes = repeated(accented, 38);
    assert_eq!(seventy_six_bytes.chars().count(), 38);
    assert_eq!(seventy_six_bytes.len(), 76);
    assert_eq!(encode_qr_matrix(&seventy_six_bytes).len(), 33);

    let seventy_eight_bytes = repeated(accented, 39);
    assert_eq!(seventy_eight_bytes.chars().count(), 39);
    assert_eq!(seventy_eight_bytes.len(), 78);
    assert_eq!(encode_qr_matrix(&seventy_eight_bytes).len(), 41);

    // Character count is not the criterion: 39 ASCII characters stay at version 4.
    assert_eq!(encode_qr_matrix(&repeated("a", 39)).len(), 33);

    // Byte truncation drops one whole two-byte character from 136 bytes.
    assert_eq!(repeated(accented, 68).len(), 136);
    assert_eq!(
        encode_qr_matrix(&repeated(accented, 68)),
        encode_qr_matrix(&repeated(accented, 67))
    );
}

// ---------------------------------------------------------------------------
// Function patterns, format information, and mask 0
// ---------------------------------------------------------------------------

#[test]
fn function_patterns_are_intact_for_both_versions() {
    for (length, size) in [(76usize, 33usize), (134, 41)] {
        let matrix = encode_qr_matrix(&repeated("A", length));
        assert_eq!(matrix.len(), size);

        assert_finder(&matrix, 0, 0);
        assert_finder(&matrix, 0, size - 7);
        assert_finder(&matrix, size - 7, 0);

        for index in 8..size - 8 {
            let expected = index.is_multiple_of(2);
            assert_eq!(matrix[6][index], expected, "timing row at {index}");
            assert_eq!(matrix[index][6], expected, "timing column at {index}");
        }

        assert!(matrix[size - 8][8], "dark module");
    }
}

#[test]
fn format_bits_encode_ecc_l_and_mask_0() {
    const FORMAT: [bool; 15] = [
        true, true, true, false, true, true, true, true, true, false, false, false, true, false,
        false,
    ];
    const COORDS_A: [(usize, usize); 15] = [
        (8, 0),
        (8, 1),
        (8, 2),
        (8, 3),
        (8, 4),
        (8, 5),
        (8, 7),
        (8, 8),
        (7, 8),
        (5, 8),
        (4, 8),
        (3, 8),
        (2, 8),
        (1, 8),
        (0, 8),
    ];
    const COORDS_B_33: [(usize, usize); 15] = [
        (32, 8),
        (31, 8),
        (30, 8),
        (29, 8),
        (28, 8),
        (27, 8),
        (26, 8),
        (8, 25),
        (8, 26),
        (8, 27),
        (8, 28),
        (8, 29),
        (8, 30),
        (8, 31),
        (8, 32),
    ];
    const COORDS_B_41: [(usize, usize); 15] = [
        (40, 8),
        (39, 8),
        (38, 8),
        (37, 8),
        (36, 8),
        (35, 8),
        (34, 8),
        (8, 33),
        (8, 34),
        (8, 35),
        (8, 36),
        (8, 37),
        (8, 38),
        (8, 39),
        (8, 40),
    ];

    for (length, coords_b) in [(76usize, COORDS_B_33), (134, COORDS_B_41)] {
        let matrix = encode_qr_matrix(&repeated("A", length));
        for (index, &expected) in FORMAT.iter().enumerate() {
            let (row_a, col_a) = COORDS_A[index];
            assert_eq!(matrix[row_a][col_a], expected, "copy A bit {index}");
            let (row_b, col_b) = coords_b[index];
            assert_eq!(matrix[row_b][col_b], expected, "copy B bit {index}");
        }
    }
}

#[test]
fn mask_zero_spot_checks_match_the_oracle() {
    // Coordinates sampled from the Node execution of the TypeScript oracle.
    let v4 = encode_qr_matrix(&repeated("A", 76));
    for (row, col, expected) in [
        (9usize, 9usize, true),
        (10, 20, false),
        (20, 10, true),
        (31, 31, true),
        (15, 25, false),
        (25, 15, true),
        (12, 3, false),
        (3, 12, false),
    ] {
        assert_eq!(v4[row][col], expected, "version 4 module ({row},{col})");
    }

    let v6 = encode_qr_matrix(&repeated("A", 134));
    for (row, col, expected) in [
        (10usize, 10usize, true),
        (20, 30, false),
        (30, 20, false),
        (39, 39, true),
        (25, 35, false),
        (35, 25, true),
        (12, 3, true),
        (3, 12, true),
    ] {
        assert_eq!(v6[row][col], expected, "version 6 module ({row},{col})");
    }
}

// ---------------------------------------------------------------------------
// SVG exporter
// ---------------------------------------------------------------------------

#[test]
fn qr_matrix_cells_use_the_quiet_zone_and_stable_keys() {
    let matrix = encode_qr_matrix(&repeated("A", 76));
    let view = get_qr_matrix(&repeated("A", 76));
    assert_eq!(view.total, 37);
    assert_eq!(
        view.cells.len(),
        matrix.iter().flatten().filter(|&&dark| dark).count()
    );
    for cell in &view.cells {
        assert!((2..35).contains(&cell.x), "column {}", cell.x);
        assert!((2..35).contains(&cell.y), "row {}", cell.y);
        assert!(matrix[cell.y - 2][cell.x - 2], "key {}", cell.key);
        assert_eq!(cell.key, format!("{}-{}", cell.y - 2, cell.x - 2));
    }
}

#[test]
fn svg_default_size_is_164_and_scales() {
    let svg = generate_qr_svg("A");
    assert!(svg.contains("width=\"164\" height=\"164\""));
    assert!(svg.contains("shape-rendering=\"crispEdges\""));
    assert!(svg.contains("<rect width=\"37\" height=\"37\" fill=\"#FFFFFF\"/>"));
    assert!(svg.contains("<g fill=\"#0B0D11\">"));

    let scaled = generate_qr_svg_sized("A", 300);
    assert!(scaled.contains("width=\"300\" height=\"300\""));
    assert_eq!(scaled.replace("\"300\"", "\"164\""), svg);
}

#[test]
fn svg_golden_for_empty_text_uses_the_fallback() {
    assert_eq!(generate_qr_svg(""), EMPTY_GOLDEN);
}

#[test]
fn svg_golden_for_76_bytes_is_version_4() {
    assert_eq!(generate_qr_svg(&repeated("A", 76)), V4_GOLDEN);
}

#[test]
fn svg_golden_for_77_bytes_is_version_6() {
    assert_eq!(generate_qr_svg(&repeated("A", 77)), V6_77_GOLDEN);
}

#[test]
fn svg_golden_for_134_bytes_is_version_6() {
    assert_eq!(generate_qr_svg(&repeated("A", 134)), V6_GOLDEN);
}
