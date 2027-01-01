// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/office-kit.md`, MIT).
//!
//! Supported Office extensions, priority lanes, renderer backend validation
//! (`poppler` accepts PDF only), and generation-scoped cache keys.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Supported Office conversion extensions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OfficeExtension {
    Doc,
    Docx,
    Xls,
    Xlsx,
    Ppt,
    Pptx,
    Pdf,
}

/// Request priority lane.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OfficeKitPriority {
    Foreground,
    Background,
}

/// Rendering backend selector.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OfficeRenderer {
    LibreOffice,
    Poppler,
}

/// Errors carrying the upstream `OfficeKitError` codes.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum OfficeKitError {
    #[error("unsupported-format: poppler renderer supports PDF input only")]
    UnsupportedFormat,
    #[error("invalid-request: {0}")]
    InvalidRequest(String),
}

/// Validates renderer/input pairing (`poppler` accepts PDF only).
pub fn validate_render_backend(
    ext: OfficeExtension,
    renderer: OfficeRenderer,
) -> Result<(), OfficeKitError> {
    if renderer == OfficeRenderer::Poppler && ext != OfficeExtension::Pdf {
        return Err(OfficeKitError::UnsupportedFormat);
    }
    Ok(())
}

/// Builds a generation-scoped opaque cache key for rendered output reuse.
#[must_use]
pub fn office_cache_key(generation: &str, ext: OfficeExtension, source_version: &str) -> String {
    let ext_str = match ext {
        OfficeExtension::Doc => "doc",
        OfficeExtension::Docx => "docx",
        OfficeExtension::Xls => "xls",
        OfficeExtension::Xlsx => "xlsx",
        OfficeExtension::Ppt => "ppt",
        OfficeExtension::Pptx => "pptx",
        OfficeExtension::Pdf => "pdf",
    };
    format!("{generation}:{ext_str}:{source_version}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_poppler_on_non_pdf_and_scopes_cache_key_by_generation() {
        assert_eq!(
            validate_render_backend(OfficeExtension::Docx, OfficeRenderer::Poppler),
            Err(OfficeKitError::UnsupportedFormat)
        );
        assert!(validate_render_backend(OfficeExtension::Pdf, OfficeRenderer::Poppler).is_ok());
        assert!(
            validate_render_backend(OfficeExtension::Xlsx, OfficeRenderer::LibreOffice).is_ok()
        );
        assert_ne!(
            office_cache_key("gen-1", OfficeExtension::Docx, "v1"),
            office_cache_key("gen-2", OfficeExtension::Docx, "v1")
        );
    }
}
