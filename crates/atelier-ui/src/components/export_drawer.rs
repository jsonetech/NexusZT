//! Always-mounted export drawer with HTML/CSS/JSON/SVG/prompt tabs.
//!
//! The drawer DOM is mounted with the shell and hidden with CSS while
//! `StudioStore::export_open` is false, so opening and closing is a pure class
//! change and no reactive child closure is needed.

use leptos::prelude::*;

use crate::export::{compute_export, ExportOutput, ExportTab};
use crate::platform::use_export_platform;
use crate::store::use_studio_store;

/// Export drawer of the shell.
#[component]
pub fn ExportDrawer() -> impl IntoView {
    let store = use_studio_store();
    let platform = use_export_platform();

    let copy_store = store.clone();
    let copy_platform = platform.clone();
    let on_copy = move |_| {
        let output = compute_export(copy_store.export_tab.get(), &copy_store);
        if output.is_empty() {
            copy_store.notify("Nothing to copy.");
            return;
        }
        match copy_platform.copy_text(output.as_text()) {
            Ok(()) => copy_store.notify("Copied to clipboard."),
            Err(error) => copy_store.notify(format!("Copy failed: {error}")),
        }
    };

    let download_store = store.clone();
    let download_platform = platform;
    let on_download = move |_| {
        let tab = download_store.export_tab.get();
        let output = compute_export(tab, &download_store);
        if output.is_empty() {
            download_store.notify("Nothing to download.");
            return;
        }
        let file_name = format!("atelier-export.{}", tab.extension());
        match download_platform.download_text(&file_name, tab.mime_type(), output.as_text()) {
            Ok(()) => download_store.notify(format!("Downloaded {file_name}.")),
            Err(error) => download_store.notify(format!("Download failed: {error}")),
        }
    };

    let class_store = store.clone();
    let aria_store = store.clone();
    let close_store = store.clone();
    let tabs_store = store.clone();
    let output_store = store;

    view! {
        <div
            class=move || {
                if class_store.export_open.get() {
                    "atelier-drawer-backdrop"
                } else {
                    "atelier-drawer-backdrop is-hidden"
                }
            }
            role="dialog"
            aria-modal="true"
            aria-label="Export"
            aria-hidden=move || (!aria_store.export_open.get()).to_string()
        >
            <div class="atelier-drawer">
                <header class="atelier-drawer-header">
                    <h2>"Export"</h2>
                    <button
                        type="button"
                        aria-label="Close export drawer"
                        on:click=move |_| close_store.export_open.set(false)
                    >
                        "Close"
                    </button>
                </header>

                <div class="atelier-drawer-tabs" role="tablist">
                    {ExportTab::ALL
                        .into_iter()
                        .map(|(tab, label)| {
                            let class_store = tabs_store.clone();
                            let click_store = tabs_store.clone();
                            view! {
                                <button
                                    type="button"
                                    role="tab"
                                    class=move || {
                                        if class_store.export_tab.get() == tab {
                                            "atelier-tab is-active"
                                        } else {
                                            "atelier-tab"
                                        }
                                    }
                                    aria-selected=move || {
                                        (class_store.export_tab.get() == tab).to_string()
                                    }
                                    on:click=move |_| click_store.export_tab.set(tab)
                                >
                                    {label}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>

                <div class="atelier-drawer-actions">
                    <button type="button" on:click=on_copy>
                        "Copy"
                    </button>
                    <button type="button" on:click=on_download>
                        "Download"
                    </button>
                </div>

                <pre class="atelier-drawer-output">
                    {move || match compute_export(output_store.export_tab.get(), &output_store) {
                        ExportOutput::Text(text) => text,
                        ExportOutput::Empty(reason) => reason.to_string(),
                    }}
                </pre>
            </div>
        </div>
    }
}
