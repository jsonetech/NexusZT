# NEXUS-ZT Desktop shell

Native Windows WebView2 shell for the NEXUS-ZT Gateway, built with Tauri 2.
It serves the Control Center from `../../ui` (`frontendDist`) and supervises the
`nexus-gateway` child process.

This is a separate Cargo workspace from the repository root; run commands from
this directory (`cargo fmt`, `cargo clippy --all-targets`, `cargo test`).

## Atelier export commands

`src/commands.rs` registers three thin commands for the Atelier UI. Call them
from the webview with `window.__TAURI_INTERNALS__.invoke` (or
`@tauri-apps/api/core`'s `invoke` when the JS package is available):

| Command | Arguments (camelCase) | Resolves to | Rejects when |
| --- | --- | --- | --- |
| `atelier_write_clipboard` | `{ text: string }` | `null` | `text` is empty or contains a NUL character |
| `atelier_save_text_file` | `{ fileName: string, mimeType: string, text: string }` | saved path (`string`) or `null` when cancelled | the dialog path cannot be resolved or the file cannot be written |
| `atelier_print_html` | `{ html: string }` | `null` | the webview rejects the injected print script |

Behavior notes:

- `atelier_save_text_file` opens the native save dialog (title "Save Atelier
  export", default name `fileName`, filter derived from `mimeType`). When the
  chosen path has no extension, the extension from `fileName` (or from
  `mimeType`) is appended; an extension the user typed is kept.
- `atelier_print_html` renders the HTML in an off-screen sandboxed frame
  (`allow-same-origin allow-modals`, no scripts) and calls the native print
  dialog on it. The frame is removed after `afterprint`.
- Errors are plain strings safe to show to the user.

The Atelier bundle itself (`ui/atelier/`) is out of scope here: this shell only
exposes the commands, and the JS bridge object that calls them belongs to the
Atelier UI.

## Plugins and permissions

`tauri-plugin-clipboard-manager` and `tauri-plugin-dialog` are the official
Tauri 2 plugins for these actions. `capabilities/default.json` grants the
minimal set they need from the webview:

- `clipboard-manager:allow-write-text`
- `dialog:allow-save`

Files are written by the Rust command with `std::fs`, so `tauri-plugin-fs` is
not registered and no filesystem permission is granted to the webview.
