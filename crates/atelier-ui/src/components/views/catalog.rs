//! Product catalog view.
//!
//! Products come from the [`CatalogSource`](crate::catalog::CatalogSource)
//! extension: the design-system HTTP source serves none, so the view shows an
//! explicit empty state instead of sample entries. Search, tier, and niche
//! filters only narrow the loaded list; a selected product is forwarded to the
//! studio store.

use atelier_core::model::catalog::{InfoproductTemplate, ProductNiche, ProductTier};
use atelier_core::WorkspaceView;
use leptos::prelude::*;

use crate::catalog::use_catalog_source;
use crate::components::views::{select_field, text_field, ViewHeader};
use crate::store::use_studio_store;

/// Every niche, with its display label.
const NICHES: [(ProductNiche, &str); 7] = [
    (ProductNiche::Consultoria, "Consultoría"),
    (ProductNiche::Branding, "Branding"),
    (ProductNiche::Creadores, "Creadores"),
    (ProductNiche::Educacion, "Educación"),
    (ProductNiche::Finanzas, "Finanzas"),
    (ProductNiche::SaludYCoaching, "Salud y Coaching"),
    (ProductNiche::MarketingYGrowth, "Marketing y Growth"),
];

/// Every tier, with its display label.
const TIERS: [(ProductTier, &str); 7] = [
    (ProductTier::Micro, "Micro"),
    (ProductTier::Low, "Low"),
    (ProductTier::LowMid, "Low-Mid"),
    (ProductTier::Mid, "Mid"),
    (ProductTier::High, "High"),
    (ProductTier::UltraHigh, "Ultra High"),
    (ProductTier::Enterprise, "Enterprise"),
];

fn niche_label(niche: ProductNiche) -> &'static str {
    NICHES
        .iter()
        .find(|(value, _)| *value == niche)
        .map(|(_, label)| *label)
        .unwrap_or("")
}

fn tier_label(tier: ProductTier) -> &'static str {
    TIERS
        .iter()
        .find(|(value, _)| *value == tier)
        .map(|(_, label)| *label)
        .unwrap_or("")
}

fn tier_options() -> Vec<(Option<ProductTier>, String, &'static str)> {
    let mut options = vec![(None, "all".to_string(), "All tiers")];
    options.extend(
        TIERS
            .into_iter()
            .map(|(tier, label)| (Some(tier), label.to_string(), label)),
    );
    options
}

fn niche_options() -> Vec<(Option<ProductNiche>, String, &'static str)> {
    let mut options = vec![(None, "all".to_string(), "All niches")];
    options.extend(
        NICHES
            .into_iter()
            .map(|(niche, label)| (Some(niche), label.to_string(), label)),
    );
    options
}

/// Catalog workspace.
#[component]
pub fn CatalogView() -> impl IntoView {
    let search = RwSignal::new(String::new());
    let tier = RwSignal::new(None::<ProductTier>);
    let niche = RwSignal::new(None::<ProductNiche>);
    let products = use_catalog_source()
        .map(|source| source.products())
        .unwrap_or_default();

    view! {
        <section class="atelier-view">
            <ViewHeader
                title="Catalog"
                subtitle="Infoproduct templates served by the catalog source."
            />
            <div class="atelier-toolbar">
                {text_field("Search", "search", search)}
                {select_field("Tier", tier, tier_options())}
                {select_field("Niche", niche, niche_options())}
            </div>
            {move || {
                if products.is_empty() {
                    return view! { <p class="atelier-empty">"No product catalog is loaded."</p> }
                        .into_any();
                }
                let query = search.get().trim().to_lowercase();
                let tier_filter = tier.get();
                let niche_filter = niche.get();
                let filtered: Vec<InfoproductTemplate> = products
                    .iter()
                    .filter(|product| {
                        if let Some(tier_filter) = tier_filter {
                            if product.tier != tier_filter {
                                return false;
                            }
                        }
                        if let Some(niche_filter) = niche_filter {
                            if product.niche != niche_filter {
                                return false;
                            }
                        }
                        if query.is_empty() {
                            return true;
                        }
                        product.id.to_lowercase().contains(&query)
                            || product.title.to_lowercase().contains(&query)
                            || product.description.to_lowercase().contains(&query)
                    })
                    .cloned()
                    .collect();
                if filtered.is_empty() {
                    view! { <p class="atelier-empty">"No products match these filters."</p> }
                        .into_any()
                } else {
                    view! {
                        <div class="atelier-grid">
                            {filtered.into_iter().map(product_card).collect_view()}
                        </div>
                    }
                        .into_any()
                }
            }}
        </section>
    }
}

fn product_card(product: InfoproductTemplate) -> impl IntoView {
    let store = use_studio_store();
    let id = product.id.clone();
    let id_for_click = id.clone();
    let niche = niche_label(product.niche);
    let tier = tier_label(product.tier);
    let formats = product.formats.join(" / ");
    let price = format!("€{}", product.price_eur);
    let complexity = product.complexity;
    let interactivity = product.interactivity;
    view! {
        <article class="atelier-card">
            <div class="atelier-card-meta">
                <span>{id}</span>
                <span>{niche}</span>
                <span>{tier}</span>
            </div>
            <h3>{product.title.clone()}</h3>
            <p class="atelier-empty">{product.description.clone()}</p>
            <div class="atelier-card-meta">
                <span>{formats}</span>
                <span>{price}</span>
                <span>{format!("Complexity {complexity}")}</span>
                <span>{format!("Interactivity {interactivity}")}</span>
            </div>
            <div class="atelier-actions">
                <button
                    type="button"
                    on:click=move |_| {
                        store.selected_product_id.set(id_for_click.clone());
                        store.active_view.set(WorkspaceView::Studio);
                    }
                >
                    "Open in Studio"
                </button>
            </div>
        </article>
    }
}
