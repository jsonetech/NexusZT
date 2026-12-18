//! Visual-style atlas view.
//!
//! Styles come from the [`CatalogSource`](crate::catalog::CatalogSource)
//! extension and are grouped by collection. Selecting a specimen opens its
//! detail panel; applying it forwards the identifier to the studio store.
//! Without styles the view keeps an explicit empty state.

use atelier_core::model::catalog::{VisualStyle, VisualStyleCollection};
use atelier_core::WorkspaceView;
use leptos::prelude::*;

use crate::catalog::use_catalog_source;
use crate::components::views::{select_field, ViewHeader};
use crate::store::use_studio_store;

/// Every collection, with its display label.
const COLLECTIONS: [(VisualStyleCollection, &str); 6] = [
    (VisualStyleCollection::Base, "Base (001-050)"),
    (VisualStyleCollection::Premium, "Premium (051-086)"),
    (
        VisualStyleCollection::UhtEntrega1,
        "UHT Entrega 1 (087-111)",
    ),
    (
        VisualStyleCollection::UhtEntrega2,
        "UHT Entrega 2 (112-136)",
    ),
    (
        VisualStyleCollection::UhtEntrega3,
        "UHT Entrega 3 (137-161)",
    ),
    (
        VisualStyleCollection::Serie2Propietaria,
        "Serie II Propietaria",
    ),
];

fn collection_label(collection: VisualStyleCollection) -> &'static str {
    COLLECTIONS
        .iter()
        .find(|(value, _)| *value == collection)
        .map(|(_, label)| *label)
        .unwrap_or("")
}

fn collection_options() -> Vec<(Option<VisualStyleCollection>, String, &'static str)> {
    let mut options = vec![(None, "all".to_string(), "All collections")];
    options.extend(
        COLLECTIONS
            .into_iter()
            .map(|(collection, label)| (Some(collection), label.to_string(), label)),
    );
    options
}

/// Styles workspace.
#[component]
pub fn StylesView() -> impl IntoView {
    let store = use_studio_store();
    let styles = use_catalog_source()
        .map(|source| source.styles())
        .unwrap_or_default();
    let collection = RwSignal::new(None::<VisualStyleCollection>);
    let selected_id = RwSignal::new(
        styles
            .first()
            .map(|style| style.id.clone())
            .unwrap_or_default(),
    );

    let styles_for_gallery = styles.clone();
    let gallery = move || {
        if styles_for_gallery.is_empty() {
            return view! { <p class="atelier-empty">"No style atlas is loaded."</p> }.into_any();
        }
        let filter = collection.get();
        let filtered: Vec<VisualStyle> = styles_for_gallery
            .iter()
            .filter(|style| filter.is_none_or(|filter| style.collection == filter))
            .cloned()
            .collect();
        if filtered.is_empty() {
            return view! { <p class="atelier-empty">"No styles match this collection."</p> }
                .into_any();
        }
        view! {
            <div class="atelier-grid">
                {filtered
                    .into_iter()
                    .map(|style| {
                        let id = style.id.clone();
                        let class_id = id.clone();
                        let tokens = style.tokens.clone();
                        view! {
                            <button
                                type="button"
                                class=move || {
                                    if selected_id.get() == class_id {
                                        "atelier-card is-active"
                                    } else {
                                        "atelier-card"
                                    }
                                }
                                on:click=move |_| selected_id.set(id.clone())
                            >
                                <div class="atelier-card-meta">
                                    <span>{style.code.clone()}</span>
                                    <span>{collection_label(style.collection)}</span>
                                </div>
                                <h3>{style.name.clone()}</h3>
                                <div class="atelier-inline">
                                    <span class="atelier-swatch" style=format!("background:{}", tokens.bg)></span>
                                    <span class="atelier-swatch" style=format!("background:{}", tokens.card)></span>
                                    <span class="atelier-swatch" style=format!("background:{}", tokens.accent)></span>
                                    <span class="atelier-swatch" style=format!("background:{}", tokens.accent_secondary)></span>
                                </div>
                                <div class="atelier-card-meta">
                                    <span>{style.ticket_range.clone()}</span>
                                    <span>{style.exclusivity.clone()}</span>
                                </div>
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
        }
            .into_any()
    };

    let detail = move || {
        let selected = selected_id.get();
        match styles.iter().find(|style| style.id == selected) {
            Some(style) => {
                let id = style.id.clone();
                let style_for_store = style.id.clone();
                view! {
                    <aside class="atelier-panel">
                        <h2>"Style detail"</h2>
                        <h3>{style.name.clone()}</h3>
                        <div class="atelier-card-meta">
                            <span>{style.code.clone()}</span>
                            <span>{collection_label(style.collection)}</span>
                            <span>{style.ticket_range.clone()}</span>
                        </div>
                        <p class="atelier-empty">{style.prompt.clone()}</p>
                        <dl class="atelier-token-list">
                            <dt>"palette"</dt>
                            <dd>{style.msd_specs.palette_note.clone()}</dd>
                            <dt>"typography"</dt>
                            <dd>{style.msd_specs.typography_note.clone()}</dd>
                            <dt>"grid"</dt>
                            <dd>{style.msd_specs.grid_note.clone()}</dd>
                            <dt>"effects"</dt>
                            <dd>{style.msd_specs.effects_note.clone()}</dd>
                            <dt>"bg / card"</dt>
                            <dd>{format!("{} / {}", style.tokens.bg, style.tokens.card)}</dd>
                            <dt>"accent"</dt>
                            <dd>{format!("{} / {}", style.tokens.accent, style.tokens.accent_secondary)}</dd>
                            <dt>"fonts"</dt>
                            <dd>{format!("{} / {}", style.tokens.display_font, style.tokens.body_font)}</dd>
                        </dl>
                        <div class="atelier-actions">
                            <button
                                type="button"
                                on:click=move |_| {
                                    store.selected_style_id.set(style_for_store.clone());
                                    store.active_view.set(WorkspaceView::Studio);
                                }
                            >
                                "Apply in Studio"
                            </button>
                            <span class="atelier-chip">{id}</span>
                        </div>
                    </aside>
                }
                    .into_any()
            }
            None => {
                view! { <p class="atelier-empty">"Select a style to inspect it."</p> }.into_any()
            }
        }
    };

    view! {
        <section class="atelier-view">
            <ViewHeader
                title="Styles"
                subtitle="Visual systems with their tokens, MSD notes, and collection."
            />
            <div class="atelier-toolbar">
                {select_field("Collection", collection, collection_options())}
            </div>
            <div class="atelier-split">
                {gallery}
                {detail}
            </div>
        </section>
    }
}
