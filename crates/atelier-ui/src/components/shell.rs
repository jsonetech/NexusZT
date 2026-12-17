//! Application shell: header navigation, workspace outlet, export drawer, toast.
//!
//! Navigation is signal-driven over [`WorkspaceView`], mirroring the Angular
//! shell; no router is involved yet.

use atelier_core::WorkspaceView;
use leptos::prelude::*;

use crate::catalog::use_catalog_source;
use crate::components::export_drawer::ExportDrawer;
use crate::components::studio::StudioWorkspace;
use crate::platform::{default_export_platform, provide_export_platform, SharedExportPlatform};
use crate::store::{provide_studio_store, use_studio_store, StudioStore};

/// Header navigation items, in workspace order.
pub const NAV_ITEMS: [(WorkspaceView, &str); 10] = [
    (WorkspaceView::Studio, "Studio"),
    (WorkspaceView::Catalog, "Catalog"),
    (WorkspaceView::Styles, "Styles"),
    (WorkspaceView::Matrix, "Matrix"),
    (WorkspaceView::Growth, "Growth"),
    (WorkspaceView::Library, "Library"),
    (WorkspaceView::Crm, "CRM"),
    (WorkspaceView::Kanban, "Kanban"),
    (WorkspaceView::Habits, "Habits"),
    (WorkspaceView::Calendar, "Calendar"),
];

/// Display label of a workspace view.
pub fn workspace_view_label(view: WorkspaceView) -> &'static str {
    match view {
        WorkspaceView::Studio => "Studio",
        WorkspaceView::Catalog => "Catalog",
        WorkspaceView::Styles => "Styles",
        WorkspaceView::Matrix => "Matrix",
        WorkspaceView::Growth => "Growth",
        WorkspaceView::Library => "Library",
        WorkspaceView::Crm => "CRM",
        WorkspaceView::Kanban => "Kanban",
        WorkspaceView::Habits => "Habits",
        WorkspaceView::Calendar => "Calendar",
    }
}

/// Root shell component.
///
/// `store` and `export_platform` are optional so server composition and tests
/// can inject their own. When no store is injected, one is built from the
/// [`CatalogSource`](crate::catalog::CatalogSource) in context, or left
/// explicitly empty when no source was provided; sample data is never a
/// production default.
#[component]
pub fn AppShell(
    #[prop(optional)] store: Option<StudioStore>,
    #[prop(optional)] export_platform: Option<SharedExportPlatform>,
) -> impl IntoView {
    let store = store.unwrap_or_else(|| match use_catalog_source() {
        Some(source) => StudioStore::with_catalog(source.as_ref()),
        None => StudioStore::empty(),
    });
    provide_studio_store(store.clone());
    provide_export_platform(export_platform.unwrap_or_else(default_export_platform));

    let mobile_menu_open = RwSignal::new(false);
    let header_store = store.clone();
    let brand_store = store.clone();
    let export_store = store.clone();
    let mobile_store = store.clone();
    let toast_store = store;

    view! {
        <div class="atelier-shell">
            <style>{SHELL_CSS}</style>

            <header class="atelier-header">
                <div class="atelier-brand">
                    <button
                        type="button"
                        class="atelier-icon-button atelier-mobile-only"
                        aria-label="Toggle navigation"
                        on:click=move |_| mobile_menu_open.update(|open| *open = !*open)
                    >
                        {move || if mobile_menu_open.get() { "Close" } else { "Menu" }}
                    </button>
                    <button
                        type="button"
                        class="atelier-brand-button"
                        on:click=move |_| brand_store.active_view.set(WorkspaceView::Studio)
                    >
                        "Atelier Digital"
                    </button>
                </div>

                {nav_list(header_store, "atelier-nav", None)}

                <button
                    type="button"
                    class="atelier-primary"
                    on:click=move |_| export_store.export_open.set(true)
                >
                    "Export"
                </button>
            </header>

            <Show when=move || mobile_menu_open.get() fallback=|| "">
                {nav_list(
                    mobile_store.clone(),
                    "atelier-mobile-nav",
                    Some(mobile_menu_open),
                )}
            </Show>

            <main class="atelier-main">
                <WorkspaceOutlet />
            </main>

            <ExportDrawer />

            <Show when=move || toast_store.toast.get().is_some() fallback=|| "">
                <div class="atelier-toast" role="status">
                    {move || toast_store.toast.get().unwrap_or_default()}
                </div>
            </Show>
        </div>
    }
}

fn nav_list(
    store: StudioStore,
    class: &'static str,
    close_menu: Option<RwSignal<bool>>,
) -> impl IntoView {
    let items = NAV_ITEMS
        .into_iter()
        .map(|(view, label)| {
            let store = store.clone();
            view! {
                <button
                    type="button"
                    class=move || {
                        if store.active_view.get() == view {
                            "atelier-nav-item is-active"
                        } else {
                            "atelier-nav-item"
                        }
                    }
                    on:click=move |_| {
                        store.active_view.set(view);
                        if let Some(menu) = close_menu {
                            menu.set(false);
                        }
                    }
                >
                    {label}
                </button>
            }
        })
        .collect_view();
    view! {
        <nav class=class aria-label="Workspace views">
            {items}
        </nav>
    }
}

/// Renders the active workspace view.
#[component]
pub fn WorkspaceOutlet() -> impl IntoView {
    let store = use_studio_store();
    view! {
        {move || match store.active_view.get() {
            WorkspaceView::Studio => view! { <StudioWorkspace /> }.into_any(),
            other => view! { <PlaceholderPanel name=workspace_view_label(other) /> }.into_any(),
        }}
    }
}

#[component]
fn PlaceholderPanel(#[prop(into)] name: String) -> impl IntoView {
    let body = format!("The {name} workspace is not implemented yet.");
    view! {
        <section class="atelier-placeholder">
            <h1>{name}</h1>
            <p>{body}</p>
        </section>
    }
}

const SHELL_CSS: &str = r#"
:root {
    color-scheme: dark;
    font-family: 'Inter', system-ui, sans-serif;
}
.atelier-shell {
    min-height: 100vh;
    display: flex;
    flex-direction: column;
    background: #0b0d11;
    color: #eef0f6;
}
.atelier-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 24px;
    padding: 0 24px;
    height: 64px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
    background: rgba(11, 13, 17, 0.95);
}
.atelier-brand { display: flex; align-items: center; gap: 12px; }
.atelier-brand-button {
    background: none;
    border: 0;
    color: #fff;
    font: inherit;
    font-weight: 700;
    cursor: pointer;
}
.atelier-nav { display: flex; align-items: center; gap: 20px; flex-wrap: wrap; }
.atelier-nav-item {
    background: none;
    border: 0;
    border-bottom: 2px solid transparent;
    color: #9198a8;
    font: inherit;
    font-size: 14px;
    padding: 4px 0;
    cursor: pointer;
}
.atelier-nav-item.is-active { color: #fff; border-bottom-color: #5e6ad2; }
.atelier-primary {
    background: #5e6ad2;
    color: #fff;
    border: 0;
    border-radius: 8px;
    padding: 8px 16px;
    font: inherit;
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
}
.atelier-icon-button {
    background: none;
    border: 0;
    color: #9198a8;
    font: inherit;
    cursor: pointer;
}
.atelier-mobile-only { display: none; }
.atelier-mobile-nav {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 12px 16px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
    background: #11141b;
}
.atelier-main { flex: 1; }
.atelier-studio {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
    gap: 16px;
    padding: 24px;
}
.atelier-panel {
    background: #11141b;
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 12px;
    padding: 16px;
}
.atelier-panel h2 {
    margin: 0 0 12px;
    font-size: 12px;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: #9198a8;
}
.atelier-list { display: flex; flex-direction: column; gap: 6px; }
.atelier-list-item {
    text-align: left;
    background: #161a23;
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 8px;
    color: #e6e8ee;
    padding: 8px 10px;
    font: inherit;
    font-size: 13px;
    cursor: pointer;
}
.atelier-list-item.is-active { border-color: #5e6ad2; color: #fff; }
.atelier-empty { color: #9198a8; font-size: 13px; }
.atelier-token-list {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: 4px 12px;
    margin: 0;
    font-family: 'JetBrains Mono', monospace;
    font-size: 12px;
}
.atelier-token-list dt { color: #9198a8; }
.atelier-token-list dd { margin: 0; }
.atelier-preview-surface { min-height: 160px; }
.atelier-preview-badge {
    margin: 0 0 8px;
    font-size: 11px;
    letter-spacing: 0.08em;
    text-transform: uppercase;
}
.atelier-placeholder { padding: 48px 24px; }
.atelier-placeholder h1 { margin: 0 0 8px; font-size: 24px; }
.atelier-placeholder p { margin: 0; color: #9198a8; }
.atelier-drawer-backdrop {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 16px;
    background: rgba(0, 0, 0, 0.75);
}
.atelier-drawer-backdrop.is-hidden { display: none; }
.atelier-drawer {
    width: min(900px, 100%);
    max-height: 88vh;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    background: #11141b;
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 12px;
}
.atelier-drawer-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 16px 24px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}
.atelier-drawer-header h2 { margin: 0; font-size: 16px; }
.atelier-drawer-tabs {
    display: flex;
    gap: 4px;
    padding: 12px 24px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
    background: #0e1016;
    overflow-x: auto;
}
.atelier-tab {
    background: #161a23;
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 6px;
    color: #9198a8;
    padding: 6px 12px;
    font: inherit;
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    white-space: nowrap;
}
.atelier-tab.is-active { background: #5e6ad2; color: #fff; }
.atelier-drawer-actions {
    display: flex;
    gap: 8px;
    justify-content: flex-end;
    padding: 12px 24px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}
.atelier-drawer-actions button {
    background: #161a23;
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 8px;
    color: #e6e8ee;
    padding: 8px 12px;
    font: inherit;
    font-size: 12px;
    cursor: pointer;
}
.atelier-drawer-output {
    flex: 1;
    margin: 0;
    padding: 24px;
    overflow: auto;
    background: #0b0d11;
    color: #cbd5e1;
    font-family: 'JetBrains Mono', monospace;
    font-size: 12px;
    line-height: 1.6;
    white-space: pre-wrap;
    word-break: break-word;
}
.atelier-toast {
    position: fixed;
    right: 20px;
    bottom: 20px;
    z-index: 50;
    padding: 10px 16px;
    border-radius: 8px;
    background: #161a23;
    border: 1px solid rgba(255, 255, 255, 0.15);
    color: #fff;
    font-size: 12px;
}
@media (max-width: 767px) {
    .atelier-nav { display: none; }
    .atelier-mobile-only { display: inline-flex; }
}
"#;

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use std::sync::Arc;

    use super::{AppShell, NAV_ITEMS};
    use crate::catalog::{provide_catalog_source, StaticCatalogSource};
    use crate::export::{compute_export, ExportTab};
    use crate::store::StudioStore;
    use atelier_core::model::resource::{
        InkCoverageMode, ResourceCatalogPayload, ResourcePatternMeta, ResourceThemeMeta,
    };
    use atelier_core::WorkspaceView;
    use leptos::prelude::*;

    fn sample_catalog() -> ResourceCatalogPayload {
        ResourceCatalogPayload {
            themes: vec![ResourceThemeMeta {
                id: "001".to_string(),
                title: "Base Theme".to_string(),
                contrast_note: "AA".to_string(),
                ink_coverage: InkCoverageMode::Low,
            }],
            patterns: vec![ResourcePatternMeta {
                id: "split".to_string(),
                name: "Split Pattern".to_string(),
                style_hint: "grid".to_string(),
                description: "Two columns".to_string(),
            }],
            core_layers: vec!["reset".to_string()],
        }
    }

    /// Renders the shell under a fresh reactive owner, as the SSR server does.
    fn render_shell(store: StudioStore) -> String {
        let owner = Owner::new();
        owner.set();
        view! { <AppShell store=store /> }.to_html()
    }

    #[test]
    fn shell_renders_nav_studio_panel_and_mounted_export_drawer() {
        let store = StudioStore::demo();
        store.export_open.set(true);

        let html = render_shell(store);

        for (_, label) in NAV_ITEMS {
            assert!(html.contains(label), "missing nav item {label}");
        }
        assert!(html.contains("Sample Product (demo)"));
        assert!(html.contains("Live preview"));
        assert!(html.contains("role=\"dialog\""));
        assert!(html.contains("atelier-drawer-output"));
    }

    #[test]
    fn placeholder_panel_names_the_other_workspaces() {
        let store = StudioStore::demo();
        store.active_view.set(WorkspaceView::Calendar);

        let html = render_shell(store);

        assert!(html.contains("The Calendar workspace is not implemented yet."));
    }

    #[test]
    fn empty_catalog_renders_an_explicit_empty_state() {
        let html = render_shell(StudioStore::empty());

        assert!(html.contains("No catalog is loaded."));
    }

    #[test]
    fn shell_renders_the_catalog_loaded_from_context() {
        let owner = Owner::new();
        owner.set();
        provide_catalog_source(Arc::new(StaticCatalogSource::new(sample_catalog())));

        let html = view! { <AppShell /> }.to_html();

        assert!(html.contains("Resource catalog"));
        assert!(html.contains("Base Theme"));
        assert!(html.contains("Split Pattern"));
        // Products and styles are not part of the resource catalog: the
        // explicit empty state stays visible instead of sample data.
        assert!(html.contains("No catalog is loaded."));
    }

    #[test]
    fn export_drawer_tabs_render_for_a_store_with_a_loaded_catalog() {
        let store = StudioStore::demo();
        store.load_catalog(&StaticCatalogSource::new(sample_catalog()));

        for (tab, _) in ExportTab::ALL {
            let output = compute_export(tab, &store);
            assert!(!output.is_empty(), "tab {tab:?} produced no output");
        }
    }
}
