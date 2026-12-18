//! Integration tests of the SQLite freelancer workspace repository.
//!
//! Each test opens a throwaway SQLite database under a unique temporary
//! directory and removes the directory on drop. Standard library only.

#![cfg(feature = "server")]

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use atelier_adapters::SqliteFreelancerRepository;
use atelier_core::model::{
    CalendarEventItem, CalendarEventType, ClientContact, ClientStage, HabitCategory, HabitItem,
    KanbanColumnId, KanbanPriority, KanbanTask,
};
use atelier_core::ports::{FreelancerRepository, StoreError};

// ── Temporary directory ─────────────────────────────────────────────────

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir {
    root: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "atelier-freelancer-{label}-{}-{nanos}-{counter}",
            std::process::id()
        ));
        fs::create_dir_all(&root).unwrap();
        Self { root }
    }

    fn db_path(&self) -> PathBuf {
        self.root.join("freelancer.sqlite")
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// Opens a fresh database. The tuple order matters: the repository is dropped
/// before the directory, so the connection closes before cleanup.
fn repository(label: &str) -> (TempDir, SqliteFreelancerRepository) {
    let dir = TempDir::new(label);
    let repo = SqliteFreelancerRepository::open(dir.db_path()).unwrap();
    (dir, repo)
}

// ── Fixtures ────────────────────────────────────────────────────────────

fn client(id: &str) -> ClientContact {
    ClientContact {
        id: id.to_string(),
        name: "Valeria Sotomayor".to_string(),
        company: "Vanguard Academy".to_string(),
        email: "valeria@vanguard.edu".to_string(),
        phone: "+34 600 123 456".to_string(),
        stage: ClientStage::Active,
        deal_value_eur: 2850.0,
        service_interest: "Brand Kit + Workbook System".to_string(),
        notes: "notes".to_string(),
        last_contact_date: "2026-12-12".to_string(),
    }
}

fn task(id: &str) -> KanbanTask {
    KanbanTask {
        id: id.to_string(),
        title: "Maquetar Workbook".to_string(),
        description: "Estructurar módulos".to_string(),
        column_id: KanbanColumnId::InProgress,
        priority: KanbanPriority::High,
        client_name: "Valeria Sotomayor".to_string(),
        due_date: "2026-12-16".to_string(),
        estimated_hours: 12.0,
    }
}

fn habit(id: &str) -> HabitItem {
    HabitItem {
        id: id.to_string(),
        title: "Bloque de Deep Work".to_string(),
        category: HabitCategory::DeepWork,
        streak_count: 5.0,
        completed_dates: vec!["2026-12-18".to_string()],
        target_days_per_week: 5.0,
    }
}

fn event(id: &str) -> CalendarEventItem {
    CalendarEventItem {
        id: id.to_string(),
        title: "Kickoff Call".to_string(),
        date: "2026-12-18".to_string(),
        time: "10:00".to_string(),
        event_type: CalendarEventType::Meeting,
        client_name: "Valeria Sotomayor".to_string(),
        completed: true,
    }
}

// ── Migration and persistence ───────────────────────────────────────────

#[test]
fn open_migrates_idempotently_and_persists_across_connections() {
    let dir = TempDir::new("migrate");
    {
        let repo = SqliteFreelancerRepository::open(dir.db_path()).unwrap();
        repo.save_clients(vec![client("cl-1")]).unwrap();
        repo.save_tasks(vec![task("tsk-1")]).unwrap();
        repo.save_habits(vec![habit("hab-1")]).unwrap();
        repo.save_calendar(vec![event("cal-1")]).unwrap();
    }

    // Reopening runs the same migration again without losing data.
    let repo = SqliteFreelancerRepository::open(dir.db_path()).unwrap();
    assert_eq!(repo.clients().unwrap(), vec![client("cl-1")]);
    assert_eq!(repo.tasks().unwrap(), vec![task("tsk-1")]);
    assert_eq!(repo.habits().unwrap(), vec![habit("hab-1")]);
    assert_eq!(repo.calendar().unwrap(), vec![event("cal-1")]);
}

#[test]
fn open_failures_do_not_leak_the_database_path() {
    let dir = TempDir::new("open-failure");
    let missing = dir.root.join("missing").join("freelancer.sqlite");

    let error = SqliteFreelancerRepository::open(&missing).err().unwrap();
    let rendered = error.to_string();
    assert!(
        !rendered.contains(&dir.root.display().to_string()),
        "{rendered}"
    );
    assert!(!rendered.contains("freelancer.sqlite"), "{rendered}");
}

// ── Collections ────────────────────────────────────────────────────────

#[test]
fn each_collection_saves_and_lists_in_order() {
    let (_dir, repo) = repository("collections");

    assert!(repo.clients().unwrap().is_empty());
    assert!(repo.tasks().unwrap().is_empty());
    assert!(repo.habits().unwrap().is_empty());
    assert!(repo.calendar().unwrap().is_empty());

    repo.save_clients(vec![client("cl-1"), client("cl-2")])
        .unwrap();
    repo.save_tasks(vec![task("tsk-1"), task("tsk-2"), task("tsk-3")])
        .unwrap();
    repo.save_habits(vec![habit("hab-1")]).unwrap();
    repo.save_calendar(vec![event("cal-1"), event("cal-2")])
        .unwrap();

    assert_eq!(
        repo.clients().unwrap(),
        vec![client("cl-1"), client("cl-2")]
    );
    assert_eq!(
        repo.tasks().unwrap(),
        vec![task("tsk-1"), task("tsk-2"), task("tsk-3")]
    );
    assert_eq!(repo.habits().unwrap(), vec![habit("hab-1")]);
    assert_eq!(
        repo.calendar().unwrap(),
        vec![event("cal-1"), event("cal-2")]
    );
}

#[test]
fn saving_replaces_the_whole_collection() {
    let (_dir, repo) = repository("replace");

    repo.save_clients(vec![client("cl-1"), client("cl-2")])
        .unwrap();
    repo.save_clients(vec![client("cl-3")]).unwrap();
    assert_eq!(repo.clients().unwrap(), vec![client("cl-3")]);

    // An empty list is a valid replacement, not a no-op.
    repo.save_clients(Vec::new()).unwrap();
    assert!(repo.clients().unwrap().is_empty());

    // The other collections are untouched by a clients write.
    repo.save_tasks(vec![task("tsk-1")]).unwrap();
    repo.save_clients(vec![client("cl-4")]).unwrap();
    assert_eq!(repo.tasks().unwrap(), vec![task("tsk-1")]);
}

#[test]
fn malformed_stored_payload_is_rejected() {
    let dir = TempDir::new("malformed");
    {
        let repo = SqliteFreelancerRepository::open(dir.db_path()).unwrap();
        repo.save_clients(vec![client("cl-1")]).unwrap();
        repo.save_tasks(vec![task("tsk-1")]).unwrap();
    }

    // Corrupt one row behind the adapter's back, as a damaged file would be.
    {
        let connection = rusqlite::Connection::open(dir.db_path()).unwrap();
        connection
            .execute("UPDATE freelancer_clients SET json = '{not json'", [])
            .unwrap();
    }

    let repo = SqliteFreelancerRepository::open(dir.db_path()).unwrap();
    assert!(matches!(repo.clients(), Err(StoreError::ReadFailed(_))));
    // The unaffected collection still loads.
    assert_eq!(repo.tasks().unwrap(), vec![task("tsk-1")]);
}
