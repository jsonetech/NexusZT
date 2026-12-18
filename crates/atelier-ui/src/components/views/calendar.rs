//! Calendar view.
//!
//! Events are read and replaced as a whole collection through [`ApiClient`]
//! (`GET`/`PUT /api/atelier/freelancer/calendar`). Creating, toggling the
//! completion flag, and deleting event entries all edit the loaded list and
//! save it back.

use atelier_core::model::freelancer::{CalendarEventItem, CalendarEventType};
use leptos::prelude::*;

use crate::api::{use_api_client, SharedApiClient};
use crate::components::views::{
    load_message, next_id, select_field, text_field, today_iso, ViewHeader,
};
use crate::store::{use_studio_store, StudioStore};

const EVENT_TYPES: [(CalendarEventType, &str); 4] = [
    (CalendarEventType::Meeting, "Meeting"),
    (CalendarEventType::Deadline, "Deadline"),
    (CalendarEventType::Launch, "Launch"),
    (CalendarEventType::Invoice, "Invoice"),
];

fn event_type_key(event_type: CalendarEventType) -> &'static str {
    match event_type {
        CalendarEventType::Meeting => "meeting",
        CalendarEventType::Deadline => "deadline",
        CalendarEventType::Launch => "launch",
        CalendarEventType::Invoice => "invoice",
    }
}

fn event_type_label(event_type: CalendarEventType) -> &'static str {
    EVENT_TYPES
        .iter()
        .find(|(value, _)| *value == event_type)
        .map(|(_, label)| *label)
        .unwrap_or("")
}

fn event_type_options() -> Vec<(CalendarEventType, String, &'static str)> {
    EVENT_TYPES
        .into_iter()
        .map(|(event_type, label)| (event_type, event_type_key(event_type).to_string(), label))
        .collect()
}

/// Calendar workspace.
#[component]
pub fn CalendarView() -> impl IntoView {
    let api = use_api_client();
    let store = use_studio_store();
    let version = RwSignal::new(0u32);

    let title = RwSignal::new(String::new());
    let date = RwSignal::new(today_iso());
    let time = RwSignal::new(String::new());
    let client_name = RwSignal::new(String::new());
    let new_type = RwSignal::new(CalendarEventType::Meeting);

    let create_api = api.clone();
    let create_store = store.clone();
    let create = move |_| {
        let mut events = match create_api.calendar() {
            Ok(events) => events,
            Err(error) => {
                create_store.notify(load_message(error));
                return;
            }
        };
        let id = next_id("event", events.iter().map(|event| event.id.clone()));
        events.push(CalendarEventItem {
            id,
            title: title.get(),
            date: date.get(),
            time: time.get(),
            event_type: new_type.get(),
            client_name: client_name.get(),
            completed: false,
        });
        save_calendar(&create_api, version, &create_store, events);
        title.set(String::new());
        time.set(String::new());
        client_name.set(String::new());
    };

    let list_api = api;
    let list_store = store;
    let list = move || {
        let _ = version.get();
        match list_api.calendar() {
            Ok(events) if events.is_empty() => {
                view! { <p class="atelier-empty">"No events scheduled."</p> }.into_any()
            }
            Ok(events) => view! {
                <div class="atelier-grid">
                    {events
                        .into_iter()
                        .map(|event| {
                            event_card(event, list_api.clone(), version, list_store.clone())
                        })
                        .collect_view()}
                </div>
            }
            .into_any(),
            Err(error) => view! { <p class="atelier-empty">{load_message(error)}</p> }.into_any(),
        }
    };

    view! {
        <section class="atelier-view">
            <ViewHeader
                title="Calendar"
                subtitle="Deliveries, meetings, launches, and invoices from the workspace API."
            />

            <div class="atelier-panel">
                <h2>"New event"</h2>
                <div class="atelier-toolbar">
                    {text_field("Title", "text", title)}
                    {text_field("Date", "date", date)}
                    {text_field("Time", "time", time)}
                    {text_field("Client", "text", client_name)}
                    {select_field("Type", new_type, event_type_options())}
                </div>
                <div class="atelier-actions">
                    <button type="button" on:click=create>"Add event"</button>
                </div>
            </div>

            {list}
        </section>
    }
}

fn event_card(
    event: CalendarEventItem,
    api: SharedApiClient,
    version: RwSignal<u32>,
    store: StudioStore,
) -> impl IntoView {
    let id_for_toggle = event.id.clone();
    let id_for_delete = event.id.clone();
    let title = event.title.clone();
    let date = event.date.clone();
    let time = event.time.clone();
    let client = event.client_name.clone();
    let event_type = event_type_label(event.event_type);
    let completed = event.completed;

    let toggle_api = api.clone();
    let toggle_store = store.clone();
    let delete_api = api;
    let delete_store = store;
    view! {
        <article class="atelier-card">
            <div class="atelier-card-meta">
                <span class="atelier-chip">{event_type}</span>
                <span>{format!("{date} · {time}")}</span>
            </div>
            <h3>{title}</h3>
            <div class="atelier-card-meta">
                <span>{client}</span>
            </div>
            <div class="atelier-actions">
                <button
                    type="button"
                    on:click=move |_| {
                        let mut events = match toggle_api.calendar() {
                            Ok(events) => events,
                            Err(error) => {
                                toggle_store.notify(load_message(error));
                                return;
                            }
                        };
                        if let Some(event) = events.iter_mut().find(|event| event.id == id_for_toggle) {
                            event.completed = !event.completed;
                        }
                        save_calendar(&toggle_api, version, &toggle_store, events);
                    }
                >
                    {if completed { "Mark pending" } else { "Mark completed" }}
                </button>
                <button
                    type="button"
                    class="atelier-danger"
                    on:click=move |_| {
                        let mut events = match delete_api.calendar() {
                            Ok(events) => events,
                            Err(error) => {
                                delete_store.notify(load_message(error));
                                return;
                            }
                        };
                        events.retain(|event| event.id != id_for_delete);
                        save_calendar(&delete_api, version, &delete_store, events);
                    }
                >
                    "Delete"
                </button>
            </div>
        </article>
    }
}

fn save_calendar(
    api: &SharedApiClient,
    version: RwSignal<u32>,
    store: &StudioStore,
    events: Vec<CalendarEventItem>,
) {
    match api.save_calendar(events) {
        Ok(()) => {
            version.update(|value| *value += 1);
            store.notify("Calendar saved.");
        }
        Err(error) if error.is_pending() => store.notify("Saving calendar…"),
        Err(error) => store.notify(error.user_message()),
    }
}
