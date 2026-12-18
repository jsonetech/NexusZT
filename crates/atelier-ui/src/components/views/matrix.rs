//! Compatibility matrix, strategic bundles, and license tier view.
//!
//! All three datasets are optional extensions of
//! [`CatalogSource`](crate::catalog::CatalogSource): the design-system HTTP
//! source serves none of them, so each tab keeps an explicit empty state until
//! a host provides data. Nothing is computed or invented here; prices and
//! percentages are rendered exactly as the models carry them.

use atelier_core::model::catalog::{
    CompatibilityMatch, CompatibilityPart, LicenseTier, StrategicBundle,
};
use leptos::prelude::*;

use crate::catalog::use_catalog_source;
use crate::components::views::ViewHeader;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MatrixTab {
    Compatibility,
    Bundles,
    Licensing,
}

const TABS: [(MatrixTab, &str); 3] = [
    (MatrixTab::Compatibility, "Compatibility"),
    (MatrixTab::Bundles, "Bundles"),
    (MatrixTab::Licensing, "Licensing"),
];

fn part_label(part: CompatibilityPart) -> &'static str {
    match part {
        CompatibilityPart::Base => "Base (001-050)",
        CompatibilityPart::Premium => "Premium (051-111)",
        CompatibilityPart::Uht => "UHT (112-161)",
    }
}

/// Matrix workspace.
#[component]
pub fn MatrixView() -> impl IntoView {
    let source = use_catalog_source();
    let matrix = source
        .as_ref()
        .map(|source| source.compatibility_matrix())
        .unwrap_or_default();
    let bundles = source
        .as_ref()
        .map(|source| source.bundles())
        .unwrap_or_default();
    let licenses = source
        .as_ref()
        .map(|source| source.license_tiers())
        .unwrap_or_default();
    let tab = RwSignal::new(MatrixTab::Compatibility);

    view! {
        <section class="atelier-view">
            <ViewHeader
                title="Matrix"
                subtitle="Product-style compatibility, strategic bundles, and license tiers."
            />
            <div class="atelier-inline" role="tablist">
                {TABS
                    .into_iter()
                    .map(|(value, label)| {
                        view! {
                            <button
                                type="button"
                                role="tab"
                                class=move || {
                                    if tab.get() == value { "atelier-chip is-active" } else { "atelier-chip" }
                                }
                                aria-selected=move || (tab.get() == value).to_string()
                                on:click=move |_| tab.set(value)
                            >
                                {label}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>

            {move || match tab.get() {
                MatrixTab::Compatibility => compatibility_panel(matrix.clone()).into_any(),
                MatrixTab::Bundles => bundles_panel(bundles.clone()).into_any(),
                MatrixTab::Licensing => licensing_panel(licenses.clone()).into_any(),
            }}
        </section>
    }
}

fn compatibility_panel(entries: Vec<CompatibilityMatch>) -> AnyView {
    if entries.is_empty() {
        return view! { <p class="atelier-empty">"No compatibility matrix is loaded."</p> }
            .into_any();
    }
    view! {
        <div class="atelier-grid">
            {entries
                .into_iter()
                .map(|entry| {
                    let price_range = entry.price_range.clone();
                    let product_name = entry.product_name.clone();
                    let category = entry.category.clone();
                    let part = part_label(entry.part);
                    let rationale = entry.rationale.clone();
                    let styles = format!(
                        "{} · {} · {}",
                        entry.primary_style_name,
                        entry.secondary_style_name,
                        entry.alternative_style_name,
                    );
                    view! {
                        <article class="atelier-card">
                            <div class="atelier-card-meta">
                                <span>{category}</span>
                                <span>{part}</span>
                                <span>{price_range}</span>
                            </div>
                            <h3>{product_name}</h3>
                            <p class="atelier-empty">{rationale}</p>
                            <div class="atelier-card-meta">
                                <span>{styles}</span>
                            </div>
                        </article>
                    }
                })
                .collect_view()}
        </div>
    }
    .into_any()
}

fn bundles_panel(bundles: Vec<StrategicBundle>) -> AnyView {
    if bundles.is_empty() {
        return view! { <p class="atelier-empty">"No strategic bundles are loaded."</p> }
            .into_any();
    }
    view! {
        <div class="atelier-grid">
            {bundles
                .into_iter()
                .map(|bundle| {
                    let meta = format!(
                        "{} · {} · {}",
                        bundle.id, bundle.category, bundle.tier
                    );
                    let name = bundle.name.clone();
                    let subtitle = bundle.subtitle.clone();
                    let included = bundle.included_products.len();
                    let total = bundle.total_value_eur;
                    let price = bundle.bundle_price_eur;
                    let savings = bundle.savings_percent;
                    let buyer = bundle.buyer_persona.clone();
                    let pain = bundle.pain_solved.clone();
                    let packaging = format!("{:?}", bundle.packaging_tier);
                    view! {
                        <article class="atelier-card">
                            <div class="atelier-card-meta">
                                <span>{meta}</span>
                                <span>{packaging}</span>
                            </div>
                            <h3>{name}</h3>
                            <p class="atelier-empty">{subtitle}</p>
                            <div class="atelier-card-meta">
                                <span>{format!("{included} products")}</span>
                                <span>{format!("value €{total}")}</span>
                                <span>{format!("bundle €{price}")}</span>
                                <span>{format!("saving {savings}%")}</span>
                            </div>
                            <p class="atelier-empty">{buyer}</p>
                            <p class="atelier-empty">{pain}</p>
                        </article>
                    }
                })
                .collect_view()}
        </div>
    }
    .into_any()
}

fn licensing_panel(licenses: Vec<LicenseTier>) -> AnyView {
    if licenses.is_empty() {
        return view! { <p class="atelier-empty">"No license tiers are loaded."</p> }.into_any();
    }
    view! {
        <div class="atelier-grid">
            {licenses
                .into_iter()
                .map(|license| {
                    let name = license.name.clone();
                    let multiplier = license.multiplier;
                    let summary = license.summary.clone();
                    let persona = license.buyer_persona.clone();
                    let permissions = license.permissions.clone();
                    let restrictions = license.restrictions.clone();
                    view! {
                        <article class="atelier-card">
                            <div class="atelier-card-meta">
                                <span>{license.id.clone()}</span>
                                <span>{format!("{multiplier}x")}</span>
                            </div>
                            <h3>{name}</h3>
                            <p class="atelier-empty">{summary}</p>
                            <p class="atelier-empty">{persona}</p>
                            <div>
                                <div class="atelier-card-meta">"Permissions"</div>
                                <ul>
                                    {permissions
                                        .into_iter()
                                        .map(|permission| view! { <li>{permission}</li> })
                                        .collect_view()}
                                </ul>
                            </div>
                            <div>
                                <div class="atelier-card-meta">"Restrictions"</div>
                                {if restrictions.is_empty() {
                                    view! { <p class="atelier-empty">"None."</p> }.into_any()
                                } else {
                                    view! {
                                        <ul>
                                            {restrictions
                                                .into_iter()
                                                .map(|restriction| view! { <li>{restriction}</li> })
                                                .collect_view()}
                                        </ul>
                                    }
                                        .into_any()
                                }}
                            </div>
                        </article>
                    }
                })
                .collect_view()}
        </div>
    }
    .into_any()
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use atelier_core::model::catalog::{
        BundleProductRef, CompatibilityMatch, CompatibilityPart, LicenseTier, PackagingTierId,
        StrategicBundle,
    };
    use leptos::prelude::*;

    use super::{bundles_panel, compatibility_panel, licensing_panel};

    fn render(view: impl FnOnce() -> AnyView) -> String {
        let owner = Owner::new();
        owner.set();
        view().to_html()
    }

    fn compatibility() -> CompatibilityMatch {
        CompatibilityMatch {
            id: "compat-1".to_string(),
            product_name: "Sample compatibility".to_string(),
            price_range: "€100 - €200".to_string(),
            category: "BRANDING".to_string(),
            part: CompatibilityPart::Base,
            primary_style_id: "style-1".to_string(),
            primary_style_name: "Primary".to_string(),
            secondary_style_id: "style-2".to_string(),
            secondary_style_name: "Secondary".to_string(),
            alternative_style_id: "style-3".to_string(),
            alternative_style_name: "Alternative".to_string(),
            rationale: "Fits the brand".to_string(),
            linked_product_id: None,
        }
    }

    fn bundle() -> StrategicBundle {
        StrategicBundle {
            id: "bundle-1".to_string(),
            category: "Launch".to_string(),
            tier: "Vault".to_string(),
            name: "Sample bundle".to_string(),
            subtitle: "Everything to launch".to_string(),
            included_products: vec![BundleProductRef {
                id: "product-1".to_string(),
                name: "Product".to_string(),
                price_eur: 100.0,
            }],
            total_value_eur: 100.0,
            bundle_price_eur: 80.0,
            savings_percent: 20.0,
            buyer_persona: "Creators".to_string(),
            pain_solved: "Launch faster".to_string(),
            recommended_license: "L2".to_string(),
            packaging_tier: PackagingTierId::Vault,
        }
    }

    fn license() -> LicenseTier {
        LicenseTier {
            id: "L1".to_string(),
            name: "Sample license".to_string(),
            multiplier: 1.5,
            summary: "One project".to_string(),
            permissions: vec!["One project".to_string()],
            restrictions: vec!["No resale".to_string()],
            buyer_persona: "Freelancer".to_string(),
        }
    }

    #[test]
    fn empty_panels_keep_their_explicit_empty_states() {
        assert!(render(|| compatibility_panel(Vec::new()))
            .contains("No compatibility matrix is loaded."));
        assert!(render(|| bundles_panel(Vec::new())).contains("No strategic bundles are loaded."));
        assert!(render(|| licensing_panel(Vec::new())).contains("No license tiers are loaded."));
    }

    #[test]
    fn populated_panels_render_the_model_fields() {
        let html = render(|| compatibility_panel(vec![compatibility()]));
        assert!(html.contains("Sample compatibility"));
        assert!(html.contains("Fits the brand"));

        let html = render(|| bundles_panel(vec![bundle()]));
        assert!(html.contains("Sample bundle"));
        assert!(html.contains("saving 20%"));

        let html = render(|| licensing_panel(vec![license()]));
        assert!(html.contains("Sample license"));
        assert!(html.contains("No resale"));
    }
}
