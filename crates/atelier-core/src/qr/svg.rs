//! QR SVG exporter.
//!
//! Ports `getQrMatrix` and `generateQrSvg` from `growth-service.ts`.

use crate::qr::matrix::encode_qr_matrix;

/// Quiet zone around the matrix, in modules.
pub const QR_QUIET_ZONE: usize = 2;
/// Background color of the exported SVG.
pub const QR_LIGHT_COLOR: &str = "#FFFFFF";
/// Foreground color of the exported SVG.
pub const QR_DARK_COLOR: &str = "#0B0D11";
/// Default square size of the exported SVG, in pixels.
pub const DEFAULT_QR_SVG_SIZE: u32 = 164;
/// Fallback payload used when the requested text is empty.
pub const QR_DEFAULT_TEXT: &str = "https://tusitio.com";

/// One dark module, positioned in the quiet-zone-inclusive grid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QrCell {
    /// Column, including the quiet zone.
    pub x: usize,
    /// Row, including the quiet zone.
    pub y: usize,
    /// Stable `row-column` key of the module inside the bare matrix.
    pub key: String,
}

/// Dark modules of a QR code plus the full grid size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QrMatrixView {
    /// Width and height of the grid including the quiet zone.
    pub total: usize,
    /// Dark modules only, in row-major order.
    pub cells: Vec<QrCell>,
}

/// Encodes `text` and returns its dark modules with a two-module quiet zone.
///
/// An empty text falls back to [`QR_DEFAULT_TEXT`], mirroring the JavaScript
/// `text || 'https://tusitio.com'`.
pub fn get_qr_matrix(text: &str) -> QrMatrixView {
    let source = if text.is_empty() {
        QR_DEFAULT_TEXT
    } else {
        text
    };
    let matrix = encode_qr_matrix(source);
    let size = matrix.len();
    let total = size + QR_QUIET_ZONE * 2;
    let mut cells = Vec::new();
    for (row, modules) in matrix.iter().enumerate() {
        for (column, &dark) in modules.iter().enumerate() {
            if dark {
                cells.push(QrCell {
                    x: column + QR_QUIET_ZONE,
                    y: row + QR_QUIET_ZONE,
                    key: format!("{row}-{column}"),
                });
            }
        }
    }
    QrMatrixView { total, cells }
}

/// Renders `text` as an SVG QR code using [`DEFAULT_QR_SVG_SIZE`].
pub fn generate_qr_svg(text: &str) -> String {
    generate_qr_svg_sized(text, DEFAULT_QR_SVG_SIZE)
}

/// Renders `text` as a square SVG QR code of `size_px` pixels.
///
/// The view box stays in module units, so the code scales crisply at any size.
pub fn generate_qr_svg_sized(text: &str, size_px: u32) -> String {
    let QrMatrixView { total, cells } = get_qr_matrix(text);
    let rects = cells
        .iter()
        .map(|cell| {
            format!(
                "<rect x=\"{}\" y=\"{}\" width=\"1\" height=\"1\"/>",
                cell.x, cell.y
            )
        })
        .collect::<String>();

    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{size_px}\" height=\"{size_px}\" viewBox=\"0 0 {total} {total}\" shape-rendering=\"crispEdges\">\n  <rect width=\"{total}\" height=\"{total}\" fill=\"{QR_LIGHT_COLOR}\"/>\n  <g fill=\"{QR_DARK_COLOR}\">{rects}</g>\n</svg>"
    )
}
