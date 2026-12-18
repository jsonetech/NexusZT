//! First-party growth view.
//!
//! Sites, reports, and destructive actions all go through [`ApiClient`]: the
//! view lists and registers sites, aggregates the report of the selected site
//! for a range and quality filter, and clears stored events only after an
//! explicit confirmation. Every aggregate and classification comes from the
//! server report; the view only formats it.

use atelier_core::model::growth::{
    GrowthCountItem, GrowthRange, GrowthReportSummary, GrowthTrafficQuality, GrowthUtmRow,
    GrowthWebmasterIssue,
};
use leptos::prelude::*;

use crate::api::{use_api_client, SharedApiClient};
use crate::components::views::{load_message, text_field, ViewHeader};
use crate::store::use_studio_store;

const RANGES: [(GrowthRange, &str); 4] = [
    (GrowthRange::Hours24, "24h"),
    (GrowthRange::Days7, "7d"),
    (GrowthRange::Days30, "30d"),
    (GrowthRange::All, "All"),
];

const QUALITIES: [(GrowthTrafficQuality, &str); 3] = [
    (GrowthTrafficQuality::All, "All traffic"),
    (GrowthTrafficQuality::Human, "Human"),
    (GrowthTrafficQuality::Bot, "Bot"),
];

/// Growth workspace.
#[component]
pub fn GrowthView() -> impl IntoView {
    let api = use_api_client();
    let store = use_studio_store();
    let version = RwSignal::new(0u32);
    // Preselect the first site so an already-populated workspace shows its
    // report immediately; a pending browser load leaves it empty until a click.
    let initial_site = api
        .growth_sites()
        .ok()
        .and_then(|sites| sites.first().map(|site| site.site_id.clone()))
        .unwrap_or_default();
    let selected_site = RwSignal::new(initial_site);
    let range = RwSignal::new(GrowthRange::Days7);
    let quality = RwSignal::new(GrowthTrafficQuality::All);
    let new_site_id = RwSignal::new(String::new());
    let new_label = RwSignal::new(String::new());
    let confirm_clear = RwSignal::new(false);

    let register_api = api.clone();
    let register_store = store.clone();
    let register = move |_| {
        let site_id = new_site_id.get();
        let label = new_label.get();
        if site_id.trim().is_empty() {
            register_store.notify("Enter a site identifier.");
            return;
        }
        match register_api.register_growth_site(&site_id, &label) {
            Ok(()) => {
                selected_site.set(site_id.trim().to_string());
                new_site_id.set(String::new());
                new_label.set(String::new());
                version.update(|value| *value += 1);
                register_store.notify("Growth site registered.");
            }
            Err(error) if error.is_pending() => register_store.notify("Registering the site…"),
            Err(error) => register_store.notify(error.user_message()),
        }
    };

    let clear_api = api.clone();
    let clear_store = store.clone();
    let clear = move |_| {
        let site = selected_site.get();
        if site.is_empty() {
            clear_store.notify("Select a site first.");
            return;
        }
        match clear_api.clear_growth_events(&site) {
            Ok(()) => {
                confirm_clear.set(false);
                version.update(|value| *value += 1);
                clear_store.notify("Growth events cleared.");
            }
            Err(error) if error.is_pending() => clear_store.notify("Clearing events…"),
            Err(error) => clear_store.notify(error.user_message()),
        }
    };
    let clear_for_confirm = clear.clone();

    let sites = site_list(api.clone(), version, selected_site);
    let report = report_panel(api, version, selected_site, range, quality);

    view! {
        <section class="atelier-view">
            <ViewHeader
                title="Growth"
                subtitle="First-party analytics: sites, traffic quality, and conversion."
            />

            <div class="atelier-split">
                <aside class="atelier-panel">
                    <h2>"Sites"</h2>
                    {sites}
                    <div class="atelier-toolbar">
                        {text_field("Site id", "text", new_site_id)}
                        {text_field("Label", "text", new_label)}
                        <button type="button" on:click=register>"Register site"</button>
                    </div>
                </aside>

                <div class="atelier-section">
                    <div class="atelier-toolbar">
                        <div class="atelier-inline">
                            {RANGES
                                .into_iter()
                                .map(|(value, label)| {
                                    view! {
                                        <button
                                            type="button"
                                            class=move || {
                                                if range.get() == value { "atelier-chip is-active" } else { "atelier-chip" }
                                            }
                                            on:click=move |_| range.set(value)
                                        >
                                            {label}
                                        </button>
                                    }
                                })
                                .collect_view()}
                        </div>
                        <div class="atelier-inline">
                            {QUALITIES
                                .into_iter()
                                .map(|(value, label)| {
                                    view! {
                                        <button
                                            type="button"
                                            class=move || {
                                                if quality.get() == value { "atelier-chip is-active" } else { "atelier-chip" }
                                            }
                                            on:click=move |_| quality.set(value)
                                        >
                                            {label}
                                        </button>
                                    }
                                })
                                .collect_view()}
                        </div>
                    </div>

                    <div class="atelier-inline">
                        {move || {
                            if confirm_clear.get() {
                                view! {
                                    <span>"Clear every stored event of this site? This cannot be undone."</span>
                                    <button
                                        type="button"
                                        class="atelier-danger"
                                        on:click=clear_for_confirm.clone()
                                    >
                                        "Confirm clear"
                                    </button>
                                    <button type="button" on:click=move |_| confirm_clear.set(false)>
                                        "Cancel"
                                    </button>
                                }
                                    .into_any()
                            } else {
                                view! {
                                    <button type="button" on:click=move |_| confirm_clear.set(true)>
                                        "Clear events"
                                    </button>
                                }
                                    .into_any()
                            }
                        }}
                    </div>

                    {report}
                </div>
            </div>
        </section>
    }
}

fn site_list(
    api: SharedApiClient,
    version: RwSignal<u32>,
    selected_site: RwSignal<String>,
) -> impl IntoView {
    move || {
        let _ = version.get();
        match api.growth_sites() {
            Ok(sites) if sites.is_empty() => {
                view! { <p class="atelier-empty">"No growth sites registered."</p> }.into_any()
            }
            Ok(sites) => view! {
                <div class="atelier-list">
                    {sites
                        .into_iter()
                        .map(|site| {
                            let id = site.site_id.clone();
                            let id_for_class = site.site_id.clone();
                            let id_for_click = site.site_id.clone();
                            let label = if site.label.is_empty() {
                                site.site_id.clone()
                            } else {
                                site.label.clone()
                            };
                            view! {
                                <button
                                    type="button"
                                    class=move || {
                                        if selected_site.get() == id_for_class {
                                            "atelier-list-item is-active"
                                        } else {
                                            "atelier-list-item"
                                        }
                                    }
                                    on:click=move |_| selected_site.set(id_for_click.clone())
                                >
                                    {label} " · " {id}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
            }
            .into_any(),
            Err(error) => view! { <p class="atelier-empty">{load_message(error)}</p> }.into_any(),
        }
    }
}

fn report_panel(
    api: SharedApiClient,
    version: RwSignal<u32>,
    selected_site: RwSignal<String>,
    range: RwSignal<GrowthRange>,
    quality: RwSignal<GrowthTrafficQuality>,
) -> impl IntoView {
    move || {
        let _ = version.get();
        let site = selected_site.get();
        let range_value = range.get();
        let quality_value = quality.get();
        if site.is_empty() {
            return view! {
                <p class="atelier-empty">"Select or register a site to see its report."</p>
            }
            .into_any();
        }
        match api.growth_report(&site, range_value, quality_value) {
            Ok(report) => report_body(report).into_any(),
            Err(error) => view! { <p class="atelier-empty">{load_message(error)}</p> }.into_any(),
        }
    }
}

fn report_body(report: GrowthReportSummary) -> impl IntoView {
    let total = report.total_events;
    let human = report.human_events;
    let bot = report.bot_events;
    let paths = report.unique_paths;
    let conversion = report.conversion_rate_pct;
    if total == 0.0 {
        return view! {
            <div class="atelier-empty">
                <p>"No events collected for this site and filter yet."</p>
            </div>
        }
        .into_any();
    }
    let channels = count_list("Channels", report.channels);
    let devices = count_list("Devices", report.devices);
    let browsers = count_list("Browsers", report.browsers);
    let bots = count_list("Bot categories", report.bot_categories);
    let utm = utm_table(report.utm_table);
    let issues = webmaster_issues(report.webmaster_issues);
    view! {
        <div class="atelier-section">
            <div class="atelier-kpi-grid">
                <div class="atelier-kpi"><span>"Events"</span><strong>{total}</strong></div>
                <div class="atelier-kpi"><span>"Human"</span><strong>{human}</strong></div>
                <div class="atelier-kpi"><span>"Bot"</span><strong>{bot}</strong></div>
                <div class="atelier-kpi"><span>"Unique paths"</span><strong>{paths}</strong></div>
                <div class="atelier-kpi">
                    <span>"Conversion"</span>
                    <strong>{format!("{conversion}%")}</strong>
                </div>
            </div>
            <div class="atelier-grid">{channels}{devices}{browsers}{bots}</div>
            <div class="atelier-grid">{utm}{issues}</div>
        </div>
    }
    .into_any()
}

fn count_list(title: &'static str, items: Vec<GrowthCountItem>) -> impl IntoView {
    view! {
        <div class="atelier-card">
            <h3>{title}</h3>
            {if items.is_empty() {
                view! { <p class="atelier-empty">"No data for this filter."</p> }.into_any()
            } else {
                view! {
                    <ul>
                        {items
                            .into_iter()
                            .map(|item| {
                                view! {
                                    <li>{format!("{} · {} ({}%)", item.name, item.count, item.share_pct)}</li>
                                }
                            })
                            .collect_view()}
                    </ul>
                }
                    .into_any()
            }}
        </div>
    }
}

fn utm_table(rows: Vec<GrowthUtmRow>) -> impl IntoView {
    view! {
        <div class="atelier-card">
            <h3>"UTM campaigns"</h3>
            {if rows.is_empty() {
                view! {
                    <p class="atelier-empty">"No UTM-tagged visits registered yet."</p>
                }
                    .into_any()
            } else {
                view! {
                    <table class="atelier-table">
                        <thead>
                            <tr>
                                <th>"Source / medium"</th>
                                <th>"Campaign"</th>
                                <th>"Hits"</th>
                                <th>"Conv."</th>
                            </tr>
                        </thead>
                        <tbody>
                            {rows
                                .into_iter()
                                .map(|row| {
                                    let source = format!("{} / {}", row.source, row.medium);
                                    let conversion = format!("{}%", row.conversion_pct);
                                    view! {
                                        <tr>
                                            <td>{source}</td>
                                            <td>{row.campaign}</td>
                                            <td>{row.hits}</td>
                                            <td>{conversion}</td>
                                        </tr>
                                    }
                                })
                                .collect_view()}
                        </tbody>
                    </table>
                }
                    .into_any()
            }}
        </div>
    }
}

fn webmaster_issues(issues: Vec<GrowthWebmasterIssue>) -> impl IntoView {
    view! {
        <div class="atelier-card">
            <h3>"Webmaster issues"</h3>
            {if issues.is_empty() {
                view! {
                    <p class="atelier-empty">"No HTTP or JavaScript errors detected."</p>
                }
                    .into_any()
            } else {
                view! {
                    <ul>
                        {issues
                            .into_iter()
                            .map(|issue| {
                                view! {
                                    <li>
                                        {format!("HTTP {} · {}", issue.status_code, issue.path)}
                                        " — "
                                        {issue.message}
                                        " ("
                                        {issue.device}
                                        ")"
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                }
                    .into_any()
            }}
        </div>
    }
}
