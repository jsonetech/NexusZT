//! UI-local export orchestration.
//!
//! The tab model and the dispatch to `atelier-core` exporters live here so the
//! store and the drawer share them without duplicating rules. Every rendered
//! string comes from `atelier-core`; this module only chooses the exporter and
//! guards the cases where a core exporter requires a non-empty vector library.

use atelier_core::{
    build_architectural_prompt, build_css_variables, build_design_tokens_json,
    build_standalone_html, build_vector_svg, DEFAULT_VECTOR_SVG_SIZE,
};

use crate::store::StudioStore;

/// Tabs of the export drawer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ExportTab {
    /// Standalone HTML document.
    #[default]
    Html,
    /// CSS custom properties plus the display-effect rule.
    Css,
    /// Design-token JSON document.
    Json,
    /// Vector SVG emblem.
    Svg,
    /// Architectural implementation prompt.
    Prompt,
}

impl ExportTab {
    /// Every tab with its display label, in drawer order.
    pub const ALL: [(Self, &'static str); 5] = [
        (Self::Html, "HTML"),
        (Self::Css, "CSS"),
        (Self::Json, "JSON"),
        (Self::Svg, "SVG"),
        (Self::Prompt, "Prompt"),
    ];

    /// Display label of the tab.
    pub fn label(self) -> &'static str {
        match self {
            Self::Html => "HTML",
            Self::Css => "CSS",
            Self::Json => "JSON",
            Self::Svg => "SVG",
            Self::Prompt => "Prompt",
        }
    }

    /// File extension of a downloaded tab.
    pub fn extension(self) -> &'static str {
        match self {
            Self::Html => "html",
            Self::Css => "css",
            Self::Json => "json",
            Self::Svg => "svg",
            Self::Prompt => "txt",
        }
    }

    /// MIME type of a downloaded tab.
    pub fn mime_type(self) -> &'static str {
        match self {
            Self::Html => "text/html;charset=utf-8",
            Self::Css => "text/css;charset=utf-8",
            Self::Json => "application/json;charset=utf-8",
            Self::Svg => "image/svg+xml;charset=utf-8",
            Self::Prompt => "text/plain;charset=utf-8",
        }
    }
}

/// Result of computing one export tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportOutput {
    /// Rendered text.
    Text(String),
    /// Nothing can be rendered, with a short reason.
    Empty(&'static str),
}

impl ExportOutput {
    /// Text or the empty-state reason.
    pub fn as_text(&self) -> &str {
        match self {
            Self::Text(text) => text,
            Self::Empty(reason) => reason,
        }
    }

    /// Whether the output is an empty state.
    pub fn is_empty(&self) -> bool {
        matches!(self, Self::Empty(_))
    }
}

/// Reason shown when no product/style selection resolves.
pub const EMPTY_SELECTION: &str = "Select a product and a style to export.";

/// Reason shown when a tab needs a vector asset and the library is empty.
pub const EMPTY_VECTOR_LIBRARY: &str = "No vector asset library is loaded.";

/// Computes the text of `tab` for the current store selection.
pub fn compute_export(tab: ExportTab, store: &StudioStore) -> ExportOutput {
    let Some(payload) = store.export_payload() else {
        return ExportOutput::Empty(EMPTY_SELECTION);
    };
    let vector_assets = store.vector_assets();

    let text = match tab {
        ExportTab::Html => {
            if vector_assets.is_empty() {
                return ExportOutput::Empty(EMPTY_VECTOR_LIBRARY);
            }
            build_standalone_html(&payload, vector_assets)
        }
        ExportTab::Css => build_css_variables(
            &payload.style,
            &payload.tokens,
            payload.text_effect,
            payload.text_tracking,
        ),
        ExportTab::Json => build_design_tokens_json(&payload),
        ExportTab::Svg => {
            if vector_assets.is_empty() {
                return ExportOutput::Empty(EMPTY_VECTOR_LIBRARY);
            }
            build_vector_svg(
                &payload.vector_asset_id,
                &payload.tokens,
                DEFAULT_VECTOR_SVG_SIZE,
                vector_assets,
            )
        }
        ExportTab::Prompt => build_architectural_prompt(&payload, vector_assets),
    };
    ExportOutput::Text(text)
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::{compute_export, ExportOutput, ExportTab, EMPTY_SELECTION, EMPTY_VECTOR_LIBRARY};
    use crate::{demo, store::StudioStore};

    #[test]
    fn every_tab_renders_expected_text_for_demo_selection() {
        let store = StudioStore::demo();

        let html = compute_export(ExportTab::Html, &store);
        assert!(matches!(html, ExportOutput::Text(_)));
        assert!(html.as_text().contains("Sample Style A (demo)"));

        let css = compute_export(ExportTab::Css, &store);
        assert!(css.as_text().contains(":root {"));
        assert!(css.as_text().contains("--color-accent:"));
        assert!(css.as_text().contains(".atelier-display-effect"));

        let json = compute_export(ExportTab::Json, &store);
        let parsed: serde_json::Value = serde_json::from_str(json.as_text()).unwrap();
        assert_eq!(parsed["meta"]["generator"], "Atelier Digital Studio");

        let svg = compute_export(ExportTab::Svg, &store);
        assert!(svg.as_text().starts_with("<svg"));

        let prompt = compute_export(ExportTab::Prompt, &store);
        assert!(prompt
            .as_text()
            .contains("SISTEMA DE DISEÑO E IMPLEMENTACIÓN"));
    }

    #[test]
    fn empty_store_yields_empty_state_for_every_tab() {
        let store = StudioStore::empty();
        for (tab, _) in ExportTab::ALL {
            assert_eq!(
                compute_export(tab, &store),
                ExportOutput::Empty(EMPTY_SELECTION)
            );
        }
    }

    #[test]
    fn vector_tabs_report_missing_library_instead_of_panicking() {
        let store = StudioStore::new(
            demo::products(),
            demo::styles(),
            demo::font_collections(),
            Vec::new(),
        );

        assert_eq!(
            compute_export(ExportTab::Html, &store),
            ExportOutput::Empty(EMPTY_VECTOR_LIBRARY)
        );
        assert_eq!(
            compute_export(ExportTab::Svg, &store),
            ExportOutput::Empty(EMPTY_VECTOR_LIBRARY)
        );
        assert!(!compute_export(ExportTab::Css, &store).is_empty());
        assert!(!compute_export(ExportTab::Json, &store).is_empty());
        assert!(!compute_export(ExportTab::Prompt, &store).is_empty());
    }
}
