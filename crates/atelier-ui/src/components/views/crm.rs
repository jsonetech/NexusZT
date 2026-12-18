//! CRM view.
//!
//! Clients are read and replaced as a whole collection through [`ApiClient`]
//! (`GET`/`PUT /api/atelier/freelancer/clients`). Stage changes and deletions
//! edit the loaded list and save it back; the view owns no pipeline rule, it
//! only filters by the stage stored in the model.

use atelier_core::model::freelancer::{ClientContact, ClientStage};
use leptos::prelude::*;

use crate::api::{use_api_client, SharedApiClient};
use crate::components::views::{
    load_message, next_id, select_field, text_field, today_iso, ViewHeader,
};
use crate::store::{use_studio_store, StudioStore};

const STAGES: [(ClientStage, &str); 6] = [
    (ClientStage::Lead, "Lead"),
    (ClientStage::Contacted, "Contacted"),
    (ClientStage::Proposal, "Proposal"),
    (ClientStage::Active, "Active"),
    (ClientStage::Completed, "Completed"),
    (ClientStage::Archived, "Archived"),
];

fn stage_key(stage: ClientStage) -> &'static str {
    match stage {
        ClientStage::Lead => "lead",
        ClientStage::Contacted => "contacted",
        ClientStage::Proposal => "proposal",
        ClientStage::Active => "active",
        ClientStage::Completed => "completed",
        ClientStage::Archived => "archived",
    }
}

fn stage_from_key(raw: &str) -> ClientStage {
    match raw {
        "contacted" => ClientStage::Contacted,
        "proposal" => ClientStage::Proposal,
        "active" => ClientStage::Active,
        "completed" => ClientStage::Completed,
        "archived" => ClientStage::Archived,
        _ => ClientStage::Lead,
    }
}

fn stage_options() -> Vec<(ClientStage, String, &'static str)> {
    STAGES
        .into_iter()
        .map(|(stage, label)| (stage, stage_key(stage).to_string(), label))
        .collect()
}

/// CRM workspace.
#[component]
pub fn CrmView() -> impl IntoView {
    let api = use_api_client();
    let store = use_studio_store();
    let version = RwSignal::new(0u32);
    let filter = RwSignal::new("all".to_string());

    let name = RwSignal::new(String::new());
    let company = RwSignal::new(String::new());
    let email = RwSignal::new(String::new());
    let phone = RwSignal::new(String::new());
    let service = RwSignal::new(String::new());
    let notes = RwSignal::new(String::new());
    let deal = RwSignal::new(String::new());
    let new_stage = RwSignal::new(ClientStage::Lead);

    let create_api = api.clone();
    let create_store = store.clone();
    let create = move |_| {
        let mut clients = match create_api.clients() {
            Ok(clients) => clients,
            Err(error) => {
                create_store.notify(load_message(error));
                return;
            }
        };
        let id = next_id("client", clients.iter().map(|client| client.id.clone()));
        clients.push(ClientContact {
            id,
            name: name.get(),
            company: company.get(),
            email: email.get(),
            phone: phone.get(),
            stage: new_stage.get(),
            deal_value_eur: deal.get().parse().unwrap_or(0.0),
            service_interest: service.get(),
            notes: notes.get(),
            last_contact_date: today_iso(),
        });
        save_clients(&create_api, version, &create_store, clients);
        name.set(String::new());
        company.set(String::new());
        email.set(String::new());
        phone.set(String::new());
        service.set(String::new());
        notes.set(String::new());
        deal.set(String::new());
    };

    let list_api = api.clone();
    let list_store = store.clone();
    let list = move || {
        let _ = version.get();
        let stage_filter = filter.get();
        match list_api.clients() {
            Ok(clients) => {
                let filtered: Vec<ClientContact> = clients
                    .into_iter()
                    .filter(|client| {
                        stage_filter == "all" || stage_key(client.stage) == stage_filter
                    })
                    .collect();
                if filtered.is_empty() {
                    return view! { <p class="atelier-empty">"No clients yet."</p> }.into_any();
                }
                view! {
                    <div class="atelier-grid">
                        {filtered
                            .into_iter()
                            .map(|client| {
                                client_card(
                                    client,
                                    list_api.clone(),
                                    version,
                                    list_store.clone(),
                                )
                            })
                            .collect_view()}
                    </div>
                }
                .into_any()
            }
            Err(error) => view! { <p class="atelier-empty">{load_message(error)}</p> }.into_any(),
        }
    };

    view! {
        <section class="atelier-view">
            <ViewHeader
                title="CRM"
                subtitle="Clients, pipeline stages, and deal value from the workspace API."
            />

            <div class="atelier-inline">
                <button
                    type="button"
                    class=move || if filter.get() == "all" { "atelier-chip is-active" } else { "atelier-chip" }
                    on:click=move |_| filter.set("all".to_string())
                >
                    "All"
                </button>
                {STAGES
                    .into_iter()
                    .map(|(stage, label)| {
                        let key = stage_key(stage).to_string();
                        let key_for_class = key.clone();
                        view! {
                            <button
                                type="button"
                                class=move || {
                                    if filter.get() == key_for_class { "atelier-chip is-active" } else { "atelier-chip" }
                                }
                                on:click=move |_| filter.set(key.clone())
                            >
                                {label}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>

            <div class="atelier-panel">
                <h2>"New client"</h2>
                <div class="atelier-toolbar">
                    {text_field("Name", "text", name)}
                    {text_field("Company", "text", company)}
                    {text_field("Email", "email", email)}
                    {text_field("Phone", "tel", phone)}
                    {text_field("Deal value (€)", "number", deal)}
                    {text_field("Service interest", "text", service)}
                    {select_field("Stage", new_stage, stage_options())}
                </div>
                <label class="atelier-field">
                    <span>"Notes"</span>
                    <textarea
                        prop:value=move || notes.get()
                        on:input=move |event| notes.set(event_target_value(&event))
                    ></textarea>
                </label>
                <div class="atelier-actions">
                    <button type="button" on:click=create>"Add client"</button>
                </div>
            </div>

            {list}
        </section>
    }
}

fn client_card(
    client: ClientContact,
    api: SharedApiClient,
    version: RwSignal<u32>,
    store: StudioStore,
) -> impl IntoView {
    let id_for_change = client.id.clone();
    let id_for_delete = client.id.clone();
    let stage = client.stage;
    let name = client.name.clone();
    let company = client.company.clone();
    let email = client.email.clone();
    let phone = client.phone.clone();
    let deal = client.deal_value_eur;
    let service = client.service_interest.clone();
    let notes = client.notes.clone();
    let last_contact = client.last_contact_date.clone();
    let options = stage_options();

    let change_api = api.clone();
    let change_store = store.clone();
    let delete_api = api;
    let delete_store = store;
    view! {
        <article class="atelier-card">
            <h3>{name}</h3>
            <div class="atelier-card-meta">
                <span>{company}</span>
                <span>{email}</span>
                <span>{phone}</span>
                <span>{format!("€{deal}")}</span>
                <span>{service}</span>
                <span>{last_contact}</span>
            </div>
            <p class="atelier-empty">{notes}</p>
            <div class="atelier-actions">
                <select
                    prop:value=stage_key(stage)
                    on:change=move |event| {
                        let stage = stage_from_key(&event_target_value(&event));
                        let mut clients = match change_api.clients() {
                            Ok(clients) => clients,
                            Err(error) => {
                                change_store.notify(load_message(error));
                                return;
                            }
                        };
                        if let Some(client) = clients.iter_mut().find(|client| client.id == id_for_change) {
                            client.stage = stage;
                        }
                        save_clients(&change_api, version, &change_store, clients);
                    }
                >
                    {options
                        .into_iter()
                        .map(|(_, key, label)| view! { <option value=key>{label}</option> })
                        .collect_view()}
                </select>
                <button
                    type="button"
                    class="atelier-danger"
                    on:click=move |_| {
                        let mut clients = match delete_api.clients() {
                            Ok(clients) => clients,
                            Err(error) => {
                                delete_store.notify(load_message(error));
                                return;
                            }
                        };
                        clients.retain(|client| client.id != id_for_delete);
                        save_clients(&delete_api, version, &delete_store, clients);
                    }
                >
                    "Delete"
                </button>
            </div>
        </article>
    }
}

fn save_clients(
    api: &SharedApiClient,
    version: RwSignal<u32>,
    store: &StudioStore,
    clients: Vec<ClientContact>,
) {
    match api.save_clients(clients) {
        Ok(()) => {
            version.update(|value| *value += 1);
            store.notify("CRM saved.");
        }
        Err(error) if error.is_pending() => store.notify("Saving CRM…"),
        Err(error) => store.notify(error.user_message()),
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use atelier_core::model::freelancer::ClientStage;

    use super::{stage_from_key, stage_key};

    #[test]
    fn stage_keys_round_trip() {
        for stage in [
            ClientStage::Lead,
            ClientStage::Contacted,
            ClientStage::Proposal,
            ClientStage::Active,
            ClientStage::Completed,
            ClientStage::Archived,
        ] {
            assert_eq!(stage_from_key(stage_key(stage)), stage);
        }
        assert_eq!(stage_from_key("unknown"), ClientStage::Lead);
    }
}
