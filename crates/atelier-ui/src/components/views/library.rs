//! Studio library view.
//!
//! Saved projects, favorites, brand DNA, and the backup document are read and
//! written through [`ApiClient`]; the backup download reuses the
//! [`ExportPlatform`] port of the export drawer. Nothing is seeded locally: an
//! empty library shows explicit empty states.

use atelier_core::model::studio::BrandKitDna;
use leptos::prelude::*;

use crate::api::{use_api_client, ApiError, SharedApiClient};
use crate::components::views::{load_message, text_field, ViewHeader};
use crate::platform::use_export_platform;
use crate::store::{use_studio_store, StudioStore};

/// File name of a downloaded library backup.
const BACKUP_FILE_NAME: &str = "atelier-library-backup.json";

fn empty_brand_dna() -> BrandKitDna {
    BrandKitDna {
        brand_name: String::new(),
        tagline: String::new(),
        website_url: String::new(),
        primary_color: String::new(),
        secondary_color: String::new(),
        font_collection_id: String::new(),
        vector_asset_id: String::new(),
        voice_notes: String::new(),
    }
}

/// Library workspace.
#[component]
pub fn LibraryView() -> impl IntoView {
    let api = use_api_client();
    let store = use_studio_store();
    let platform = use_export_platform();
    let version = RwSignal::new(0u32);
    let import_text = RwSignal::new(String::new());
    let backup_text = RwSignal::new(String::new());

    let loaded_brand = api.brand_dna().unwrap_or_else(|_| empty_brand_dna());
    let brand_name = RwSignal::new(loaded_brand.brand_name);
    let brand_tagline = RwSignal::new(loaded_brand.tagline);

    let projects_api = api.clone();
    let projects_store = store.clone();
    let projects = move || {
        let _ = version.get();
        match projects_api.list_projects() {
            Ok(projects) if projects.is_empty() => {
                view! { <p class="atelier-empty">"No saved projects."</p> }.into_any()
            }
            Ok(projects) => {
                view! {
                    <div class="atelier-grid">
                        {projects
                            .into_iter()
                            .map(|project| {
                                let id = project.id.clone();
                                let delete_api = projects_api.clone();
                                let delete_store = projects_store.clone();
                                view! {
                                    <article class="atelier-card">
                                        <div class="atelier-card-meta">
                                            <span>{project.product_id.clone()}</span>
                                            <span>{project.style_id.clone()}</span>
                                            <span>{project.updated_at.clone()}</span>
                                        </div>
                                        <h3>{project.name.clone()}</h3>
                                        <p class="atelier-empty">{project.headline.clone()}</p>
                                        <div class="atelier-card-meta">
                                            <span>{format!("Brand: {}", project.brand_name)}</span>
                                            <span>{format!("QA: {}", project.checked_qa_ids.len() * 5)}</span>
                                        </div>
                                        <div class="atelier-actions">
                                            <button
                                                type="button"
                                                class="atelier-danger"
                                                on:click=move |_| {
                                                    delete_project(
                                                        delete_api.clone(),
                                                        version,
                                                        delete_store.clone(),
                                                        id.clone(),
                                                    );
                                                }
                                            >
                                                "Delete"
                                            </button>
                                        </div>
                                    </article>
                                }
                            })
                            .collect_view()}
                    </div>
                }
                    .into_any()
            }
            Err(error) => {
                view! { <p class="atelier-empty">{load_message(error)}</p> }.into_any()
            }
        }
    };

    let favorites_api = api.clone();
    let favorites = move || {
        let _ = version.get();
        match favorites_api.favorites() {
            Ok(favorites) if favorites.product_ids.is_empty() && favorites.style_ids.is_empty() => {
                view! { <p class="atelier-empty">"No favorites saved."</p> }.into_any()
            }
            Ok(favorites) => view! {
                <div class="atelier-section">
                    <div>
                        <div class="atelier-card-meta">"Products"</div>
                        {if favorites.product_ids.is_empty() {
                            view! { <p class="atelier-empty">"None."</p> }.into_any()
                        } else {
                            view! {
                                <div class="atelier-inline">
                                    {favorites
                                        .product_ids
                                        .into_iter()
                                        .map(|id| view! { <span class="atelier-chip">{id}</span> })
                                        .collect_view()}
                                </div>
                            }
                                .into_any()
                        }}
                    </div>
                    <div>
                        <div class="atelier-card-meta">"Styles"</div>
                        {if favorites.style_ids.is_empty() {
                            view! { <p class="atelier-empty">"None."</p> }.into_any()
                        } else {
                            view! {
                                <div class="atelier-inline">
                                    {favorites
                                        .style_ids
                                        .into_iter()
                                        .map(|id| view! { <span class="atelier-chip">{id}</span> })
                                        .collect_view()}
                                </div>
                            }
                                .into_any()
                        }}
                    </div>
                </div>
            }
            .into_any(),
            Err(error) => view! { <p class="atelier-empty">{load_message(error)}</p> }.into_any(),
        }
    };

    let brand_api = api.clone();
    let brand = move || {
        let _ = version.get();
        match brand_api.brand_dna() {
            Ok(dna) if dna.brand_name.is_empty() && dna.tagline.is_empty() => {
                view! { <p class="atelier-empty">"No brand DNA saved."</p> }.into_any()
            }
            Ok(dna) => view! {
                <dl class="atelier-token-list">
                    <dt>"brand"</dt>
                    <dd>{dna.brand_name}</dd>
                    <dt>"tagline"</dt>
                    <dd>{dna.tagline}</dd>
                    <dt>"website"</dt>
                    <dd>{dna.website_url}</dd>
                    <dt>"colors"</dt>
                    <dd>{format!("{} / {}", dna.primary_color, dna.secondary_color)}</dd>
                    <dt>"font"</dt>
                    <dd>{dna.font_collection_id}</dd>
                    <dt>"vector"</dt>
                    <dd>{dna.vector_asset_id}</dd>
                    <dt>"voice"</dt>
                    <dd>{dna.voice_notes}</dd>
                </dl>
            }
            .into_any(),
            Err(ApiError::NotFound) => {
                view! { <p class="atelier-empty">"No brand DNA saved."</p> }.into_any()
            }
            Err(error) => view! { <p class="atelier-empty">{load_message(error)}</p> }.into_any(),
        }
    };

    let load_brand_api = api.clone();
    let load_into_form_store = store.clone();
    let load_into_form = move |_| match load_brand_api.brand_dna() {
        Ok(dna) => {
            brand_name.set(dna.brand_name);
            brand_tagline.set(dna.tagline);
        }
        Err(error) => load_into_form_store.notify(load_message(error)),
    };

    let save_brand_api = api.clone();
    let save_brand_store = store.clone();
    let save_brand = move |_| {
        let mut dna = save_brand_api
            .brand_dna()
            .unwrap_or_else(|_| empty_brand_dna());
        dna.brand_name = brand_name.get();
        dna.tagline = brand_tagline.get();
        match save_brand_api.save_brand_dna(dna) {
            Ok(()) => {
                version.update(|value| *value += 1);
                save_brand_store.notify("Brand DNA saved.");
            }
            Err(error) if error.is_pending() => save_brand_store.notify("Saving brand DNA…"),
            Err(error) => save_brand_store.notify(error.user_message()),
        }
    };

    let load_backup_api = api.clone();
    let load_backup_store = store.clone();
    let load_backup = move |_| match load_backup_api.backup() {
        Ok(text) => backup_text.set(text),
        Err(error) => load_backup_store.notify(load_message(error)),
    };

    let download_store = store.clone();
    let download_platform = platform;
    let download_backup = move |_| {
        let text = backup_text.get();
        if text.is_empty() {
            download_store.notify("Load the backup first.");
            return;
        }
        match download_platform.download_text(
            BACKUP_FILE_NAME,
            "application/json;charset=utf-8",
            &text,
        ) {
            Ok(()) => download_store.notify("Backup downloaded."),
            Err(error) => download_store.notify(format!("Download failed: {error}")),
        }
    };

    let import_api = api;
    let import_store = store;
    let import_backup = move |_| match import_api.import_backup(&import_text.get()) {
        Ok(()) => {
            version.update(|value| *value += 1);
            import_store.notify("Backup imported.");
        }
        Err(error) if error.is_pending() => import_store.notify("Importing the backup…"),
        Err(error) => import_store.notify(error.user_message()),
    };

    view! {
        <section class="atelier-view">
            <ViewHeader
                title="Library"
                subtitle="Saved projects, favorites, brand DNA, and the portable backup."
            />

            <section class="atelier-section">
                <h2>"Saved projects"</h2>
                {projects}
            </section>

            <div class="atelier-split">
                <section class="atelier-section">
                    <h2>"Favorites"</h2>
                    {favorites}
                </section>

                <section class="atelier-section">
                    <h2>"Brand DNA"</h2>
                    {brand}
                    <div class="atelier-toolbar">
                        {text_field("Brand name", "text", brand_name)}
                        {text_field("Tagline", "text", brand_tagline)}
                        <button type="button" on:click=load_into_form>"Load into form"</button>
                        <button type="button" on:click=save_brand>"Save brand DNA"</button>
                    </div>
                </section>
            </div>

            <section class="atelier-section">
                <h2>"Backup"</h2>
                <div class="atelier-toolbar">
                    <button type="button" on:click=load_backup>"Load backup"</button>
                    <button type="button" on:click=download_backup>"Download backup"</button>
                </div>
                <pre class="atelier-code">{move || backup_text.get()}</pre>
                <label class="atelier-field">
                    <span>"Backup document to import"</span>
                    <textarea
                        prop:value=move || import_text.get()
                        on:input=move |event| import_text.set(event_target_value(&event))
                    ></textarea>
                </label>
                <div class="atelier-actions">
                    <button type="button" on:click=import_backup>"Import backup"</button>
                </div>
            </section>
        </section>
    }
}

fn delete_project(
    api: SharedApiClient,
    version: RwSignal<u32>,
    store: StudioStore,
    project_id: String,
) {
    match api.delete_project(&project_id) {
        Ok(()) => {
            version.update(|value| *value += 1);
            store.notify("Project deleted.");
        }
        Err(error) if error.is_pending() => store.notify("Deleting the project…"),
        Err(error) => store.notify(error.user_message()),
    }
}
