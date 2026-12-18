//! Tauri implementation of [`ExportPlatform`].
//!
//! Compiled only with the `tauri` feature (which implies `hydrate`). The
//! desktop shell in `apps/nexus-desktop` registers the commands; this adapter
//! only shapes their arguments and reaches them through the IPC bridge.
//!
//! Real invocation needs the Tauri webview, so it is not covered by the
//! native tests: only the pure payload builders in the parent module are.

use js_sys::Reflect;
use wasm_bindgen::{JsCast, JsValue};

use super::{
    clipboard_payload, print_html_payload, save_text_file_payload, ExportPlatform,
    ExportPlatformError, CLIPBOARD_COMMAND, PRINT_HTML_COMMAND, SAVE_TEXT_FILE_COMMAND,
};

/// [`ExportPlatform`] over the Atelier export commands of the desktop shell.
///
/// Every command goes through `window.__TAURI__.core.invoke`, resolved with
/// [`Reflect`] so no level of the global is assumed to exist. Like the browser
/// adapter, the returned JS promise is fire-and-forget: the port is
/// synchronous, so a rejection is reported by the webview, not here.
#[derive(Debug, Default, Clone, Copy)]
pub struct TauriExportPlatform;

/// Reports whether the Tauri IPC bridge is reachable in this webview.
pub fn tauri_export_available() -> bool {
    resolve_invoke().is_ok()
}

/// Resolves `window.__TAURI__.core.invoke` without assuming any level exists.
fn resolve_invoke() -> Result<js_sys::Function, ExportPlatformError> {
    let window = web_sys::window().ok_or(ExportPlatformError::Unavailable)?;
    let tauri = Reflect::get(window.as_ref(), &JsValue::from_str("__TAURI__"))
        .map_err(|_| ExportPlatformError::Unavailable)?;
    let core = Reflect::get(&tauri, &JsValue::from_str("core"))
        .map_err(|_| ExportPlatformError::Unavailable)?;
    let invoke = Reflect::get(&core, &JsValue::from_str("invoke"))
        .map_err(|_| ExportPlatformError::Unavailable)?;
    invoke
        .dyn_into::<js_sys::Function>()
        .map_err(|_| ExportPlatformError::Unavailable)
}

/// Invokes a Tauri `command` with the JSON `payload` and drops the promise.
fn invoke_command(command: &str, payload: &serde_json::Value) -> Result<(), ExportPlatformError> {
    let invoke = resolve_invoke()?;
    let args = js_sys::JSON::parse(&payload.to_string()).map_err(|error| {
        ExportPlatformError::Rejected(format!(
            "could not encode the {command} arguments: {error:?}"
        ))
    })?;
    let _promise = invoke
        .call2(&JsValue::UNDEFINED, &JsValue::from_str(command), &args)
        .map_err(|error| ExportPlatformError::Rejected(format!("{error:?}")))?;
    Ok(())
}

impl ExportPlatform for TauriExportPlatform {
    fn copy_text(&self, text: &str) -> Result<(), ExportPlatformError> {
        invoke_command(CLIPBOARD_COMMAND, &clipboard_payload(text))
    }

    fn download_text(
        &self,
        file_name: &str,
        mime_type: &str,
        text: &str,
    ) -> Result<(), ExportPlatformError> {
        self.download_bytes(file_name, mime_type, text.as_bytes())
    }

    fn download_bytes(
        &self,
        file_name: &str,
        mime_type: &str,
        bytes: &[u8],
    ) -> Result<(), ExportPlatformError> {
        let payload = save_text_file_payload(file_name, mime_type, bytes)?;
        invoke_command(SAVE_TEXT_FILE_COMMAND, &payload)
    }

    fn print_html(&self, html: &str) -> Result<(), ExportPlatformError> {
        invoke_command(PRINT_HTML_COMMAND, &print_html_payload(html))
    }
}
