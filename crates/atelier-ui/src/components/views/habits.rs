//! Habits view.
//!
//! Habits are read and replaced as a whole collection through [`ApiClient`]
//! (`GET`/`PUT /api/atelier/freelancer/habits`). Marking a habit only records or
//! removes today's date in `completed_dates`; the streak counter is the one
//! stored by the server and is never recomputed here.

use atelier_core::model::freelancer::{HabitCategory, HabitItem};
use leptos::prelude::*;

use crate::api::{use_api_client, SharedApiClient};
use crate::components::views::{
    load_message, next_id, select_field, text_field, today_iso, ViewHeader,
};
use crate::store::{use_studio_store, StudioStore};

const CATEGORIES: [(HabitCategory, &str); 5] = [
    (HabitCategory::DeepWork, "Deep work"),
    (HabitCategory::ClientOutreach, "Client outreach"),
    (HabitCategory::Fitness, "Fitness"),
    (HabitCategory::Learning, "Learning"),
    (HabitCategory::Finance, "Finance"),
];

fn category_key(category: HabitCategory) -> &'static str {
    match category {
        HabitCategory::DeepWork => "deep-work",
        HabitCategory::ClientOutreach => "client-outreach",
        HabitCategory::Fitness => "fitness",
        HabitCategory::Learning => "learning",
        HabitCategory::Finance => "finance",
    }
}

fn category_label(category: HabitCategory) -> &'static str {
    CATEGORIES
        .iter()
        .find(|(value, _)| *value == category)
        .map(|(_, label)| *label)
        .unwrap_or("")
}

fn category_options() -> Vec<(HabitCategory, String, &'static str)> {
    CATEGORIES
        .into_iter()
        .map(|(category, label)| (category, category_key(category).to_string(), label))
        .collect()
}

/// Habits workspace.
#[component]
pub fn HabitsView(#[prop(optional)] today: Option<String>) -> impl IntoView {
    let today = today.unwrap_or_else(today_iso);
    let api = use_api_client();
    let store = use_studio_store();
    let version = RwSignal::new(0u32);

    let title = RwSignal::new(String::new());
    let target_days = RwSignal::new(String::new());
    let new_category = RwSignal::new(HabitCategory::DeepWork);

    let create_api = api.clone();
    let create_store = store.clone();
    let create = move |_| {
        let mut habits = match create_api.habits() {
            Ok(habits) => habits,
            Err(error) => {
                create_store.notify(load_message(error));
                return;
            }
        };
        let id = next_id("habit", habits.iter().map(|habit| habit.id.clone()));
        habits.push(HabitItem {
            id,
            title: title.get(),
            category: new_category.get(),
            streak_count: 0.0,
            completed_dates: Vec::new(),
            target_days_per_week: target_days.get().parse().unwrap_or(0.0),
        });
        save_habits(&create_api, version, &create_store, habits);
        title.set(String::new());
        target_days.set(String::new());
    };

    let list_api = api;
    let list_store = store;
    let today_for_list = today;
    let list = move || {
        let _ = version.get();
        match list_api.habits() {
            Ok(habits) if habits.is_empty() => {
                view! { <p class="atelier-empty">"No habits yet."</p> }.into_any()
            }
            Ok(habits) => view! {
                <div class="atelier-grid">
                    {habits
                        .into_iter()
                        .map(|habit| {
                            habit_card(
                                habit,
                                today_for_list.clone(),
                                list_api.clone(),
                                version,
                                list_store.clone(),
                            )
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
                title="Habits"
                subtitle="Daily routines, streaks, and weekly targets from the workspace API."
            />

            <div class="atelier-panel">
                <h2>"New habit"</h2>
                <div class="atelier-toolbar">
                    {text_field("Title", "text", title)}
                    {text_field("Target days per week", "number", target_days)}
                    {select_field("Category", new_category, category_options())}
                </div>
                <div class="atelier-actions">
                    <button type="button" on:click=create>"Add habit"</button>
                </div>
            </div>

            {list}
        </section>
    }
}

fn habit_card(
    habit: HabitItem,
    today: String,
    api: SharedApiClient,
    version: RwSignal<u32>,
    store: StudioStore,
) -> impl IntoView {
    let id_for_toggle = habit.id.clone();
    let id_for_delete = habit.id.clone();
    let title = habit.title.clone();
    let category = category_label(habit.category);
    let streak = habit.streak_count;
    let target = habit.target_days_per_week;
    let is_done = habit.completed_dates.iter().any(|date| date == &today);

    let toggle_api = api.clone();
    let toggle_store = store.clone();
    let delete_api = api;
    let delete_store = store;
    view! {
        <article class="atelier-card">
            <h3>{title}</h3>
            <div class="atelier-card-meta">
                <span class="atelier-chip">{category}</span>
                <span>{format!("{streak} day streak")}</span>
                <span>{format!("target {target}/week")}</span>
            </div>
            <div class="atelier-actions">
                <button
                    type="button"
                    on:click=move |_| {
                        let mut habits = match toggle_api.habits() {
                            Ok(habits) => habits,
                            Err(error) => {
                                toggle_store.notify(load_message(error));
                                return;
                            }
                        };
                        if let Some(habit) = habits.iter_mut().find(|habit| habit.id == id_for_toggle) {
                            match habit.completed_dates.iter().position(|date| date == &today) {
                                Some(position) => {
                                    habit.completed_dates.remove(position);
                                }
                                None => habit.completed_dates.push(today.clone()),
                            }
                        }
                        save_habits(&toggle_api, version, &toggle_store, habits);
                    }
                >
                    {if is_done { "Done today" } else { "Mark today" }}
                </button>
                <button
                    type="button"
                    class="atelier-danger"
                    on:click=move |_| {
                        let mut habits = match delete_api.habits() {
                            Ok(habits) => habits,
                            Err(error) => {
                                delete_store.notify(load_message(error));
                                return;
                            }
                        };
                        habits.retain(|habit| habit.id != id_for_delete);
                        save_habits(&delete_api, version, &delete_store, habits);
                    }
                >
                    "Delete"
                </button>
            </div>
        </article>
    }
}

fn save_habits(
    api: &SharedApiClient,
    version: RwSignal<u32>,
    store: &StudioStore,
    habits: Vec<HabitItem>,
) {
    match api.save_habits(habits) {
        Ok(()) => {
            version.update(|value| *value += 1);
            store.notify("Habits saved.");
        }
        Err(error) if error.is_pending() => store.notify("Saving habits…"),
        Err(error) => store.notify(error.user_message()),
    }
}
