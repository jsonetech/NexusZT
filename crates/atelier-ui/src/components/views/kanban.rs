//! Kanban view.
//!
//! Tasks are read and replaced as a whole collection through [`ApiClient`]
//! (`GET`/`PUT /api/atelier/freelancer/tasks`). Moving a task between columns
//! and deleting it edit the loaded list and save it back; the columns are the
//! four values of [`KanbanColumnId`].

use atelier_core::model::freelancer::{KanbanColumnId, KanbanPriority, KanbanTask};
use leptos::prelude::*;

use crate::api::{use_api_client, SharedApiClient};
use crate::components::views::{
    load_message, next_id, select_field, text_field, today_iso, ViewHeader,
};
use crate::store::{use_studio_store, StudioStore};

const COLUMNS: [(KanbanColumnId, &str); 4] = [
    (KanbanColumnId::Backlog, "Backlog"),
    (KanbanColumnId::InProgress, "In progress"),
    (KanbanColumnId::Review, "Review"),
    (KanbanColumnId::Completed, "Completed"),
];

const PRIORITIES: [(KanbanPriority, &str); 4] = [
    (KanbanPriority::Low, "Low"),
    (KanbanPriority::Medium, "Medium"),
    (KanbanPriority::High, "High"),
    (KanbanPriority::Urgent, "Urgent"),
];

fn column_key(column: KanbanColumnId) -> &'static str {
    match column {
        KanbanColumnId::Backlog => "backlog",
        KanbanColumnId::InProgress => "in_progress",
        KanbanColumnId::Review => "review",
        KanbanColumnId::Completed => "completed",
    }
}

fn column_from_key(raw: &str) -> KanbanColumnId {
    match raw {
        "in_progress" => KanbanColumnId::InProgress,
        "review" => KanbanColumnId::Review,
        "completed" => KanbanColumnId::Completed,
        _ => KanbanColumnId::Backlog,
    }
}

fn priority_key(priority: KanbanPriority) -> &'static str {
    match priority {
        KanbanPriority::Low => "low",
        KanbanPriority::Medium => "medium",
        KanbanPriority::High => "high",
        KanbanPriority::Urgent => "urgent",
    }
}

#[cfg(all(test, feature = "ssr"))]
fn priority_from_key(raw: &str) -> KanbanPriority {
    match raw {
        "low" => KanbanPriority::Low,
        "high" => KanbanPriority::High,
        "urgent" => KanbanPriority::Urgent,
        _ => KanbanPriority::Medium,
    }
}

fn column_options() -> Vec<(KanbanColumnId, String, &'static str)> {
    COLUMNS
        .into_iter()
        .map(|(column, label)| (column, column_key(column).to_string(), label))
        .collect()
}

fn priority_options() -> Vec<(KanbanPriority, String, &'static str)> {
    PRIORITIES
        .into_iter()
        .map(|(priority, label)| (priority, priority_key(priority).to_string(), label))
        .collect()
}

/// Kanban workspace.
#[component]
pub fn KanbanView() -> impl IntoView {
    let api = use_api_client();
    let store = use_studio_store();
    let version = RwSignal::new(0u32);

    let title = RwSignal::new(String::new());
    let description = RwSignal::new(String::new());
    let client_name = RwSignal::new(String::new());
    let due_date = RwSignal::new(today_iso());
    let estimated_hours = RwSignal::new(String::new());
    let new_priority = RwSignal::new(KanbanPriority::Medium);
    let new_column = RwSignal::new(KanbanColumnId::Backlog);

    let create_api = api.clone();
    let create_store = store.clone();
    let create = move |_| {
        let mut tasks = match create_api.tasks() {
            Ok(tasks) => tasks,
            Err(error) => {
                create_store.notify(load_message(error));
                return;
            }
        };
        let id = next_id("task", tasks.iter().map(|task| task.id.clone()));
        tasks.push(KanbanTask {
            id,
            title: title.get(),
            description: description.get(),
            column_id: new_column.get(),
            priority: new_priority.get(),
            client_name: client_name.get(),
            due_date: due_date.get(),
            estimated_hours: estimated_hours.get().parse().unwrap_or(0.0),
        });
        save_tasks(&create_api, version, &create_store, tasks);
        title.set(String::new());
        description.set(String::new());
        client_name.set(String::new());
        estimated_hours.set(String::new());
    };

    let list_api = api;
    let list_store = store;
    let list = move || {
        let _ = version.get();
        match list_api.tasks() {
            Ok(tasks) => {
                view! {
                    <div class="atelier-columns">
                        {COLUMNS
                            .into_iter()
                            .map(|(column, label)| {
                                let in_column: Vec<KanbanTask> = tasks
                                    .iter()
                                    .filter(|task| task.column_id == column)
                                    .cloned()
                                    .collect();
                                let count = in_column.len();
                                view! {
                                    <div class="atelier-panel">
                                        <h2>{format!("{label} ({count})")}</h2>
                                        {if in_column.is_empty() {
                                            view! { <p class="atelier-empty">"No tasks."</p> }.into_any()
                                        } else {
                                            view! {
                                                <div class="atelier-list">
                                                    {in_column
                                                        .into_iter()
                                                        .map(|task| {
                                                            task_card(
                                                                task,
                                                                list_api.clone(),
                                                                version,
                                                                list_store.clone(),
                                                            )
                                                        })
                                                        .collect_view()}
                                                </div>
                                            }
                                                .into_any()
                                        }}
                                    </div>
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

    view! {
        <section class="atelier-view">
            <ViewHeader
                title="Kanban"
                subtitle="Task flow by column, priority, and client from the workspace API."
            />

            <div class="atelier-panel">
                <h2>"New task"</h2>
                <div class="atelier-toolbar">
                    {text_field("Title", "text", title)}
                    {text_field("Client", "text", client_name)}
                    {text_field("Due date", "date", due_date)}
                    {text_field("Estimated hours", "number", estimated_hours)}
                    {select_field("Priority", new_priority, priority_options())}
                    {select_field("Column", new_column, column_options())}
                </div>
                <label class="atelier-field">
                    <span>"Description"</span>
                    <textarea
                        prop:value=move || description.get()
                        on:input=move |event| description.set(event_target_value(&event))
                    ></textarea>
                </label>
                <div class="atelier-actions">
                    <button type="button" on:click=create>"Add task"</button>
                </div>
            </div>

            {list}
        </section>
    }
}

fn task_card(
    task: KanbanTask,
    api: SharedApiClient,
    version: RwSignal<u32>,
    store: StudioStore,
) -> impl IntoView {
    let id_for_move = task.id.clone();
    let id_for_delete = task.id.clone();
    let title = task.title.clone();
    let description = task.description.clone();
    let priority = priority_key(task.priority);
    let client = task.client_name.clone();
    let due = task.due_date.clone();
    let hours = task.estimated_hours;
    let current_column = column_key(task.column_id);
    let options = column_options();

    let move_api = api.clone();
    let move_store = store.clone();
    let delete_api = api;
    let delete_store = store;
    view! {
        <article class="atelier-card">
            <div class="atelier-card-meta">
                <span class="atelier-chip">{priority}</span>
                <span>{format!("{hours} h")}</span>
            </div>
            <h3>{title}</h3>
            <p class="atelier-empty">{description}</p>
            <div class="atelier-card-meta">
                <span>{client}</span>
                <span>{due}</span>
            </div>
            <div class="atelier-actions">
                <select
                    prop:value=current_column
                    on:change=move |event| {
                        let column = column_from_key(&event_target_value(&event));
                        let mut tasks = match move_api.tasks() {
                            Ok(tasks) => tasks,
                            Err(error) => {
                                move_store.notify(load_message(error));
                                return;
                            }
                        };
                        if let Some(task) = tasks.iter_mut().find(|task| task.id == id_for_move) {
                            task.column_id = column;
                        }
                        save_tasks(&move_api, version, &move_store, tasks);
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
                        let mut tasks = match delete_api.tasks() {
                            Ok(tasks) => tasks,
                            Err(error) => {
                                delete_store.notify(load_message(error));
                                return;
                            }
                        };
                        tasks.retain(|task| task.id != id_for_delete);
                        save_tasks(&delete_api, version, &delete_store, tasks);
                    }
                >
                    "Delete"
                </button>
            </div>
        </article>
    }
}

fn save_tasks(
    api: &SharedApiClient,
    version: RwSignal<u32>,
    store: &StudioStore,
    tasks: Vec<KanbanTask>,
) {
    match api.save_tasks(tasks) {
        Ok(()) => {
            version.update(|value| *value += 1);
            store.notify("Kanban saved.");
        }
        Err(error) if error.is_pending() => store.notify("Saving kanban…"),
        Err(error) => store.notify(error.user_message()),
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use atelier_core::model::freelancer::{KanbanColumnId, KanbanPriority};

    use super::{column_from_key, column_key, priority_from_key, priority_key};

    #[test]
    fn column_and_priority_keys_round_trip() {
        for column in [
            KanbanColumnId::Backlog,
            KanbanColumnId::InProgress,
            KanbanColumnId::Review,
            KanbanColumnId::Completed,
        ] {
            assert_eq!(column_from_key(column_key(column)), column);
        }
        for priority in [
            KanbanPriority::Low,
            KanbanPriority::Medium,
            KanbanPriority::High,
            KanbanPriority::Urgent,
        ] {
            assert_eq!(priority_from_key(priority_key(priority)), priority);
        }
    }
}
