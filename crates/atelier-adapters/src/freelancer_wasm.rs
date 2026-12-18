//! Browser implementation of [`FreelancerRepository`] backed by `localStorage`.
//!
//! Compiled only with the `wasm` feature. It uses the same four keys as the
//! Angular service (`freelancer-service.ts`), so a workspace written by the web
//! client is read here unchanged:
//!
//! | Collection | Key |
//! |------------|-----|
//! | CRM clients | `kitkraft_crm_clients_v1` |
//! | Kanban tasks | `kitkraft_kanban_tasks_v1` |
//! | Habits | `kitkraft_habits_v1` |
//! | Calendar events | `kitkraft_calendar_v1` |
//!
//! Every collection is one JSON array; saving rewrites the whole array, exactly
//! like the Angular service. A missing key serves the same starter workspace as
//! the web client, while a key holding corrupt JSON maps to
//! [`StoreError::InvalidPayload`] instead of silently resetting the workspace:
//! losing user data on a parse error is worse than reporting it.
//!
//! Intended for `wasm32` targets. Other targets still compile the module for
//! type-checking, but the `localStorage` calls are unreachable stubs there.

use atelier_core::model::freelancer::{
    CalendarEventItem, CalendarEventType, ClientContact, ClientStage, HabitCategory, HabitItem,
    KanbanColumnId, KanbanPriority, KanbanTask,
};
use atelier_core::ports::{FreelancerRepository, StoreError};
use serde::de::DeserializeOwned;
use serde::Serialize;
use web_sys::Storage;

/// `localStorage` key of the CRM clients.
pub const STORAGE_KEY_CRM: &str = "kitkraft_crm_clients_v1";
/// `localStorage` key of the kanban tasks.
pub const STORAGE_KEY_KANBAN: &str = "kitkraft_kanban_tasks_v1";
/// `localStorage` key of the habits.
pub const STORAGE_KEY_HABITS: &str = "kitkraft_habits_v1";
/// `localStorage` key of the calendar events.
pub const STORAGE_KEY_CALENDAR: &str = "kitkraft_calendar_v1";

const STORAGE_UNAVAILABLE: &str = "localStorage is not available";
const READ_FAILED: &str = "could not read the freelancer workspace from localStorage";
const WRITE_FAILED: &str = "could not write the freelancer workspace to localStorage";
const ENCODE_FAILED: &str = "could not encode the freelancer workspace";
const STORED_INVALID: &str = "stored freelancer workspace is not valid JSON";

/// [`FreelancerRepository`] over the browser `localStorage`.
#[derive(Debug, Default, Clone, Copy)]
pub struct LocalStorageFreelancerRepository;

impl LocalStorageFreelancerRepository {
    /// Creates the adapter.
    pub fn new() -> Self {
        Self
    }
}

impl FreelancerRepository for LocalStorageFreelancerRepository {
    fn clients(&self) -> Result<Vec<ClientContact>, StoreError> {
        load(STORAGE_KEY_CRM, starter_clients)
    }

    fn save_clients(&self, clients: Vec<ClientContact>) -> Result<(), StoreError> {
        save(STORAGE_KEY_CRM, &clients)
    }

    fn tasks(&self) -> Result<Vec<KanbanTask>, StoreError> {
        load(STORAGE_KEY_KANBAN, starter_tasks)
    }

    fn save_tasks(&self, tasks: Vec<KanbanTask>) -> Result<(), StoreError> {
        save(STORAGE_KEY_KANBAN, &tasks)
    }

    fn habits(&self) -> Result<Vec<HabitItem>, StoreError> {
        load(STORAGE_KEY_HABITS, || starter_habits(&today_utc()))
    }

    fn save_habits(&self, habits: Vec<HabitItem>) -> Result<(), StoreError> {
        save(STORAGE_KEY_HABITS, &habits)
    }

    fn calendar(&self) -> Result<Vec<CalendarEventItem>, StoreError> {
        load(STORAGE_KEY_CALENDAR, || starter_calendar(&today_utc()))
    }

    fn save_calendar(&self, events: Vec<CalendarEventItem>) -> Result<(), StoreError> {
        save(STORAGE_KEY_CALENDAR, &events)
    }
}

// ── Persistence helpers ────────────────────────────────────────────────

/// Reads one collection, falling back to the starter workspace on a missing
/// key. Corrupt JSON is an error, never a silent reset.
fn load<T, F>(key: &str, starter: F) -> Result<Vec<T>, StoreError>
where
    T: DeserializeOwned,
    F: FnOnce() -> Vec<T>,
{
    let storage =
        local_storage().ok_or_else(|| StoreError::ReadFailed(STORAGE_UNAVAILABLE.to_string()))?;
    match storage
        .get_item(key)
        .map_err(|_| StoreError::ReadFailed(READ_FAILED.to_string()))?
    {
        Some(raw) => parse_stored(&raw),
        None => Ok(starter()),
    }
}

fn save<T: Serialize>(key: &str, items: &[T]) -> Result<(), StoreError> {
    let json = serde_json::to_string(items)
        .map_err(|_| StoreError::WriteFailed(ENCODE_FAILED.to_string()))?;
    let storage =
        local_storage().ok_or_else(|| StoreError::WriteFailed(STORAGE_UNAVAILABLE.to_string()))?;
    storage
        .set_item(key, &json)
        .map_err(|_| StoreError::WriteFailed(WRITE_FAILED.to_string()))
}

fn parse_stored<T: DeserializeOwned>(raw: &str) -> Result<Vec<T>, StoreError> {
    serde_json::from_str(raw).map_err(|_| StoreError::InvalidPayload(STORED_INVALID.to_string()))
}

fn local_storage() -> Option<Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

/// Today's date as `YYYY-MM-DD`, matching `new Date().toISOString().slice(0, 10)`.
fn today_utc() -> String {
    let iso = js_sys::Date::new_0()
        .to_iso_string()
        .as_string()
        .unwrap_or_default();
    iso.chars().take(10).collect()
}

// ── Starter workspace ──────────────────────────────────────────────────
//
// The exact seed data of `freelancer-service.ts`: a fresh browser profile sees
// the same clients, tasks, habits, and events whether it runs the Angular app
// or this adapter.

fn starter_clients() -> Vec<ClientContact> {
    vec![
        ClientContact {
            id: "cl-1".to_string(),
            name: "Valeria Sotomayor".to_string(),
            company: "Vanguard Academy".to_string(),
            email: "valeria@vanguard.edu".to_string(),
            phone: "+34 600 123 456".to_string(),
            stage: ClientStage::Active,
            deal_value_eur: 2850.0,
            service_interest: "Brand Kit + Workbook System".to_string(),
            notes:
                "Requiere entrega de diseño en formato Canva y PDF interactivo antes del viernes."
                    .to_string(),
            last_contact_date: "2026-12-12".to_string(),
        },
        ClientContact {
            id: "cl-2".to_string(),
            name: "Mateo Fernández".to_string(),
            company: "Fintech Nexus".to_string(),
            email: "mateo@nexusfin.io".to_string(),
            phone: "+34 611 987 654".to_string(),
            stage: ClientStage::Proposal,
            deal_value_eur: 4500.0,
            service_interest: "Playbook Estratégico y Pitch Deck".to_string(),
            notes: "Enviada propuesta económica. Pendiente de aprobación por comité directivo."
                .to_string(),
            last_contact_date: "2026-12-13".to_string(),
        },
        ClientContact {
            id: "cl-3".to_string(),
            name: "Lucia Mondragón".to_string(),
            company: "Botanica Studio".to_string(),
            email: "lucia@botanicastudio.com".to_string(),
            phone: "+34 622 334 556".to_string(),
            stage: ClientStage::Lead,
            deal_value_eur: 1200.0,
            service_interest: "Cosmetic Label Bundle".to_string(),
            notes: "Interesada en branding minimalista para línea de cosmética natural."
                .to_string(),
            last_contact_date: "2026-12-14".to_string(),
        },
    ]
}

fn starter_tasks() -> Vec<KanbanTask> {
    vec![
        KanbanTask {
            id: "tsk-1".to_string(),
            title: "Diseñar paleta de colores y tipografías Vanguard".to_string(),
            description: "Definir tokens OKLCH y tipografías editoriales para la academia."
                .to_string(),
            column_id: KanbanColumnId::Completed,
            priority: KanbanPriority::Urgent,
            client_name: "Valeria Sotomayor".to_string(),
            due_date: "2026-12-10".to_string(),
            estimated_hours: 4.0,
        },
        KanbanTask {
            id: "tsk-2".to_string(),
            title: "Maquetar Workbook interactivo 60 páginas".to_string(),
            description: "Estructurar módulos de ejercicios y cuadros de mando en PDF.".to_string(),
            column_id: KanbanColumnId::InProgress,
            priority: KanbanPriority::High,
            client_name: "Valeria Sotomayor".to_string(),
            due_date: "2026-12-16".to_string(),
            estimated_hours: 12.0,
        },
        KanbanTask {
            id: "tsk-3".to_string(),
            title: "Preparar slides de presentación pitch deck".to_string(),
            description: "Estructura de 18 slides con propuesta de valor y proyecciones."
                .to_string(),
            column_id: KanbanColumnId::Backlog,
            priority: KanbanPriority::Medium,
            client_name: "Mateo Fernández".to_string(),
            due_date: "2026-12-20".to_string(),
            estimated_hours: 8.0,
        },
    ]
}

fn starter_habits(today: &str) -> Vec<HabitItem> {
    vec![
        HabitItem {
            id: "hab-1".to_string(),
            title: "Bloque de Deep Work (2 horas)".to_string(),
            category: HabitCategory::DeepWork,
            streak_count: 5.0,
            completed_dates: vec![today.to_string()],
            target_days_per_week: 5.0,
        },
        HabitItem {
            id: "hab-2".to_string(),
            title: "Prospección de Leads & Outreach".to_string(),
            category: HabitCategory::ClientOutreach,
            streak_count: 3.0,
            completed_dates: vec![today.to_string()],
            target_days_per_week: 4.0,
        },
        HabitItem {
            id: "hab-3".to_string(),
            title: "Revisión de Flujo de Caja y Métricas".to_string(),
            category: HabitCategory::Finance,
            streak_count: 2.0,
            completed_dates: Vec::new(),
            target_days_per_week: 2.0,
        },
    ]
}

fn starter_calendar(today: &str) -> Vec<CalendarEventItem> {
    vec![
        CalendarEventItem {
            id: "cal-1".to_string(),
            title: "Kickoff Call con Valeria Sotomayor".to_string(),
            date: today.to_string(),
            time: "10:00".to_string(),
            event_type: CalendarEventType::Meeting,
            client_name: "Valeria Sotomayor".to_string(),
            completed: true,
        },
        CalendarEventItem {
            id: "cal-2".to_string(),
            title: "Entrega Final Workbook Vanguard".to_string(),
            date: "2026-12-16".to_string(),
            time: "18:00".to_string(),
            event_type: CalendarEventType::Deadline,
            client_name: "Valeria Sotomayor".to_string(),
            completed: false,
        },
        CalendarEventItem {
            id: "cal-3".to_string(),
            title: "Revisión Propuesta Fintech Nexus".to_string(),
            date: "2026-12-18".to_string(),
            time: "12:30".to_string(),
            event_type: CalendarEventType::Meeting,
            client_name: "Mateo Fernández".to_string(),
            completed: false,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    // These tests exercise pure data functions only; `localStorage` is never
    // touched, so they run on any target that compiles the module.

    #[test]
    fn starter_workspace_matches_the_angular_service() {
        let clients = starter_clients();
        assert_eq!(clients.len(), 3);
        assert_eq!(clients[0].id, "cl-1");
        assert_eq!(clients[0].stage, ClientStage::Active);
        assert_eq!(clients[0].deal_value_eur, 2850.0);

        let tasks = starter_tasks();
        assert_eq!(tasks.len(), 3);
        assert_eq!(tasks[1].column_id, KanbanColumnId::InProgress);
        assert_eq!(tasks[1].priority, KanbanPriority::High);
        assert_eq!(tasks[1].estimated_hours, 12.0);

        let habits = starter_habits("2026-12-18");
        assert_eq!(habits.len(), 3);
        assert_eq!(habits[0].completed_dates, ["2026-12-18"]);
        assert!(habits[2].completed_dates.is_empty());
        assert_eq!(habits[2].category, HabitCategory::Finance);

        let calendar = starter_calendar("2026-12-18");
        assert_eq!(calendar.len(), 3);
        assert_eq!(calendar[0].date, "2026-12-18");
        assert!(calendar[0].completed);
        assert_eq!(calendar[1].event_type, CalendarEventType::Deadline);
    }

    #[test]
    fn collections_round_trip_through_the_stored_json() {
        let clients = starter_clients();
        let raw = serde_json::to_string(&clients).unwrap();
        assert_eq!(parse_stored::<ClientContact>(&raw).unwrap(), clients);

        // The browser document uses camelCase field names.
        assert!(raw.contains("\"dealValueEur\""));
        assert!(raw.contains("\"lastContactDate\""));

        let calendar = starter_calendar("2026-12-18");
        let raw = serde_json::to_string(&calendar).unwrap();
        assert!(raw.contains("\"type\":\"meeting\""));
        assert_eq!(parse_stored::<CalendarEventItem>(&raw).unwrap(), calendar);
    }

    #[test]
    fn corrupt_json_maps_to_invalid_payload() {
        assert_eq!(
            parse_stored::<ClientContact>("{not json"),
            Err(StoreError::InvalidPayload(STORED_INVALID.to_string()))
        );
        assert_eq!(
            parse_stored::<KanbanTask>(r#"[{"id": "tsk-1"}]"#),
            Err(StoreError::InvalidPayload(STORED_INVALID.to_string()))
        );
    }
}
