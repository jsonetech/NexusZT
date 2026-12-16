//! QR matrix encoder.
//!
//! Ports `encodeQrMatrix` from `growth-service.ts`: UTF-8 byte mode, fixed
//! error-correction level L, mask 0, version 4 up to 76 bytes and version 6
//! above it, with silent truncation to the version capacity minus two bytes.

use crate::qr::galois::rs_compute_ec;

/// Maximum byte length encoded with version 4; longer input switches to version 6.
pub const QR_V4_MAX_BYTES: usize = 76;

const V4_SIZE: usize = 33;
const V6_SIZE: usize = 41;
const V4_DATA_BYTES: usize = 80;
const V6_DATA_BYTES: usize = 136;
const V4_EC_BYTES: usize = 20;
const V6_BLOCK_DATA_BYTES: usize = 68;
const V6_BLOCK_EC_BYTES: usize = 18;
const BYTE_MODE: u8 = 0b0100;
const PAD_BYTES: [u8; 2] = [0xEC, 0x11];
/// Remainder bits after the last codeword, for both version 4 and 6.
const REMAINDER_BITS: usize = 7;
/// Format information for ECC level L (01) and mask 0 (000), BCH encoded.
const FORMAT_BITS_L_MASK_0: [bool; 15] = [
    true, true, true, false, true, true, true, true, true, false, false, false, true, false, false,
];
/// Alignment pattern center for version 4.
const V4_ALIGNMENT_CENTER: usize = 26;
/// Alignment pattern center for version 6.
const V6_ALIGNMENT_CENTER: usize = 34;

/// Appends the `length` low bits of `value`, most significant first.
fn push_bits(bits: &mut Vec<bool>, value: u32, length: usize) {
    for shift in (0..length).rev() {
        bits.push((value >> shift) & 1 == 1);
    }
}

/// Packs a bit stream into bytes; the length is always a multiple of eight.
fn pack_codewords(bits: &[bool]) -> Vec<u8> {
    bits.chunks(8)
        .map(|chunk| {
            chunk
                .iter()
                .fold(0u8, |byte, &bit| (byte << 1) | u8::from(bit))
        })
        .collect()
}

/// Mutable module grid plus the map of function-pattern modules.
struct Canvas {
    size: usize,
    grid: Vec<Vec<Option<bool>>>,
    reserved: Vec<Vec<bool>>,
}

impl Canvas {
    fn new(size: usize) -> Self {
        Self {
            size,
            grid: vec![vec![None; size]; size],
            reserved: vec![vec![false; size]; size],
        }
    }

    /// Writes a module, optionally locking it against data placement.
    fn set(&mut self, row: usize, col: usize, value: bool, lock: bool) {
        if row >= self.size || col >= self.size {
            return;
        }
        self.grid[row][col] = Some(value);
        if lock {
            self.reserved[row][col] = true;
        }
    }

    fn is_reserved(&self, row: usize, col: usize) -> bool {
        self.reserved[row][col]
    }

    fn reserve(&mut self, row: usize, col: usize) {
        self.reserved[row][col] = true;
    }
}

/// Draws one finder pattern with its separator at the given top-left corner.
fn draw_finder(canvas: &mut Canvas, top: usize, left: usize) {
    for row in -1isize..=7 {
        for col in -1isize..=7 {
            let absolute_row = top as isize + row;
            let absolute_col = left as isize + col;
            if absolute_row < 0
                || absolute_col < 0
                || absolute_row >= canvas.size as isize
                || absolute_col >= canvas.size as isize
            {
                continue;
            }
            let in_outer = (0..=6).contains(&row) && (0..=6).contains(&col);
            let is_dark = in_outer
                && (row == 0
                    || row == 6
                    || col == 0
                    || col == 6
                    || ((2..=4).contains(&row) && (2..=4).contains(&col)));
            canvas.set(absolute_row as usize, absolute_col as usize, is_dark, true);
        }
    }
}

/// Encodes `text` as a QR matrix of `true` (dark) and `false` (light) modules.
///
/// The input is measured and truncated in UTF-8 bytes, so a multi-byte
/// character counts as its encoded length, not as one character.
pub fn encode_qr_matrix(text: &str) -> Vec<Vec<bool>> {
    let mut bytes = text.as_bytes();
    let use_v6 = bytes.len() > QR_V4_MAX_BYTES;
    let size = if use_v6 { V6_SIZE } else { V4_SIZE };
    let total_data_bytes = if use_v6 { V6_DATA_BYTES } else { V4_DATA_BYTES };
    if bytes.len() > total_data_bytes - 2 {
        bytes = &bytes[..total_data_bytes - 2];
    }

    // Bit stream: mode 0100 (byte) + 8-bit length + bytes + terminator + padding.
    let capacity_bits = total_data_bytes * 8;
    let mut bits = Vec::with_capacity(capacity_bits);
    push_bits(&mut bits, u32::from(BYTE_MODE), 4);
    push_bits(&mut bits, bytes.len() as u32, 8);
    for &byte in bytes {
        push_bits(&mut bits, u32::from(byte), 8);
    }
    for _ in 0..4 {
        if bits.len() >= capacity_bits {
            break;
        }
        bits.push(false);
    }
    while !bits.len().is_multiple_of(8) {
        bits.push(false);
    }
    let mut pad_index = 0;
    while bits.len() < capacity_bits {
        push_bits(&mut bits, u32::from(PAD_BYTES[pad_index % 2]), 8);
        pad_index += 1;
    }
    let data = pack_codewords(&bits);

    // Error correction: one block at version 4, two interleaved blocks at 6.
    let final_codewords = if use_v6 {
        let (first, second) = data.split_at(V6_BLOCK_DATA_BYTES);
        let first_ec = rs_compute_ec(first, V6_BLOCK_EC_BYTES);
        let second_ec = rs_compute_ec(second, V6_BLOCK_EC_BYTES);
        let mut codewords = Vec::with_capacity(data.len() + 2 * V6_BLOCK_EC_BYTES);
        for index in 0..V6_BLOCK_DATA_BYTES {
            codewords.push(first[index]);
            codewords.push(second[index]);
        }
        for index in 0..V6_BLOCK_EC_BYTES {
            codewords.push(first_ec[index]);
            codewords.push(second_ec[index]);
        }
        codewords
    } else {
        let ec = rs_compute_ec(&data, V4_EC_BYTES);
        let mut codewords = Vec::with_capacity(data.len() + V4_EC_BYTES);
        codewords.extend_from_slice(&data);
        codewords.extend_from_slice(&ec);
        codewords
    };

    let mut all_bits = Vec::with_capacity(final_codewords.len() * 8 + REMAINDER_BITS);
    for &codeword in &final_codewords {
        push_bits(&mut all_bits, u32::from(codeword), 8);
    }
    all_bits.extend([false; REMAINDER_BITS]);

    let mut canvas = Canvas::new(size);

    draw_finder(&mut canvas, 0, 0);
    draw_finder(&mut canvas, 0, size - 7);
    draw_finder(&mut canvas, size - 7, 0);

    // Alignment pattern near the bottom-right corner.
    let alignment_center = if use_v6 {
        V6_ALIGNMENT_CENTER
    } else {
        V4_ALIGNMENT_CENTER
    };
    for row in -2isize..=2 {
        for col in -2isize..=2 {
            let is_dark = row.abs() == 2 || col.abs() == 2 || (row == 0 && col == 0);
            canvas.set(
                (alignment_center as isize + row) as usize,
                (alignment_center as isize + col) as usize,
                is_dark,
                true,
            );
        }
    }

    // Timing patterns between the finders.
    for index in 8..size - 8 {
        let is_dark = index.is_multiple_of(2);
        if !canvas.is_reserved(6, index) {
            canvas.set(6, index, is_dark, true);
        }
        if !canvas.is_reserved(index, 6) {
            canvas.set(index, 6, is_dark, true);
        }
    }

    // Dark module and the reserved format-information areas.
    canvas.set(size - 8, 8, true, true);
    for index in 0..9 {
        if !canvas.is_reserved(8, index) {
            canvas.reserve(8, index);
        }
        if !canvas.is_reserved(index, 8) {
            canvas.reserve(index, 8);
        }
    }
    for index in size - 8..size {
        canvas.reserve(8, index);
        canvas.reserve(index, 8);
    }

    // Zig-zag placement with mask 0: invert when row + column is even.
    let mut bit_index = 0;
    let mut upward = true;
    let mut col = size as isize - 1;
    while col >= 1 {
        if col == 6 {
            col -= 1;
        }
        for step in 0..size {
            let row = if upward { size - 1 - step } else { step };
            for offset in [0isize, -1] {
                let column = (col + offset) as usize;
                if !canvas.is_reserved(row, column) {
                    let raw_bit = if bit_index < all_bits.len() {
                        let bit = all_bits[bit_index];
                        bit_index += 1;
                        bit
                    } else {
                        false
                    };
                    let masked = if (row + column).is_multiple_of(2) {
                        !raw_bit
                    } else {
                        raw_bit
                    };
                    canvas.grid[row][column] = Some(masked);
                }
            }
        }
        upward = !upward;
        col -= 2;
    }

    // Format information, written in both copies.
    let format_coords_a: [(usize, usize); 15] = [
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
    let mut format_coords_b = Vec::with_capacity(15);
    for offset in 1..=7 {
        format_coords_b.push((size - offset, 8));
    }
    for column in size - 8..size {
        format_coords_b.push((8, column));
    }
    for (index, &bit) in FORMAT_BITS_L_MASK_0.iter().enumerate() {
        let (row_a, col_a) = format_coords_a[index];
        canvas.grid[row_a][col_a] = Some(bit);
        let (row_b, col_b) = format_coords_b[index];
        canvas.grid[row_b][col_b] = Some(bit);
    }

    canvas
        .grid
        .into_iter()
        .map(|row| row.into_iter().map(|cell| cell.unwrap_or(false)).collect())
        .collect()
}
