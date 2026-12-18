//! Workspace views of the Atelier shell.
//!
//! Each module renders one [`WorkspaceView`](atelier_core::WorkspaceView) and
//! holds no domain rule: filtering, labels, and selection are forwarded from
//! the models and helpers of `atelier-core`, and data arrives through
//! [`CatalogSource`](crate::catalog::CatalogSource) extensions or the
//! [`ApiClient`](crate::api::ApiClient) port.
//!
//! The helpers below are the shared vocabulary of the views: a heading, a
//! text/select field bound to a signal, the UI-safe rendering of an API error,
//! deterministic identifier creation for new records, and today's ISO date.

pub mod calendar;
pub mod catalog;
pub mod crm;
pub mod growth;
pub mod habits;
pub mod kanban;
pub mod library;
pub mod matrix;
pub mod styles;

use std::time::{SystemTime, UNIX_EPOCH};

use leptos::prelude::*;

use crate::api::ApiError;

/// UI-safe text of a failed API read: a loading hint while pending, the
/// error's own message otherwise.
pub(crate) fn load_message(error: ApiError) -> &'static str {
    if error.is_pending() {
        "Loading…"
    } else {
        error.user_message()
    }
}

/// Next identifier of a collection, as `{prefix}-{n}`.
///
/// The suffix is one past the highest numeric suffix already present, so the
/// result is deterministic and never collides with a seeded record.
pub(crate) fn next_id(prefix: &str, existing: impl IntoIterator<Item = String>) -> String {
    let highest = existing
        .into_iter()
        .filter_map(|id| {
            id.rsplit('-')
                .next()
                .and_then(|suffix| suffix.parse::<u64>().ok())
        })
        .max()
        .unwrap_or(0);
    format!("{prefix}-{}", highest + 1)
}

/// Today's date as `YYYY-MM-DD`, read from the system clock.
///
/// The conversion is pure date arithmetic: no timezone database is involved
/// and the value is UTC, matching the browser's `toISOString().slice(0, 10)`.
pub(crate) fn today_iso() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0);
    iso_date_from_days(seconds / 86_400)
}

/// Converts days since the Unix epoch to an ISO date.
///
/// Howard Hinnant's `civil_from_days` algorithm, valid for the whole
/// proleptic Gregorian calendar.
fn iso_date_from_days(days: i64) -> String {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = if month_prime < 10 {
        month_prime + 3
    } else {
        month_prime - 9
    };
    let year = if month <= 2 { year + 1 } else { year };
    format!("{year:04}-{month:02}-{day:02}")
}

/// Page heading shared by every non-studio view.
#[component]
pub(crate) fn ViewHeader(title: &'static str, subtitle: &'static str) -> impl IntoView {
    view! {
        <header class="atelier-view-header">
            <h1>{title}</h1>
            <p>{subtitle}</p>
        </header>
    }
}

/// Text input bound to `value`.
pub(crate) fn text_field(
    label: &'static str,
    input_type: &'static str,
    value: RwSignal<String>,
) -> impl IntoView {
    view! {
        <label class="atelier-field">
            <span>{label}</span>
            <input
                type=input_type
                prop:value=move || value.get()
                on:input=move |event| value.set(event_target_value(&event))
            />
        </label>
    }
}

/// Select bound to `value`.
///
/// `options` holds the value, the wire key, and the display label of every
/// choice; the key is both the option value and the change-event payload.
pub(crate) fn select_field<T>(
    label: &'static str,
    value: RwSignal<T>,
    options: Vec<(T, String, &'static str)>,
) -> impl IntoView
where
    T: Copy + PartialEq + Send + Sync + 'static,
{
    let options_for_value = options.clone();
    let options_for_change = options.clone();
    view! {
        <label class="atelier-field">
            <span>{label}</span>
            <select
                prop:value=move || {
                    options_for_value
                        .iter()
                        .find(|(option, _, _)| *option == value.get())
                        .map(|(_, key, _)| key.clone())
                        .unwrap_or_default()
                }
                on:change=move |event| {
                    let raw = event_target_value(&event);
                    if let Some((option, _, _)) = options_for_change.iter().find(|(_, key, _)| *key == raw) {
                        value.set(*option);
                    }
                }
            >
                {options
                    .into_iter()
                    .map(|(_, key, label)| view! { <option value=key>{label}</option> })
                    .collect_view()}
            </select>
        </label>
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::{iso_date_from_days, next_id};

    #[test]
    fn next_id_continues_the_highest_numeric_suffix() {
        assert_eq!(next_id("client", Vec::new()), "client-1");
        assert_eq!(
            next_id(
                "client",
                vec![
                    "client-1".to_string(),
                    "client-7".to_string(),
                    "other".to_string()
                ]
            ),
            "client-8"
        );
    }

    #[test]
    fn iso_date_from_days_matches_known_calendar_dates() {
        assert_eq!(iso_date_from_days(0), "1970-01-01");
        assert_eq!(iso_date_from_days(59), "1970-03-01");
        // 2000-02-29 is a leap day of a century year divisible by 400.
        assert_eq!(iso_date_from_days(11_016), "2000-02-29");
    }
}

#[cfg(all(test, feature = "ssr"))]
mod view_tests {
    use std::sync::Arc;

    use atelier_core::model::freelancer::{
        CalendarEventItem, CalendarEventType, ClientContact, ClientStage, HabitCategory, HabitItem,
        KanbanColumnId, KanbanPriority, KanbanTask,
    };
    use atelier_core::model::growth::{GrowthRange, GrowthTrafficQuality};
    use atelier_core::model::studio::{BrandKitDna, SavedStudioProject};
    use atelier_core::ports::{Favorites, GrowthEventInput, GrowthOwnerId, GrowthSite};
    use atelier_core::WorkspaceView;
    use leptos::prelude::*;

    use crate::api::{ApiError, MockApiClient, SharedApiClient};
    use crate::catalog::{provide_catalog_source, StaticCatalogSource};
    use crate::components::shell::AppShell;
    use crate::store::StudioStore;

    /// Renders the shell for `view` with `api` and `catalog` injected.
    fn render_shell(
        view: WorkspaceView,
        api: MockApiClient,
        catalog: StaticCatalogSource,
    ) -> String {
        let owner = Owner::new();
        owner.set();
        provide_catalog_source(Arc::new(catalog));
        let store = StudioStore::empty();
        store.active_view.set(view);
        let api_client: SharedApiClient = Arc::new(api);
        view! { <AppShell store=store api_client=api_client /> }.to_html()
    }

    fn sample_project() -> SavedStudioProject {
        SavedStudioProject {
            id: "project-1".to_string(),
            name: "Launch kit".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
            product_id: "demo-product".to_string(),
            style_id: "demo-style-a".to_string(),
            format: atelier_core::LiveTemplateArchetype::Brandkit,
            marketing_sub_format: None,
            text_effect: None,
            text_tracking: None,
            vector_asset_id: None,
            font_collection_id: None,
            project_notes: None,
            brand_name: "Demo Brand".to_string(),
            badge: "Demo".to_string(),
            headline: "Headline".to_string(),
            subheadline: "Subheadline".to_string(),
            cta_primary: "Primary".to_string(),
            cta_secondary: "Secondary".to_string(),
            author: "Author".to_string(),
            module_titles: vec!["Module".to_string()],
            custom_accent: "#5E6AD2".to_string(),
            custom_radius_px: None,
            checked_qa_ids: vec!["qa-1".to_string()],
        }
    }

    fn sample_brand() -> BrandKitDna {
        BrandKitDna {
            brand_name: "Demo Brand".to_string(),
            tagline: "Tagline".to_string(),
            website_url: "https://example.com".to_string(),
            primary_color: "#5E6AD2".to_string(),
            secondary_color: "#22D3EE".to_string(),
            font_collection_id: "demo-fonts".to_string(),
            vector_asset_id: "demo-emblem".to_string(),
            voice_notes: "Direct.".to_string(),
        }
    }

    fn sample_client() -> ClientContact {
        ClientContact {
            id: "client-1".to_string(),
            name: "Ada".to_string(),
            company: "Analytical Engines".to_string(),
            email: "ada@example.com".to_string(),
            phone: "+34 600 000 000".to_string(),
            stage: ClientStage::Lead,
            deal_value_eur: 1500.0,
            service_interest: "Brand kit".to_string(),
            notes: "First contact.".to_string(),
            last_contact_date: "2026-01-01".to_string(),
        }
    }

    fn sample_task() -> KanbanTask {
        KanbanTask {
            id: "task-1".to_string(),
            title: "Draft the proposal".to_string(),
            description: "Draft".to_string(),
            column_id: KanbanColumnId::Backlog,
            priority: KanbanPriority::Medium,
            client_name: "Ada".to_string(),
            due_date: "2026-01-10".to_string(),
            estimated_hours: 4.0,
        }
    }

    fn sample_habit() -> HabitItem {
        HabitItem {
            id: "habit-1".to_string(),
            title: "Deep work".to_string(),
            category: HabitCategory::DeepWork,
            streak_count: 3.0,
            completed_dates: vec!["2026-01-01".to_string()],
            target_days_per_week: 5.0,
        }
    }

    fn sample_event() -> CalendarEventItem {
        CalendarEventItem {
            id: "event-1".to_string(),
            title: "Kickoff".to_string(),
            date: "2026-01-02".to_string(),
            time: "10:00".to_string(),
            event_type: CalendarEventType::Meeting,
            client_name: "Ada".to_string(),
            completed: false,
        }
    }

    fn sample_site() -> GrowthSite {
        GrowthSite {
            site_id: "atelier-demo".to_string(),
            owner_id: GrowthOwnerId::new("owner").unwrap(),
            label: "Demo site".to_string(),
            created_at: "2026-01-01".to_string(),
        }
    }

    fn sample_report() -> atelier_core::GrowthReportSummary {
        let record = atelier_core::growth::sanitize_event(&GrowthEventInput {
            site_id: "atelier-demo".to_string(),
            event_name: "page_view".to_string(),
            path: "/landing".to_string(),
            ..GrowthEventInput::default()
        })
        .into_record("evt-1".to_string(), "2026-01-01T00:00:00Z".to_string());
        let mut report = atelier_core::growth::aggregate_report(
            &[record],
            "atelier-demo",
            GrowthRange::All,
            GrowthTrafficQuality::All,
        );
        // The view opens on the 7-day filter; the fixed test timestamp is only
        // accepted verbatim by the mock, which serves the stored report as-is.
        report.range = GrowthRange::Days7;
        report
    }

    #[test]
    fn every_view_renders_its_heading_and_empty_state() {
        let cases = [
            (WorkspaceView::Studio, "", "No catalog is loaded."),
            (
                WorkspaceView::Catalog,
                "Catalog",
                "No product catalog is loaded.",
            ),
            (WorkspaceView::Styles, "Styles", "No style atlas is loaded."),
            (
                WorkspaceView::Matrix,
                "Matrix",
                "No compatibility matrix is loaded.",
            ),
            (
                WorkspaceView::Growth,
                "Growth",
                "No growth sites registered.",
            ),
            (WorkspaceView::Library, "Library", "No saved projects."),
            (WorkspaceView::Crm, "CRM", "No clients yet."),
            (WorkspaceView::Kanban, "Kanban", "No tasks."),
            (WorkspaceView::Habits, "Habits", "No habits yet."),
            (WorkspaceView::Calendar, "Calendar", "No events scheduled."),
        ];
        for (view, heading, empty) in cases {
            let html = render_shell(
                view,
                MockApiClient::default(),
                StaticCatalogSource::default(),
            );
            if !heading.is_empty() {
                assert!(
                    html.contains(&format!("<h1>{heading}</h1>")),
                    "missing heading {heading} in {view:?}"
                );
            }
            assert!(
                html.contains(empty),
                "missing empty state `{empty}` in {view:?}"
            );
        }
    }

    #[test]
    fn catalog_backed_views_render_seeded_entries() {
        let catalog = StaticCatalogSource::default()
            .with_products(crate::demo::products())
            .with_styles(crate::demo::styles());
        for (view, expected) in [
            (WorkspaceView::Catalog, "Sample Product (demo)"),
            (WorkspaceView::Styles, "Sample Style A (demo)"),
        ] {
            let html = render_shell(view, MockApiClient::default(), catalog.clone());
            assert!(
                html.contains(expected),
                "{view:?} did not render {expected}"
            );
        }
    }

    #[test]
    fn api_backed_views_render_seeded_entries() {
        fn seeded_api() -> MockApiClient {
            MockApiClient::default()
                .with_project(sample_project())
                .with_brand_dna(sample_brand())
                .with_favorites(Favorites {
                    product_ids: vec!["demo-product".to_string()],
                    style_ids: Vec::new(),
                })
                .with_clients(vec![sample_client()])
                .with_tasks(vec![sample_task()])
                .with_habits(vec![sample_habit()])
                .with_calendar(vec![sample_event()])
                .with_site(sample_site())
                .with_report(sample_report())
        }
        for (view, expected) in [
            (WorkspaceView::Library, "Launch kit"),
            (WorkspaceView::Crm, "Ada"),
            (WorkspaceView::Kanban, "Draft the proposal"),
            (WorkspaceView::Habits, "Deep work"),
            (WorkspaceView::Calendar, "Kickoff"),
            (WorkspaceView::Growth, "UTM campaigns"),
        ] {
            let html = render_shell(view, seeded_api(), StaticCatalogSource::default());
            assert!(
                html.contains(expected),
                "{view:?} did not render {expected}"
            );
        }
    }

    #[test]
    fn api_errors_render_ui_safe_messages() {
        let api = MockApiClient::default().with_failure("list_projects", ApiError::Status);
        let html = render_shell(WorkspaceView::Library, api, StaticCatalogSource::default());
        assert!(html.contains(ApiError::Status.user_message()));
        // The raw server-side detail never crosses the API boundary.
        assert!(!html.contains("storage unavailable"));
        assert!(!html.contains("project not found"));
    }

    #[test]
    fn empty_views_never_panic_without_a_catalog_source() {
        let owner = Owner::new();
        owner.set();
        let store = StudioStore::empty();
        store.active_view.set(WorkspaceView::Catalog);
        let api_client: SharedApiClient = Arc::new(MockApiClient::default());
        let html = view! { <AppShell store=store api_client=api_client /> }.to_html();
        assert!(html.contains("No product catalog is loaded."));
    }
}
