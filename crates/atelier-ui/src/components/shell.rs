//! Application shell: header navigation, workspace outlet, export drawer, toast.
//!
//! Navigation is signal-driven over [`WorkspaceView`], mirroring the Angular
//! shell; no router is involved yet.

use atelier_core::WorkspaceView;
use leptos::prelude::*;

use crate::api::{default_api_client, provide_api_client, SharedApiClient};
use crate::catalog::use_catalog_source;
use crate::components::export_drawer::ExportDrawer;
use crate::components::studio::StudioWorkspace;
use crate::components::views::{
    calendar::CalendarView, catalog::CatalogView, crm::CrmView, growth::GrowthView,
    habits::HabitsView, kanban::KanbanView, library::LibraryView, matrix::MatrixView,
    styles::StylesView,
};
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
/// `store`, `api_client`, and `export_platform` are optional so server
/// composition and tests can inject their own. When no store is injected, one
/// is built from the [`CatalogSource`](crate::catalog::CatalogSource) in
/// context, or left explicitly empty when no source was provided; sample data
/// is never a production default. When no API client is injected, the default
/// of the current render mode is used (see
/// [`default_api_client`](crate::api::default_api_client)).
#[component]
pub fn AppShell(
    #[prop(optional)] store: Option<StudioStore>,
    #[prop(optional)] api_client: Option<SharedApiClient>,
    #[prop(optional)] export_platform: Option<SharedExportPlatform>,
) -> impl IntoView {
    let store = store.unwrap_or_else(|| match use_catalog_source() {
        Some(source) => StudioStore::with_catalog(source.as_ref()),
        None => StudioStore::empty(),
    });
    provide_studio_store(store.clone());
    provide_api_client(api_client.unwrap_or_else(default_api_client));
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
///
/// Navigation is a signal read, so every view is reachable without a router.
#[component]
pub fn WorkspaceOutlet() -> impl IntoView {
    let store = use_studio_store();
    view! {
        {move || match store.active_view.get() {
            WorkspaceView::Studio => view! { <StudioWorkspace /> }.into_any(),
            WorkspaceView::Catalog => view! { <CatalogView /> }.into_any(),
            WorkspaceView::Styles => view! { <StylesView /> }.into_any(),
            WorkspaceView::Matrix => view! { <MatrixView /> }.into_any(),
            WorkspaceView::Growth => view! { <GrowthView /> }.into_any(),
            WorkspaceView::Library => view! { <LibraryView /> }.into_any(),
            WorkspaceView::Crm => view! { <CrmView /> }.into_any(),
            WorkspaceView::Kanban => view! { <KanbanView /> }.into_any(),
            WorkspaceView::Habits => view! { <HabitsView /> }.into_any(),
            WorkspaceView::Calendar => view! { <CalendarView /> }.into_any(),
        }}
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
.atelier-view { display: flex; flex-direction: column; gap: 16px; padding: 24px; }
.atelier-view-header h1 { margin: 0; font-size: 24px; }
.atelier-view-header p { margin: 4px 0 0; color: #9198a8; font-size: 13px; }
.atelier-split {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
    gap: 16px;
    align-items: start;
}
.atelier-section { display: flex; flex-direction: column; gap: 10px; }
.atelier-section h2 { margin: 0; font-size: 14px; color: #e6e8ee; }
.atelier-toolbar { display: flex; flex-wrap: wrap; gap: 8px; align-items: end; }
.atelier-inline { display: flex; gap: 6px; flex-wrap: wrap; align-items: center; }
.atelier-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
    gap: 12px;
}
.atelier-columns {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
    gap: 12px;
    align-items: start;
}
.atelier-card {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px;
    text-align: left;
    background: #11141b;
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 10px;
    color: #e6e8ee;
    font: inherit;
}
.atelier-card.is-active { border-color: #5e6ad2; }
.atelier-card h3 { margin: 0; font-size: 14px; }
.atelier-card-meta {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    font-size: 11px;
    color: #9198a8;
}
.atelier-chip {
    display: inline-flex;
    align-items: center;
    padding: 2px 8px;
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 999px;
    background: #161a23;
    color: #cbd5e1;
    font-size: 11px;
}
.atelier-chip.is-active { background: #5e6ad2; border-color: #5e6ad2; color: #fff; }
.atelier-field {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 12px;
    color: #9198a8;
}
.atelier-field input,
.atelier-field select,
.atelier-field textarea {
    padding: 6px 8px;
    background: #0b0d11;
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 6px;
    color: #e6e8ee;
    font: inherit;
}
.atelier-field textarea { min-height: 96px; resize: vertical; }
.atelier-toolbar button,
.atelier-actions button,
.atelier-panel > button,
.atelier-inline > button {
    padding: 6px 10px;
    background: #161a23;
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 6px;
    color: #e6e8ee;
    font: inherit;
    font-size: 12px;
    cursor: pointer;
}
.atelier-danger { border-color: rgba(239, 68, 68, 0.4) !important; color: #fca5a5 !important; }
.atelier-kpi-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(140px, 1fr));
    gap: 8px;
}
.atelier-kpi {
    padding: 10px;
    background: #11141b;
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 10px;
    font-size: 12px;
    color: #9198a8;
}
.atelier-kpi strong { display: block; margin-top: 4px; font-size: 20px; color: #eef0f6; }
.atelier-table { width: 100%; border-collapse: collapse; font-size: 12px; }
.atelier-table th,
.atelier-table td {
    padding: 6px 8px;
    text-align: left;
    border-bottom: 1px solid rgba(255, 255, 255, 0.06);
}
.atelier-swatch {
    display: inline-block;
    width: 18px;
    height: 18px;
    border: 1px solid rgba(255, 255, 255, 0.2);
    border-radius: 4px;
}
.atelier-code {
    margin: 0;
    max-height: 240px;
    overflow: auto;
    padding: 12px;
    background: #0b0d11;
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 8px;
    color: #cbd5e1;
    font-family: 'JetBrains Mono', monospace;
    font-size: 12px;
    white-space: pre-wrap;
    word-break: break-word;
}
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
    fn outlet_routes_each_nav_item_to_its_view() {
        for (view, label) in NAV_ITEMS {
            let store = StudioStore::demo();
            store.active_view.set(view);

            let html = render_shell(store);

            for (_, nav_label) in NAV_ITEMS {
                assert!(html.contains(nav_label), "missing nav item {nav_label}");
            }
            if view == WorkspaceView::Studio {
                assert!(html.contains("Live preview"), "studio view not rendered");
            } else {
                assert!(
                    html.contains(&format!("<h1>{label}</h1>")),
                    "missing heading for {label}"
                );
            }
        }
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
