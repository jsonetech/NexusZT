//! Thin Tauri adapter for the Atelier export actions.
//!
//! The Atelier bundle reaches these commands through the Tauri IPC bridge:
//!
//! | Command                  | Arguments                          | Resolves to          |
//! | ------------------------ | ---------------------------------- | -------------------- |
//! | `atelier_write_clipboard`| `{ text: string }`                 | `null`               |
//! | `atelier_save_text_file` | `{ fileName, mimeType, text }`      | saved path or `null` |
//! | `atelier_print_html`     | `{ html: string }`                 | `null`               |
//!
//! Rejections are plain strings with a user-safe message. The commands only
//! adapt the platform (clipboard, dialog, webview); they hold no product rules.

use std::path::{Path, PathBuf};

use tauri::{AppHandle, WebviewWindow};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_dialog::DialogExt;

/// Returns the file extension advertised by a MIME type the export drawer can
/// produce. MIME parameters (`; charset=...`) are ignored.
pub(crate) fn mime_extension(mime_type: &str) -> Option<&'static str> {
    let essence = mime_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    match essence.as_str() {
        "text/html" => Some("html"),
        "text/plain" => Some("txt"),
        "text/markdown" => Some("md"),
        "application/json" => Some("json"),
        _ => None,
    }
}

/// Human-readable filter name for the save dialog.
fn mime_filter_name(mime_type: &str) -> &'static str {
    match mime_extension(mime_type) {
        Some("html") => "HTML document",
        Some("txt") => "Text file",
        Some("md") => "Markdown document",
        Some("json") => "JSON document",
        _ => "Export",
    }
}

/// Picks the extension to append when the user removes it from the file name:
/// the one already present in `file_name`, otherwise the MIME type's.
pub(crate) fn default_extension(file_name: &str, mime_type: &str) -> Option<String> {
    let from_name = Path::new(file_name)
        .extension()
        .filter(|extension| !extension.is_empty())
        .map(|extension| extension.to_string_lossy().into_owned());
    from_name.or_else(|| mime_extension(mime_type).map(str::to_owned))
}

/// Appends `extension` only when `path` does not already carry a non-empty one,
/// so a deliberate choice from the user is never overwritten.
pub(crate) fn ensure_extension(path: PathBuf, extension: Option<&str>) -> PathBuf {
    let has_extension = matches!(path.extension(), Some(existing) if !existing.is_empty());
    match extension {
        Some(extension) if !extension.is_empty() && !has_extension => {
            path.with_extension(extension)
        }
        _ => path,
    }
}

/// Rejects clipboard payloads that cannot be copied faithfully: an empty
/// string is a silent no-op copy, and an interior NUL truncates the text in
/// several clipboard consumers.
pub(crate) fn validate_clipboard_text(text: &str) -> Result<&str, String> {
    if text.is_empty() {
        return Err("nothing to copy: the clipboard payload is empty".to_string());
    }
    if text.contains('\0') {
        return Err("the clipboard payload contains a NUL character".to_string());
    }
    Ok(text)
}

/// Builds the script that renders `html` in an off-screen frame and prints it.
///
/// The HTML is embedded as a JSON string literal, so it stays data: quotes,
/// newlines and `</script>` sequences cannot break out of the script. The
/// frame is sandboxed without `allow-scripts`, so the printed document cannot
/// run code in the application origin.
pub(crate) fn print_script(html: &str) -> String {
    let html_literal = serde_json::to_string(html).unwrap_or_else(|_| String::from("\"\""));
    format!(
        r#"(function () {{
  const previous = document.getElementById('atelier-print-frame');
  if (previous) previous.remove();
  const frame = document.createElement('iframe');
  frame.id = 'atelier-print-frame';
  frame.setAttribute('sandbox', 'allow-same-origin allow-modals');
  frame.style.cssText = 'position:fixed;left:-10000px;top:0;width:1024px;height:768px;border:0';
  frame.srcdoc = {html_literal};
  frame.addEventListener('load', function () {{
    const view = frame.contentWindow;
    if (!view) return;
    view.addEventListener('afterprint', function () {{ frame.remove(); }}, {{ once: true }});
    view.focus();
    view.print();
  }}, {{ once: true }});
  document.body.appendChild(frame);
}})();"#
    )
}

/// Copies `text` to the system clipboard.
#[tauri::command]
pub fn atelier_write_clipboard(app: AppHandle, text: String) -> Result<(), String> {
    validate_clipboard_text(&text)?;
    app.clipboard()
        .write_text(text)
        .map_err(|error| error.to_string())
}

/// Opens the native save dialog and writes `text` to the chosen path.
///
/// Resolves to the saved path, or `None` when the user cancels.
#[tauri::command]
pub async fn atelier_save_text_file(
    app: AppHandle,
    window: WebviewWindow,
    file_name: String,
    mime_type: String,
    text: String,
) -> Result<Option<String>, String> {
    let extension = default_extension(&file_name, &mime_type);

    let mut builder = app
        .dialog()
        .file()
        .set_parent(&window)
        .set_title("Save Atelier export")
        .set_file_name(&file_name);
    if let Some(extension) = mime_extension(&mime_type) {
        builder = builder.add_filter(mime_filter_name(&mime_type), &[extension]);
    }

    let Some(chosen) = builder.blocking_save_file() else {
        return Ok(None);
    };
    let path = chosen.into_path().map_err(|error| error.to_string())?;
    let path = ensure_extension(path, extension.as_deref());

    std::fs::write(&path, text.as_bytes())
        .map_err(|error| format!("failed to write {}: {error}", path.display()))?;
    Ok(Some(path.display().to_string()))
}

/// Prints `html` through the native print dialog without leaving the app page.
#[tauri::command]
pub fn atelier_print_html(window: WebviewWindow, html: String) -> Result<(), String> {
    window
        .eval(print_script(&html))
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::{
        default_extension, ensure_extension, mime_extension, print_script, validate_clipboard_text,
    };

    #[test]
    fn mime_extension_maps_export_essences_and_ignores_parameters() {
        assert_eq!(mime_extension("text/html"), Some("html"));
        assert_eq!(mime_extension("text/html; charset=utf-8"), Some("html"));
        assert_eq!(mime_extension("TEXT/PLAIN"), Some("txt"));
        assert_eq!(mime_extension("text/markdown"), Some("md"));
        assert_eq!(mime_extension("application/json"), Some("json"));
        assert_eq!(mime_extension("application/pdf"), None);
        assert_eq!(mime_extension(""), None);
    }

    #[test]
    fn default_extension_prefers_the_requested_file_name() {
        assert_eq!(
            default_extension("atelier-report.html", "text/plain").as_deref(),
            Some("html")
        );
        assert_eq!(
            default_extension("atelier-report", "text/html").as_deref(),
            Some("html")
        );
        assert_eq!(
            default_extension("atelier-report.", "text/html").as_deref(),
            Some("html"),
            "a trailing dot is not a real extension"
        );
        assert_eq!(
            default_extension("atelier-report", "application/octet-stream"),
            None
        );
    }

    #[test]
    fn ensure_extension_only_fills_a_missing_extension() {
        assert_eq!(
            ensure_extension(PathBuf::from("report"), Some("html")),
            PathBuf::from("report.html")
        );
        assert_eq!(
            ensure_extension(PathBuf::from("report.txt"), Some("html")),
            PathBuf::from("report.txt"),
            "a user-chosen extension wins"
        );
        assert_eq!(
            ensure_extension(PathBuf::from("report."), Some("html")),
            PathBuf::from("report.html")
        );
        assert_eq!(
            ensure_extension(PathBuf::from("exports").join("report"), Some("md")),
            PathBuf::from("exports").join("report.md")
        );
        assert_eq!(
            ensure_extension(PathBuf::from("report"), None),
            PathBuf::from("report")
        );
        assert_eq!(
            ensure_extension(PathBuf::from("report"), Some("")),
            PathBuf::from("report")
        );
    }

    #[test]
    fn clipboard_payload_accepts_text_and_rejects_unfaithful_copies() {
        assert_eq!(validate_clipboard_text("hola"), Ok("hola"));
        assert_eq!(
            validate_clipboard_text("multi\nline <b>markup</b>"),
            Ok("multi\nline <b>markup</b>")
        );
        assert!(validate_clipboard_text("").is_err());
        assert!(validate_clipboard_text("a\0b").is_err());
    }

    #[test]
    fn print_script_embeds_html_as_escaped_data() {
        let html = "line1\nline2 \"quoted\" </script><script>alert(1)</script>";
        let script = print_script(html);

        let literal = serde_json::to_string(html).unwrap();
        assert!(
            script.contains(&literal),
            "HTML must be embedded verbatim as a JSON literal"
        );
        assert!(
            !script.contains("line1\nline2"),
            "a raw newline would break out of the script string"
        );
        assert!(script.contains("frame.srcdoc ="));
        assert!(script.contains("allow-modals"));
        assert!(!script.contains("allow-scripts"));
    }
}
