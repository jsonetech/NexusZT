//! Browser implementation of [`PlatformStorage`].
//!
//! Compiled only with the `wasm` feature. It backs the platform port with the
//! same browser APIs the Atelier web client used (`studio-state.ts`,
//! `freelancer-service.ts`): `localStorage` for key-value state,
//! `navigator.clipboard` for copy actions, `Blob` object URLs for backup
//! downloads, and a print window for Paged Media output.
//!
//! The port is synchronous, so promise-based APIs are dispatched and their
//! outcome is reported by the browser: a clipboard rejection cannot travel
//! back through the port. Every absent API maps to
//! [`StorageError::Unavailable`] and every rejected call to
//! [`StorageError::OperationFailed`]; no path panics on a missing capability.
//!
//! Intended for `wasm32` targets. Other targets still compile the module for
//! type-checking and documentation, but the browser calls are unreachable
//! stubs there.

use atelier_core::ports::{PlatformStorage, StorageError};
use js_sys::Reflect;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::{
    Blob, BlobPropertyBag, Clipboard, HtmlAnchorElement, HtmlDocument, Storage, Url, Window,
};

use crate::platform::validate_storage_key;

/// [`PlatformStorage`] over the browser APIs of a WASM build.
#[derive(Debug, Default, Clone, Copy)]
pub struct BrowserPlatformStorage;

impl BrowserPlatformStorage {
    /// Creates the adapter.
    pub fn new() -> Self {
        Self
    }
}

impl PlatformStorage for BrowserPlatformStorage {
    fn get(&self, key: &str) -> Result<Option<String>, StorageError> {
        validate_storage_key(key)?;
        local_storage()?
            .get_item(key)
            .map_err(|error| operation_failed(format!("could not read localStorage: {error:?}")))
    }

    fn set(&self, key: &str, value: &str) -> Result<(), StorageError> {
        validate_storage_key(key)?;
        local_storage()?
            .set_item(key, value)
            .map_err(|error| operation_failed(format!("could not write localStorage: {error:?}")))
    }

    fn remove(&self, key: &str) -> Result<(), StorageError> {
        validate_storage_key(key)?;
        local_storage()?.remove_item(key).map_err(|error| {
            operation_failed(format!("could not remove from localStorage: {error:?}"))
        })
    }

    fn clipboard_write(&self, text: &str) -> Result<(), StorageError> {
        let navigator = browser_window()?.navigator();
        let clipboard = Reflect::get(&navigator, &"clipboard".into()).map_err(|error| {
            operation_failed(format!("could not read the clipboard: {error:?}"))
        })?;
        if clipboard.is_undefined() || clipboard.is_null() {
            return Err(unavailable(
                "the clipboard API is not available in this context",
            ));
        }
        let clipboard: Clipboard = clipboard
            .dyn_into()
            .map_err(|_| unavailable("navigator.clipboard is not a Clipboard"))?;
        // `write_text` returns a promise; the port is synchronous, so the write
        // is dispatched and a rejection is left to the browser to report.
        let _ = clipboard.write_text(text);
        Ok(())
    }

    fn download(&self, filename: &str, mime_type: &str, content: &str) -> Result<(), StorageError> {
        let window = browser_window()?;
        let document = window
            .document()
            .ok_or_else(|| unavailable("the window has no document"))?;

        let options = BlobPropertyBag::new();
        options.set_type(mime_type);
        let blob =
            Blob::new_with_str_sequence_and_options(&js_sys::Array::of1(&content.into()), &options)
                .map_err(|error| {
                    operation_failed(format!("could not build the download payload: {error:?}"))
                })?;
        let url = Url::create_object_url_with_blob(&blob).map_err(|error| {
            operation_failed(format!("could not create the object URL: {error:?}"))
        })?;

        let anchor: HtmlAnchorElement = document
            .create_element("a")
            .map_err(|error| {
                operation_failed(format!("could not create the download link: {error:?}"))
            })?
            .dyn_into()
            .map_err(|_| operation_failed("the download link is not an anchor".to_string()))?;
        anchor.set_href(&url);
        anchor.set_download(filename);

        let body = document
            .body()
            .ok_or_else(|| unavailable("the document has no body"))?;
        body.append_child(&anchor).map_err(|error| {
            operation_failed(format!("could not attach the download link: {error:?}"))
        })?;
        anchor.click();
        let _ = body.remove_child(&anchor);

        // Revoke on a later task: revoking synchronously can cancel the
        // transfer in browsers that start the download asynchronously.
        revoke_later(&window, url);
        Ok(())
    }

    fn print_html(&self, html: &str) -> Result<(), StorageError> {
        let window = browser_window()?;
        let print_window = window
            .open_with_url("about:blank")
            .map_err(|error| {
                operation_failed(format!("could not open the print window: {error:?}"))
            })?
            .ok_or_else(|| unavailable("the browser blocked the print window"))?;
        let document = print_window
            .document()
            .ok_or_else(|| unavailable("the print window has no document"))?;
        let document: HtmlDocument = document.dyn_into().map_err(|_| {
            operation_failed("the print document is not an HTML document".to_string())
        })?;

        document.open().map_err(|error| {
            operation_failed(format!("could not open the print document: {error:?}"))
        })?;
        document.write_1(html).map_err(|error| {
            operation_failed(format!("could not write the print document: {error:?}"))
        })?;
        document.close().map_err(|error| {
            operation_failed(format!("could not close the print document: {error:?}"))
        })?;

        print_window.print().map_err(|error| {
            operation_failed(format!("could not open the print dialog: {error:?}"))
        })?;
        let _ = print_window.close();
        Ok(())
    }
}

// ── Helpers ─────────────────────────────────────────────────────────────

fn browser_window() -> Result<Window, StorageError> {
    web_sys::window().ok_or_else(|| unavailable("no browser window is available"))
}

fn local_storage() -> Result<Storage, StorageError> {
    browser_window()?
        .local_storage()
        .map_err(|error| operation_failed(format!("could not access localStorage: {error:?}")))?
        .ok_or_else(|| unavailable("localStorage is not available for this origin"))
}

/// Revokes `url` after the current task so an in-flight download keeps its data.
fn revoke_later(window: &Window, url: String) {
    let revoke = Closure::once_into_js(move || {
        let _ = Url::revoke_object_url(&url);
    });
    // If scheduling fails the URL is released when the document unloads.
    let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
        revoke.unchecked_ref::<js_sys::Function>(),
        0,
    );
}

fn unavailable(detail: &str) -> StorageError {
    StorageError::Unavailable(detail.to_string())
}

fn operation_failed(detail: String) -> StorageError {
    StorageError::OperationFailed(detail)
}
