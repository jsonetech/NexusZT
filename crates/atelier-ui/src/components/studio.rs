//! Minimal studio workspace: product list, style list, token inspector, preview.

use atelier_core::{js_number, TextEffectPreset};
use leptos::prelude::*;

use crate::store::use_studio_store;

const TEXT_EFFECTS: [(TextEffectPreset, &str); 6] = [
    (TextEffectPreset::None, "None"),
    (TextEffectPreset::Shadow3d, "Shadow 3D"),
    (TextEffectPreset::Outline, "Outline"),
    (TextEffectPreset::Arch, "Arch"),
    (TextEffectPreset::DoubleLayer, "Double layer"),
    (TextEffectPreset::Metallic, "Metallic"),
];

/// Studio view of the shell.
#[component]
pub fn StudioWorkspace() -> impl IntoView {
    view! {
        <section class="atelier-studio">
            <ProductList />
            <StyleList />
            <ResourceCatalogPanel />
            <TokenInspector />
            <LivePreview />
        </section>
    }
}

#[component]
fn ProductList() -> impl IntoView {
    let store = use_studio_store();
    let products = store.products().to_vec();
    let list = if products.is_empty() {
        view! { <p class="atelier-empty">"No catalog is loaded."</p> }.into_any()
    } else {
        products
            .into_iter()
            .map(|product| {
                view! {
                    <SelectionButton
                        id=product.id
                        label=product.title
                        target=SelectionTarget::Product
                    />
                }
            })
            .collect_view()
            .into_any()
    };
    view! {
        <aside class="atelier-panel">
            <h2>"Products"</h2>
            {list}
        </aside>
    }
}

#[component]
fn StyleList() -> impl IntoView {
    let store = use_studio_store();
    let styles = store.styles().to_vec();
    let list = if styles.is_empty() {
        view! { <p class="atelier-empty">"No styles are loaded."</p> }.into_any()
    } else {
        styles
            .into_iter()
            .map(|style| {
                view! {
                    <SelectionButton
                        id=style.id
                        label=style.name
                        target=SelectionTarget::Style
                    />
                }
            })
            .collect_view()
            .into_any()
    };
    view! {
        <aside class="atelier-panel">
            <h2>"Styles"</h2>
            {list}
        </aside>
    }
}

/// Themes and patterns loaded from the design-system catalog source.
#[component]
fn ResourceCatalogPanel() -> impl IntoView {
    let store = use_studio_store();
    view! {
        <section class="atelier-panel">
            <h2>"Resource catalog"</h2>
            {move || {
                if let Some(error) = store.catalog_error.get() {
                    return view! { <p class="atelier-empty">{error}</p> }.into_any();
                }
                match store.resource_catalog.get() {
                    Some(catalog)
                        if !catalog.themes.is_empty() || !catalog.patterns.is_empty() =>
                    {
                        let themes = catalog
                            .themes
                            .into_iter()
                            .map(|theme| {
                                let active = theme.id == store.selected_theme_id.get();
                                let class = if active {
                                    "atelier-list-item is-active"
                                } else {
                                    "atelier-list-item"
                                };
                                view! { <div class=class>{theme.title}</div> }
                            })
                            .collect_view();
                        let patterns = catalog
                            .patterns
                            .into_iter()
                            .map(|pattern| {
                                let active = pattern.id == store.selected_pattern_id.get();
                                let class = if active {
                                    "atelier-list-item is-active"
                                } else {
                                    "atelier-list-item"
                                };
                                view! { <div class=class>{pattern.name}</div> }
                            })
                            .collect_view();
                        view! { <div class="atelier-list">{themes}{patterns}</div> }.into_any()
                    }
                    _ => view! {
                        <p class="atelier-empty">"No resource catalog is loaded."</p>
                    }
                    .into_any(),
                }
            }}
        </section>
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SelectionTarget {
    Product,
    Style,
}

#[component]
fn SelectionButton(id: String, label: String, target: SelectionTarget) -> impl IntoView {
    let store = use_studio_store();
    let class_store = store.clone();
    let click_store = store;
    let class_id = id.clone();
    view! {
        <div class="atelier-list">
            <button
                type="button"
                class=move || {
                    let selected = match target {
                        SelectionTarget::Product => class_store.selected_product_id.get(),
                        SelectionTarget::Style => class_store.selected_style_id.get(),
                    };
                    if selected == class_id {
                        "atelier-list-item is-active"
                    } else {
                        "atelier-list-item"
                    }
                }
                on:click=move |_| match target {
                    SelectionTarget::Product => click_store.selected_product_id.set(id.clone()),
                    SelectionTarget::Style => click_store.selected_style_id.set(id.clone()),
                }
            >
                {label}
            </button>
        </div>
    }
}

#[component]
fn TokenInspector() -> impl IntoView {
    let store = use_studio_store();
    view! {
        <section class="atelier-panel">
            <h2>"Tokens"</h2>
            {move || match store.resolved_tokens() {
                Some(tokens) => {
                    view! {
                        <dl class="atelier-token-list">
                            <dt>"bg"</dt>
                            <dd>{tokens.bg}</dd>
                            <dt>"surface"</dt>
                            <dd>{tokens.surface}</dd>
                            <dt>"text"</dt>
                            <dd>{tokens.text}</dd>
                            <dt>"accent"</dt>
                            <dd>{tokens.accent}</dd>
                            <dt>"secondary"</dt>
                            <dd>{tokens.accent_secondary}</dd>
                            <dt>"radius"</dt>
                            <dd>{format!("{}px", js_number(tokens.radius_px))}</dd>
                            <dt>"display font"</dt>
                            <dd>{tokens.display_font}</dd>
                        </dl>
                    }
                        .into_any()
                }
                None => view! { <p class="atelier-empty">"No style selected."</p> }.into_any(),
            }}
        </section>
    }
}

#[component]
fn LivePreview() -> impl IntoView {
    let store = use_studio_store();
    let controls_store = store.clone();
    view! {
        <section class="atelier-panel">
            <h2>"Live preview"</h2>
            {move || match store.resolved_tokens() {
                Some(tokens) => {
                    let accent = tokens.accent.clone();
                    let surface_style = format!(
                        "background:{}; color:{}; border:{}px solid {}; border-radius:{}px; \
                         font-family:'{}', sans-serif; padding:24px;",
                        tokens.bg,
                        tokens.text,
                        js_number(tokens.border_width_px),
                        tokens.border_color,
                        js_number(tokens.radius_px),
                        tokens.display_font,
                    );
                    let accent_style = format!("color:{accent};");
                    let product_title = store
                        .active_product()
                        .map(|product| product.title)
                        .unwrap_or_else(|| "No product selected".to_string());
                    let style_name = store
                        .active_style()
                        .map(|style| style.name)
                        .unwrap_or_else(|| "No style selected".to_string());
                    view! {
                        <div class="atelier-preview-surface" style=surface_style>
                            <p class="atelier-preview-badge">{product_title}</p>
                            <h3 style=accent_style>{style_name}</h3>
                            <p>{format!(
                                "Accent {accent} · Secondary {}",
                                tokens.accent_secondary,
                            )}</p>
                        </div>
                    }
                        .into_any()
                }
                None => view! { <p class="atelier-empty">"No catalog is loaded."</p> }.into_any(),
            }}

            <label class="atelier-control">
                "Tracking"
                <input
                    type="range"
                    min="-0.1"
                    max="0.1"
                    step="0.005"
                    prop:value=move || controls_store.text_tracking.get().to_string()
                    on:input=move |event| {
                        if let Ok(value) = event_target_value(&event).parse::<f64>() {
                            controls_store.text_tracking.set(value);
                        }
                    }
                />
            </label>

            <div class="atelier-list">
                {TEXT_EFFECTS
                    .into_iter()
                    .map(|(effect, label)| {
                        let class_store = controls_store.clone();
                        let click_store = controls_store.clone();
                        view! {
                            <button
                                type="button"
                                class=move || {
                                    if class_store.text_effect.get() == effect {
                                        "atelier-list-item is-active"
                                    } else {
                                        "atelier-list-item"
                                    }
                                }
                                on:click=move |_| click_store.text_effect.set(effect)
                            >
                                {label}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
        </section>
    }
}
