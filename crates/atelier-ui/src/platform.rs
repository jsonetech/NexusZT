//! Platform port for clipboard, file-download, and print actions.
//!
//! Components never touch host APIs directly. They call [`ExportPlatform`],
//! which the browser build implements with `web-sys` (feature `hydrate`), the
//! Tauri desktop shell implements over its IPC commands (feature `tauri`), and
//! the server build implements as a no-op that reports the action is
//! unavailable.

use std::sync::Arc;

use leptos::prelude::*;

/// Failure of a copy or download action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportPlatformError {
    /// The action needs a host environment that this build does not have.
    Unavailable,
    /// The host rejected the action, with a short diagnostic.
    Rejected(String),
    /// The export payload is not valid UTF-8 text.
    InvalidUtf8(String),
}

impl std::fmt::Display for ExportPlatformError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unavailable => formatter.write_str("not available in this environment"),
            Self::Rejected(reason) => formatter.write_str(reason),
            Self::InvalidUtf8(detail) => {
                write!(
                    formatter,
                    "the export payload is not valid UTF-8 text: {detail}"
                )
            }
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

    /// Downloads `bytes` as `file_name` with the given MIME type.
    ///
    /// The default implementation validates UTF-8 strictly and forwards the
    /// text to [`Self::download_text`]: a host that saves text files must fail
    /// with a typed error instead of writing U+FFFD replacement characters.
    fn download_bytes(
        &self,
        file_name: &str,
        mime_type: &str,
        bytes: &[u8],
    ) -> Result<(), ExportPlatformError> {
        let text = decode_export_text(bytes)?;
        self.download_text(file_name, mime_type, text)
    }

    /// Prints `html` through the host print dialog.
    ///
    /// Defaults to [`ExportPlatformError::Unavailable`]: only a host with a
    /// print bridge (the Tauri desktop shell) overrides it.
    fn print_html(&self, _html: &str) -> Result<(), ExportPlatformError> {
        Err(ExportPlatformError::Unavailable)
    }
}

/// Shared handle stored in Leptos context.
pub type SharedExportPlatform = Arc<dyn ExportPlatform>;

/// Host capability that backs an [`ExportPlatform`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportPlatformKind {
    /// Tauri desktop shell with the Atelier export IPC commands.
    Tauri,
    /// Plain browser page.
    Browser,
    /// No host capability: every action reports unavailable.
    Noop,
}

/// Chooses the platform for a host from its runtime facts.
///
/// Pure on purpose: server rendering never inspects a host and always uses
/// [`NoopExportPlatform`]; only the browser entry point supplies the facts.
/// Tauri wins over browser because the desktop webview is also a browser.
pub fn select_export_platform(has_tauri: bool, is_browser: bool) -> ExportPlatformKind {
    if has_tauri {
        ExportPlatformKind::Tauri
    } else if is_browser {
        ExportPlatformKind::Browser
    } else {
        ExportPlatformKind::Noop
    }
}

/// Builds the platform selected by [`select_export_platform`].
///
/// `Tauri` falls back to the render-mode default when the `tauri` feature is
/// not compiled in.
pub fn export_platform_for(kind: ExportPlatformKind) -> SharedExportPlatform {
    match kind {
        ExportPlatformKind::Tauri => tauri_export_platform(),
        ExportPlatformKind::Browser => default_export_platform(),
        ExportPlatformKind::Noop => Arc::new(NoopExportPlatform),
    }
}

#[cfg(feature = "tauri")]
fn tauri_export_platform() -> SharedExportPlatform {
    Arc::new(tauri::TauriExportPlatform)
}

#[cfg(not(feature = "tauri"))]
fn tauri_export_platform() -> SharedExportPlatform {
    default_export_platform()
}

// ── Tauri command payloads ─────────────────────────────────────────────

/// Tauri command that writes text to the desktop clipboard.
pub const CLIPBOARD_COMMAND: &str = "atelier_write_clipboard";
/// Tauri command that saves a text export through the native dialog.
pub const SAVE_TEXT_FILE_COMMAND: &str = "atelier_save_text_file";
/// Tauri command that prints an HTML export.
pub const PRINT_HTML_COMMAND: &str = "atelier_print_html";
/// File name used when the caller supplies none.
pub const DEFAULT_EXPORT_FILE_NAME: &str = "atelier-export.txt";
/// MIME type used when the caller supplies none.
pub const DEFAULT_EXPORT_MIME_TYPE: &str = "text/plain";

/// Decodes an export payload as UTF-8 text.
///
/// Exports are text documents and the desktop commands save text, so invalid
/// bytes must fail with [`ExportPlatformError::InvalidUtf8`] instead of being
/// corrupted to replacement characters.
pub fn decode_export_text(bytes: &[u8]) -> Result<&str, ExportPlatformError> {
    std::str::from_utf8(bytes).map_err(|error| ExportPlatformError::InvalidUtf8(error.to_string()))
}

fn export_file_name(file_name: &str) -> &str {
    if file_name.trim().is_empty() {
        DEFAULT_EXPORT_FILE_NAME
    } else {
        file_name
    }
}

fn export_mime_type(mime_type: &str) -> &str {
    if mime_type.trim().is_empty() {
        DEFAULT_EXPORT_MIME_TYPE
    } else {
        mime_type
    }
}

/// Arguments of `atelier_write_clipboard`: `{ text }`.
pub fn clipboard_payload(text: &str) -> serde_json::Value {
    serde_json::json!({ "text": text })
}

/// Arguments of `atelier_save_text_file`: `{ fileName, mimeType, text }`.
///
/// `bytes` must be valid UTF-8 (see [`decode_export_text`]); empty bytes are
/// valid and produce an empty `text`. An empty `file_name` or `mime_type`
/// falls back to [`DEFAULT_EXPORT_FILE_NAME`] / [`DEFAULT_EXPORT_MIME_TYPE`].
pub fn save_text_file_payload(
    file_name: &str,
    mime_type: &str,
    bytes: &[u8],
) -> Result<serde_json::Value, ExportPlatformError> {
    let text = decode_export_text(bytes)?;
    Ok(serde_json::json!({
        "fileName": export_file_name(file_name),
        "mimeType": export_mime_type(mime_type),
        "text": text,
    }))
}

/// Arguments of `atelier_print_html`: `{ html }`.
pub fn print_html_payload(html: &str) -> serde_json::Value {
    serde_json::json!({ "html": html })
}

// Tauri adapter:
//
// `TauriExportPlatform` (feature `tauri`, which implies `hydrate`) invokes the
// commands registered by `apps/nexus-desktop` (`src/commands.rs`) through
// `window.__TAURI__.core.invoke`. The desktop shell enables `withGlobalTauri`,
// so the bridge is a page global; a webview without it degrades to
// `ExportPlatformError::Unavailable` instead of panicking.
//
// `select_export_platform` chooses the adapter at runtime in the browser
// entry point. Server rendering never detects a host and stays on the no-op.

#[cfg(feature = "tauri")]
mod tauri;
#[cfg(feature = "tauri")]
pub use tauri::{tauri_export_available, TauriExportPlatform};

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

    use super::{
        clipboard_payload, print_html_payload, save_text_file_payload, select_export_platform,
        ExportPlatform, ExportPlatformError, ExportPlatformKind, NoopExportPlatform,
        SharedExportPlatform, CLIPBOARD_COMMAND, DEFAULT_EXPORT_FILE_NAME,
        DEFAULT_EXPORT_MIME_TYPE, PRINT_HTML_COMMAND, SAVE_TEXT_FILE_COMMAND,
    };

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
        assert_eq!(
            platform.print_html("<p>x</p>"),
            Err(ExportPlatformError::Unavailable)
        );
    }

    #[test]
    fn platform_selection_prefers_tauri_then_browser_then_noop() {
        assert_eq!(
            select_export_platform(true, true),
            ExportPlatformKind::Tauri,
            "the desktop webview is a browser too, so Tauri must win"
        );
        assert_eq!(
            select_export_platform(true, false),
            ExportPlatformKind::Tauri
        );
        assert_eq!(
            select_export_platform(false, true),
            ExportPlatformKind::Browser
        );
        assert_eq!(
            select_export_platform(false, false),
            ExportPlatformKind::Noop
        );
    }

    #[test]
    fn command_names_match_the_desktop_registration() {
        // `apps/nexus-desktop` is a separate workspace, so the names are
        // pinned here: a rename on either side must be a deliberate change.
        assert_eq!(CLIPBOARD_COMMAND, "atelier_write_clipboard");
        assert_eq!(SAVE_TEXT_FILE_COMMAND, "atelier_save_text_file");
        assert_eq!(PRINT_HTML_COMMAND, "atelier_print_html");
    }

    #[test]
    fn payload_builders_produce_the_exact_command_arguments() {
        assert_eq!(
            clipboard_payload("hola"),
            serde_json::json!({ "text": "hola" })
        );
        assert_eq!(
            print_html_payload("<p>x</p>"),
            serde_json::json!({ "html": "<p>x</p>" })
        );
        assert_eq!(
            save_text_file_payload("atelier-export.html", "text/html", b"<html></html>").unwrap(),
            serde_json::json!({
                "fileName": "atelier-export.html",
                "mimeType": "text/html",
                "text": "<html></html>",
            })
        );
    }

    #[test]
    fn save_payload_falls_back_to_default_file_name_and_mime_type() {
        assert_eq!(
            save_text_file_payload("", "", b"x").unwrap(),
            serde_json::json!({
                "fileName": DEFAULT_EXPORT_FILE_NAME,
                "mimeType": DEFAULT_EXPORT_MIME_TYPE,
                "text": "x",
            })
        );
        assert_eq!(
            save_text_file_payload("  ", " \t", b"x").unwrap(),
            serde_json::json!({
                "fileName": DEFAULT_EXPORT_FILE_NAME,
                "mimeType": DEFAULT_EXPORT_MIME_TYPE,
                "text": "x",
            }),
            "whitespace-only values are treated as missing"
        );
    }

    #[test]
    fn save_payload_accepts_empty_bytes_as_empty_text() {
        let payload = save_text_file_payload("empty.txt", "text/plain", b"").unwrap();

        assert_eq!(payload["text"], serde_json::json!(""));
    }

    #[test]
    fn save_payload_rejects_invalid_utf8_instead_of_replacing_it() {
        let error = save_text_file_payload("bad.txt", "text/plain", &[0xff, 0xfe]).unwrap_err();

        assert!(
            matches!(error, ExportPlatformError::InvalidUtf8(_)),
            "expected a typed UTF-8 error, got {error:?}"
        );
    }

    #[test]
    fn download_bytes_rejects_invalid_utf8_before_reaching_the_host() {
        let recording = RecordingExportPlatform::default();

        let error = recording
            .download_bytes("bad.txt", "text/plain", &[0xff])
            .unwrap_err();

        assert!(matches!(error, ExportPlatformError::InvalidUtf8(_)));
        assert!(
            recording.downloads.lock().unwrap().is_empty(),
            "an invalid payload must never reach the host"
        );
    }

    #[test]
    fn download_bytes_forwards_valid_text_to_download_text() {
        let recording = RecordingExportPlatform::default();

        recording
            .download_bytes("note.txt", "text/plain", b"plain text")
            .unwrap();

        assert_eq!(
            recording.downloads.lock().unwrap().as_slice(),
            [(
                "note.txt".to_string(),
                "text/plain".to_string(),
                "plain text".to_string()
            )]
        );
    }
}
