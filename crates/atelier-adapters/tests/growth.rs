//! Integration tests of the SQLite growth analytics store.
//!
//! Each test opens a throwaway SQLite database under a unique temporary
//! directory and removes the directory on drop. Standard library only, plus the
//! crate's own SQLite and JSON dependencies for the legacy-migration fixture.

#![cfg(feature = "server")]

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use atelier_adapters::growth::{DEFAULT_MAX_EVENTS_PER_SITE, LEGACY_OWNER_ID};
use atelier_adapters::SqliteGrowthRepository;
use atelier_core::model::growth::{
    GrowthDevice, GrowthEventRecord, GrowthRange, GrowthReportSummary, GrowthTrafficClass,
    GrowthTrafficQuality,
};
use atelier_core::ports::{GrowthError, GrowthEventInput, GrowthOwnerId, GrowthRepository};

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
            "atelier-growth-{label}-{}-{nanos}-{counter}",
            std::process::id()
        ));
        fs::create_dir_all(&root).unwrap();
        Self { root }
    }

    fn db_path(&self) -> PathBuf {
        self.root.join("growth.sqlite")
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

// ── Fixtures ────────────────────────────────────────────────────────────

fn owner(raw: &str) -> GrowthOwnerId {
    GrowthOwnerId::new(raw).unwrap()
}

fn event(site: &str, name: &str, path: &str) -> GrowthEventInput {
    GrowthEventInput {
        site_id: site.to_string(),
        event_name: name.to_string(),
        path: path.to_string(),
        ..GrowthEventInput::default()
    }
}

fn report(
    repository: &SqliteGrowthRepository,
    owner: &GrowthOwnerId,
    site: &str,
) -> GrowthReportSummary {
    repository
        .report(owner, site, GrowthRange::All, GrowthTrafficQuality::All)
        .unwrap()
}

fn not_found(site: &str) -> GrowthError {
    GrowthError::SiteNotFound(site.to_string())
}

/// A stored event record, used to seed a pre-ownership database.
fn stored_event(id: &str, site: &str, name: &str, path: &str) -> GrowthEventRecord {
    GrowthEventRecord {
        id: id.to_string(),
        site_id: site.to_string(),
        timestamp: "2026-12-18T10:00:00.000Z".to_string(),
        event_name: name.to_string(),
        path: path.to_string(),
        referrer: String::new(),
        channel: "Direct".to_string(),
        utm_source: String::new(),
        utm_medium: String::new(),
        utm_campaign: String::new(),
        utm_content: String::new(),
        utm_term: String::new(),
        device: GrowthDevice::Desktop,
        os: "Windows".to_string(),
        browser: "Chrome".to_string(),
        locale: "es".to_string(),
        traffic_quality: GrowthTrafficClass::Human,
        bot_category: "Human Verified".to_string(),
        status_code: None,
        error_message: None,
    }
}

// ── Collection and reporting ────────────────────────────────────────────

#[test]
fn collect_persists_and_reports_events() {
    let dir = TempDir::new("collect");
    let repository = SqliteGrowthRepository::open(dir.db_path()).unwrap();
    let tenant = owner("tenant-a");
    repository
        .register_site(&tenant, "site-a", "Site A")
        .unwrap();

    let view = repository
        .collect(event("site-a", "page_view", "/"))
        .unwrap();
    assert_eq!(view.quality, GrowthTrafficClass::Human);
    assert_eq!(view.id.len(), 12);

    repository
        .collect(event("site-a", "purchase", "/gracias"))
        .unwrap();

    let mut crawler = event("site-a", "page_view", "/api/probe");
    crawler.bot_hint = Some("crawler".to_string());
    let bot = repository.collect(crawler).unwrap();
    assert_eq!(bot.quality, GrowthTrafficClass::Bot);

    let summary = report(&repository, &tenant, "site-a");
    assert_eq!(summary.total_events, 3.0);
    assert_eq!(summary.human_events, 2.0);
    assert_eq!(summary.bot_events, 1.0);
    assert_eq!(summary.event_counts["page_view"], 2);
    assert_eq!(summary.bot_categories[0].name, "Search Crawler");
    // Newest first.
    assert_eq!(summary.recent_events[0].path, "/api/probe");
    assert_eq!(summary.recent_events[2].path, "/");
    // An unregistered site is not an empty report: it is a not-found.
    assert_eq!(
        repository
            .report(
                &tenant,
                "site-b",
                GrowthRange::All,
                GrowthTrafficQuality::All
            )
            .unwrap_err(),
        not_found("site-b")
    );
}

#[test]
fn collect_classifies_the_user_agent() {
    let dir = TempDir::new("ua");
    let repository = SqliteGrowthRepository::open(dir.db_path()).unwrap();
    let tenant = owner("tenant-a");
    repository
        .register_site(&tenant, "site-a", "Site A")
        .unwrap();

    let mut mobile = event("site-a", "page_view", "/");
    mobile.user_agent = Some(
        "Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) Mobile/15E148 Safari/604.1"
            .to_string(),
    );
    repository.collect(mobile).unwrap();

    let mut tablet_hint = event("site-a", "page_view", "/");
    tablet_hint.device_hint = Some("tablet".to_string());
    repository.collect(tablet_hint).unwrap();

    let summary = report(&repository, &tenant, "site-a");
    assert_eq!(summary.devices[0].name, "mobile");
    assert_eq!(summary.devices[1].name, "tablet");
}

// ── Cap and eviction ────────────────────────────────────────────────────

#[test]
fn default_cap_matches_the_server() {
    assert_eq!(DEFAULT_MAX_EVENTS_PER_SITE, 2500);
}

#[test]
fn cap_evicts_the_oldest_events_of_a_site() {
    let dir = TempDir::new("cap");
    let repository = SqliteGrowthRepository::open_with_options(dir.db_path(), 3, "").unwrap();
    let tenant = owner("tenant-a");
    repository
        .register_site(&tenant, "site-a", "Site A")
        .unwrap();
    repository
        .register_site(&tenant, "site-b", "Site B")
        .unwrap();

    for index in 0..5 {
        repository
            .collect(event("site-a", "page_view", &format!("/{index}")))
            .unwrap();
    }
    // Another site has its own budget.
    repository
        .collect(event("site-b", "page_view", "/b0"))
        .unwrap();
    repository
        .collect(event("site-b", "page_view", "/b1"))
        .unwrap();

    let summary = report(&repository, &tenant, "site-a");
    assert_eq!(summary.total_events, 3.0);
    // The three newest survive, newest first.
    let paths: Vec<&str> = summary
        .recent_events
        .iter()
        .map(|event| event.path.as_str())
        .collect();
    assert_eq!(paths, vec!["/4", "/3", "/2"]);

    let other = report(&repository, &tenant, "site-b");
    assert_eq!(other.total_events, 2.0);
}

// ── Clear ──────────────────────────────────────────────────────────────

#[test]
fn clear_only_removes_one_owned_site() {
    let dir = TempDir::new("clear");
    let repository = SqliteGrowthRepository::open(dir.db_path()).unwrap();
    let tenant = owner("tenant-a");
    repository
        .register_site(&tenant, "site-a", "Site A")
        .unwrap();
    repository
        .register_site(&tenant, "site-b", "Site B")
        .unwrap();

    repository
        .collect(event("site-a", "page_view", "/"))
        .unwrap();
    repository
        .collect(event("site-a", "purchase", "/gracias"))
        .unwrap();
    repository
        .collect(event("site-b", "page_view", "/"))
        .unwrap();

    repository.clear(&tenant, "site-a").unwrap();

    assert_eq!(report(&repository, &tenant, "site-a").total_events, 0.0);
    assert_eq!(report(&repository, &tenant, "site-b").total_events, 1.0);
    // Clearing an unknown site is a not-found, and changes nothing.
    assert_eq!(
        repository.clear(&tenant, "site-c").unwrap_err(),
        not_found("site-c")
    );
    assert_eq!(report(&repository, &tenant, "site-b").total_events, 1.0);
}

// ── Persistence ────────────────────────────────────────────────────────

#[test]
fn events_survive_reopening_the_database() {
    let dir = TempDir::new("reopen");
    let tenant = owner("tenant-a");
    {
        let repository = SqliteGrowthRepository::open(dir.db_path()).unwrap();
        repository
            .register_site(&tenant, "site-a", "Site A")
            .unwrap();
        repository
            .collect(event("site-a", "purchase", "/gracias"))
            .unwrap();
    }
    let reopened = SqliteGrowthRepository::open(dir.db_path()).unwrap();
    let summary = report(&reopened, &tenant, "site-a");
    assert_eq!(summary.total_events, 1.0);
    assert_eq!(summary.recent_events[0].event_name, "purchase");
    assert_eq!(summary.recent_events[0].path, "/gracias");
}

// ── Tracker ────────────────────────────────────────────────────────────

#[test]
fn tracker_uses_the_configured_origin() {
    let dir = TempDir::new("tracker");
    let repository =
        SqliteGrowthRepository::open_with_options(dir.db_path(), 10, "https://studio.example")
            .unwrap();
    let tenant = owner("tenant-a");
    repository
        .register_site(&tenant, "site-a", "Site A")
        .unwrap();
    let script = repository.tracker_script("site-a").unwrap().unwrap();
    assert!(script.contains("var SITE_ID=\"site-a\";"));
    assert!(script.contains("var ENDPOINT=\"https://studio.example/api/growth/collect\";"));
    // The tracker stays public, but only for registered sites.
    assert_eq!(repository.tracker_script("site-b").unwrap(), None);
}

// ── Ownership isolation ────────────────────────────────────────────────

#[test]
fn owners_are_isolated_across_every_operation() {
    let dir = TempDir::new("isolation");
    let repository = SqliteGrowthRepository::open(dir.db_path()).unwrap();
    let alice = owner("alice");
    let bob = owner("bob");

    repository.register_site(&alice, "site-a", "Alice").unwrap();
    repository.register_site(&bob, "site-b", "Bob").unwrap();
    repository
        .collect(event("site-a", "page_view", "/a"))
        .unwrap();
    repository
        .collect(event("site-b", "page_view", "/b"))
        .unwrap();

    assert_eq!(repository.owner_of("site-a").unwrap(), Some(alice.clone()));
    assert_eq!(repository.owner_of("site-b").unwrap(), Some(bob.clone()));
    assert_eq!(repository.owner_of("site-missing").unwrap(), None);

    let alice_sites: Vec<String> = repository
        .list_sites(&alice)
        .unwrap()
        .into_iter()
        .map(|site| site.site_id)
        .collect();
    assert_eq!(alice_sites, vec!["site-a"]);

    // Every owner-scoped operation treats the other owner's site as missing.
    assert_eq!(
        repository
            .report(&bob, "site-a", GrowthRange::All, GrowthTrafficQuality::All)
            .unwrap_err(),
        not_found("site-a")
    );
    assert_eq!(
        repository
            .report(
                &alice,
                "site-b",
                GrowthRange::All,
                GrowthTrafficQuality::All
            )
            .unwrap_err(),
        not_found("site-b")
    );
    assert_eq!(
        repository.clear(&bob, "site-a").unwrap_err(),
        not_found("site-a")
    );
    assert_eq!(
        repository.delete_site(&bob, "site-a").unwrap_err(),
        not_found("site-a")
    );

    // Nothing was destroyed by the failed attempts.
    assert_eq!(report(&repository, &alice, "site-a").total_events, 1.0);
    assert_eq!(repository.list_sites(&alice).unwrap().len(), 1);
    assert_eq!(repository.owner_of("site-a").unwrap(), Some(alice));
}

// ── Registration ──────────────────────────────────────────────────────

#[test]
fn collect_rejects_unknown_sites_without_registering_them() {
    let dir = TempDir::new("unknown");
    let repository = SqliteGrowthRepository::open(dir.db_path()).unwrap();
    let tenant = owner("tenant-a");

    assert_eq!(
        repository
            .collect(event("ghost", "page_view", "/"))
            .unwrap_err(),
        not_found("ghost")
    );
    // Never auto-registers.
    assert_eq!(repository.owner_of("ghost").unwrap(), None);
    assert!(repository.list_sites(&tenant).unwrap().is_empty());
    assert_eq!(repository.tracker_script("ghost").unwrap(), None);
}

#[test]
fn register_site_persists_lists_and_deletes_with_cascade() {
    let dir = TempDir::new("register");
    let repository = SqliteGrowthRepository::open(dir.db_path()).unwrap();
    let tenant = owner("tenant-a");

    let site = repository
        .register_site(&tenant, "site-a", "  Site A  ")
        .unwrap();
    assert_eq!(site.site_id, "site-a");
    assert_eq!(site.owner_id, tenant);
    assert_eq!(site.label, "Site A");
    assert!(!site.created_at.is_empty());
    assert_eq!(repository.list_sites(&tenant).unwrap(), vec![site]);

    // Duplicates are rejected, even when another owner asks for the id.
    assert_eq!(
        repository
            .register_site(&tenant, "site-a", "Again")
            .unwrap_err(),
        GrowthError::SiteAlreadyExists("site-a".to_string())
    );
    assert_eq!(
        repository
            .register_site(&owner("tenant-b"), "site-a", "Stolen")
            .unwrap_err(),
        GrowthError::SiteAlreadyExists("site-a".to_string())
    );

    repository
        .collect(event("site-a", "page_view", "/"))
        .unwrap();
    repository
        .collect(event("site-a", "purchase", "/gracias"))
        .unwrap();

    repository.delete_site(&tenant, "site-a").unwrap();
    assert_eq!(repository.owner_of("site-a").unwrap(), None);
    assert_eq!(
        repository
            .report(
                &tenant,
                "site-a",
                GrowthRange::All,
                GrowthTrafficQuality::All
            )
            .unwrap_err(),
        not_found("site-a")
    );

    // The cascade removed the events: re-registering starts from zero.
    repository
        .register_site(&tenant, "site-a", "Again")
        .unwrap();
    assert_eq!(report(&repository, &tenant, "site-a").total_events, 0.0);

    repository.delete_site(&tenant, "site-a").unwrap();
    assert_eq!(
        repository.delete_site(&tenant, "site-a").unwrap_err(),
        not_found("site-a")
    );
}

#[test]
fn register_site_rejects_non_canonical_site_ids() {
    let dir = TempDir::new("site-id");
    let repository = SqliteGrowthRepository::open(dir.db_path()).unwrap();
    let tenant = owner("tenant-a");
    let long = "a".repeat(65);

    for raw in ["", "a", "bad site", "site!", "ñandú", long.as_str()] {
        assert!(
            matches!(
                repository.register_site(&tenant, raw, "Label"),
                Err(GrowthError::InvalidSiteId(_))
            ),
            "input {raw:?}"
        );
    }
    assert!(repository.register_site(&tenant, "site-a", "Label").is_ok());
}

// ── Legacy migration ──────────────────────────────────────────────────

#[test]
fn legacy_database_backfill_preserves_events_under_operator() {
    let dir = TempDir::new("legacy");
    {
        let connection = rusqlite::Connection::open(dir.db_path()).unwrap();
        connection
            .execute_batch(
                "CREATE TABLE growth_events (
                     seq INTEGER PRIMARY KEY AUTOINCREMENT,
                     site_id TEXT NOT NULL,
                     json TEXT NOT NULL
                 );",
            )
            .unwrap();
        let rows = [
            stored_event("ev-1", "site-a", "page_view", "/"),
            stored_event("ev-2", "site-a", "purchase", "/gracias"),
            stored_event("ev-3", "site-b", "page_view", "/b"),
        ];
        for record in rows {
            connection
                .execute(
                    "INSERT INTO growth_events (site_id, json) VALUES (?1, ?2)",
                    rusqlite::params![record.site_id, serde_json::to_string(&record).unwrap()],
                )
                .unwrap();
        }
    }

    let repository = SqliteGrowthRepository::open(dir.db_path()).unwrap();
    let operator = owner(LEGACY_OWNER_ID);

    assert_eq!(
        repository.owner_of("site-a").unwrap(),
        Some(operator.clone())
    );
    assert_eq!(
        repository.owner_of("site-b").unwrap(),
        Some(operator.clone())
    );
    let mut sites: Vec<String> = repository
        .list_sites(&operator)
        .unwrap()
        .into_iter()
        .map(|site| site.site_id)
        .collect();
    sites.sort();
    assert_eq!(sites, vec!["site-a", "site-b"]);

    assert_eq!(report(&repository, &operator, "site-a").total_events, 2.0);
    assert_eq!(report(&repository, &operator, "site-b").total_events, 1.0);

    // The migrated table now enforces the foreign key and the cascade.
    repository.delete_site(&operator, "site-b").unwrap();
    repository
        .register_site(&operator, "site-b", "Recreated")
        .unwrap();
    assert_eq!(report(&repository, &operator, "site-b").total_events, 0.0);

    // Reopening is idempotent: no duplicate site rows, no lost events.
    drop(repository);
    let reopened = SqliteGrowthRepository::open(dir.db_path()).unwrap();
    assert_eq!(report(&reopened, &operator, "site-a").total_events, 2.0);
    assert_eq!(reopened.list_sites(&operator).unwrap().len(), 2);
}
