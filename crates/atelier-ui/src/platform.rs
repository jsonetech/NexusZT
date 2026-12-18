//! Platform port for clipboard and file-download actions.
//!
//! Components never touch browser APIs directly. They call [`ExportPlatform`],
//! which the browser build implements with `web-sys` (feature `hydrate`) and the
//! server build implements as a no-op that reports the action is unavailable.

use std::sync::Arc;

use leptos::prelude::*;

/// Failure of a copy or download action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportPlatformError {
    /// The action needs a browser environment that this build does not have.
    Unavailable,
    /// The browser rejected the action, with a short diagnostic.
    Rejected(String),
}

impl std::fmt::Display for ExportPlatformError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unavailable => formatter.write_str("not available in this environment"),
            Self::Rejected(reason) => formatter.write_str(reason),
        }
    }
}

/// Side-effecting actions the export drawer needs from its host platform.
///
/// `Send + Sync` is required because Leptos context values must be thread-safe
/// even when the browser build runs on a single thread.
pub trait ExportPlatform: Send + Sync {
    /// Copies `text` to the clipboard.
    fn copy_text(&self, text: &str) -> Result<(), ExportPlatformError>;

    /// Downloads `text` as `file_name` with the given MIME type.
    fn download_text(
        &self,
        file_name: &str,
        mime_type: &str,
        text: &str,
    ) -> Result<(), ExportPlatformError>;
}

/// Shared handle stored in Leptos context.
pub type SharedExportPlatform = Arc<dyn ExportPlatform>;

// Tauri adapter contract (`TauriExportPlatform`):
//
// The desktop shell lives in `apps/nexus-desktop`, a separate Cargo workspace,
// so the actual adapter belongs there and not in this crate. It is expected to:
//
// - implement `ExportPlatform` over the Tauri commands registered by
//   `apps/nexus-desktop` (`src/commands.rs`), invoked through the Tauri IPC:
//   `atelier_write_clipboard` (`{ text }`),
//   `atelier_save_text_file` (`{ fileName, mimeType, text }`),
//   `atelier_print_html` (`{ html }`);
// - be `Send + Sync`, because Leptos context values must be thread-safe;
// - map a rejected command to `ExportPlatformError::Rejected` with a short,
//   user-safe message, and a missing command or webview to
//   `ExportPlatformError::Unavailable`;
// - be provided with `provide_export_platform` before the shell renders.
//
// The browser build keeps using the `hydrate`-only implementation returned by
// `default_export_platform`; the desktop shell overrides it with this adapter.

/// Server-side implementation: every action reports [`ExportPlatformError::Unavailable`].
#[derive(Debug, Default, Clone, Copy)]
pub struct NoopExportPlatform;

impl ExportPlatform for NoopExportPlatform {
    fn copy_text(&self, _text: &str) -> Result<(), ExportPlatformError> {
        Err(ExportPlatformError::Unavailable)
    }

    fn download_text(
        &self,
        _file_name: &str,
        _mime_type: &str,
        _text: &str,
    ) -> Result<(), ExportPlatformError> {
        Err(ExportPlatformError::Unavailable)
    }
}

/// Builds the platform implementation for the current render mode.
pub fn default_export_platform() -> SharedExportPlatform {
    #[cfg(feature = "hydrate")]
    {
        Arc::new(browser::BrowserExportPlatform)
    }
    #[cfg(not(feature = "hydrate"))]
    {
        Arc::new(NoopExportPlatform)
    }
}

/// Provides an export platform to the component tree.
pub fn provide_export_platform(platform: SharedExportPlatform) {
    provide_context(platform);
}

/// Reads the export platform from context.
///
/// # Panics
///
/// Panics when no [`ExportPlatform`] was provided, which is a wiring bug.
pub fn use_export_platform() -> SharedExportPlatform {
    expect_context::<SharedExportPlatform>()
}

#[cfg(feature = "hydrate")]
mod browser {
    use wasm_bindgen::{JsCast, JsValue};

    use super::{ExportPlatform, ExportPlatformError};

    /// Browser implementation backed by `navigator.clipboard` and Blob downloads.
    #[derive(Debug, Default, Clone, Copy)]
    pub struct BrowserExportPlatform;

    fn window() -> Result<web_sys::Window, ExportPlatformError> {
        web_sys::window().ok_or(ExportPlatformError::Unavailable)
    }

    fn js_error(error: JsValue) -> ExportPlatformError {
        ExportPlatformError::Rejected(format!("{error:?}"))
    }

    impl ExportPlatform for BrowserExportPlatform {
        fn copy_text(&self, text: &str) -> Result<(), ExportPlatformError> {
            let clipboard = window()?.navigator().clipboard();
            // The returned Promise is intentionally not awaited yet: the drawer
            // reports that the copy was dispatched, and rejection handling is a
            // later unit.
            let _promise = clipboard.write_text(text);
            Ok(())
        }

        fn download_text(
            &self,
            file_name: &str,
            mime_type: &str,
            text: &str,
        ) -> Result<(), ExportPlatformError> {
            let document = window()?
                .document()
                .ok_or(ExportPlatformError::Unavailable)?;

            let parts = js_sys::Array::new();
            parts.push(&JsValue::from_str(text));
            let options = web_sys::BlobPropertyBag::new();
            options.set_type(mime_type);
            let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &options)
                .map_err(js_error)?;
            let object_url = web_sys::Url::create_object_url_with_blob(&blob).map_err(js_error)?;

            let anchor = document
                .create_element("a")
                .map_err(js_error)?
                .dyn_into::<web_sys::HtmlAnchorElement>()
                .map_err(|_| ExportPlatformError::Unavailable)?;
            anchor.set_href(&object_url);
            anchor.set_download(file_name);
            anchor.click();
            web_sys::Url::revoke_object_url(&object_url).map_err(js_error)?;
            Ok(())
        }
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::{ExportPlatform, ExportPlatformError, NoopExportPlatform, SharedExportPlatform};

    #[derive(Debug, Default)]
    struct RecordingExportPlatform {
        copies: Mutex<Vec<String>>,
        downloads: Mutex<Vec<(String, String, String)>>,
    }

    impl ExportPlatform for RecordingExportPlatform {
        fn copy_text(&self, text: &str) -> Result<(), ExportPlatformError> {
            self.copies.lock().unwrap().push(text.to_string());
            Ok(())
        }

        fn download_text(
            &self,
            file_name: &str,
            mime_type: &str,
            text: &str,
        ) -> Result<(), ExportPlatformError> {
            self.downloads.lock().unwrap().push((
                file_name.to_string(),
                mime_type.to_string(),
                text.to_string(),
            ));
            Ok(())
        }
    }

    #[test]
    fn recording_platform_captures_copy_and_download_through_trait_object() {
        let recording = Arc::new(RecordingExportPlatform::default());
        let platform: SharedExportPlatform = recording.clone();

        platform.copy_text("copied payload").unwrap();
        platform
            .download_text("atelier-demo.html", "text/html", "<html></html>")
            .unwrap();

        assert_eq!(
            recording.copies.lock().unwrap().as_slice(),
            ["copied payload"]
        );
        assert_eq!(
            recording.downloads.lock().unwrap().as_slice(),
            [(
                "atelier-demo.html".to_string(),
                "text/html".to_string(),
                "<html></html>".to_string()
            )]
        );
    }

    #[test]
    fn noop_platform_reports_unavailable() {
        let platform = NoopExportPlatform;
        assert_eq!(
            platform.copy_text("x"),
            Err(ExportPlatformError::Unavailable)
        );
        assert_eq!(
            platform.download_text("x.txt", "text/plain", "x"),
            Err(ExportPlatformError::Unavailable)
        );
    }
}
