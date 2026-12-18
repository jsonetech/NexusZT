//! Integration tests of the SQLite growth analytics store.
//!
//! Each test opens a throwaway SQLite database under a unique temporary
//! directory and removes the directory on drop. Standard library only.

#![cfg(feature = "server")]

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use atelier_adapters::growth::DEFAULT_MAX_EVENTS_PER_SITE;
use atelier_adapters::SqliteGrowthRepository;
use atelier_core::model::growth::{GrowthRange, GrowthTrafficClass, GrowthTrafficQuality};
use atelier_core::ports::{GrowthEventInput, GrowthRepository};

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
    site: &str,
) -> atelier_core::model::growth::GrowthReportSummary {
    repository
        .report(site, GrowthRange::All, GrowthTrafficQuality::All)
        .unwrap()
}

// ── Collection and reporting ────────────────────────────────────────────

#[test]
fn collect_persists_and_reports_events() {
    let dir = TempDir::new("collect");
    let repository = SqliteGrowthRepository::open(dir.db_path()).unwrap();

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

    let summary = report(&repository, "site-a");
    assert_eq!(summary.total_events, 3.0);
    assert_eq!(summary.human_events, 2.0);
    assert_eq!(summary.bot_events, 1.0);
    assert_eq!(summary.event_counts["page_view"], 2);
    assert_eq!(summary.bot_categories[0].name, "Search Crawler");
    // Newest first.
    assert_eq!(summary.recent_events[0].path, "/api/probe");
    assert_eq!(summary.recent_events[2].path, "/");
    assert_eq!(report(&repository, "site-b").total_events, 0.0);
}

#[test]
fn collect_classifies_the_user_agent() {
    let dir = TempDir::new("ua");
    let repository = SqliteGrowthRepository::open(dir.db_path()).unwrap();

    let mut mobile = event("site-a", "page_view", "/");
    mobile.user_agent = Some(
        "Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) Mobile/15E148 Safari/604.1"
            .to_string(),
    );
    repository.collect(mobile).unwrap();

    let mut tablet_hint = event("site-a", "page_view", "/");
    tablet_hint.device_hint = Some("tablet".to_string());
    repository.collect(tablet_hint).unwrap();

    let summary = report(&repository, "site-a");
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

    let summary = report(&repository, "site-a");
    assert_eq!(summary.total_events, 3.0);
    // The three newest survive, newest first.
    let paths: Vec<&str> = summary
        .recent_events
        .iter()
        .map(|event| event.path.as_str())
        .collect();
    assert_eq!(paths, vec!["/4", "/3", "/2"]);

    let other = report(&repository, "site-b");
    assert_eq!(other.total_events, 2.0);
}

// ── Clear ──────────────────────────────────────────────────────────────

#[test]
fn clear_only_removes_one_site() {
    let dir = TempDir::new("clear");
    let repository = SqliteGrowthRepository::open(dir.db_path()).unwrap();

    repository
        .collect(event("site-a", "page_view", "/"))
        .unwrap();
    repository
        .collect(event("site-a", "purchase", "/gracias"))
        .unwrap();
    repository
        .collect(event("site-b", "page_view", "/"))
        .unwrap();

    repository.clear("site-a").unwrap();

    assert_eq!(report(&repository, "site-a").total_events, 0.0);
    assert_eq!(report(&repository, "site-b").total_events, 1.0);
    // Clearing an unknown site is a no-op.
    repository.clear("site-c").unwrap();
    assert_eq!(report(&repository, "site-b").total_events, 1.0);
}

// ── Persistence ────────────────────────────────────────────────────────

#[test]
fn events_survive_reopening_the_database() {
    let dir = TempDir::new("reopen");
    {
        let repository = SqliteGrowthRepository::open(dir.db_path()).unwrap();
        repository
            .collect(event("site-a", "purchase", "/gracias"))
            .unwrap();
    }
    let reopened = SqliteGrowthRepository::open(dir.db_path()).unwrap();
    let summary = report(&reopened, "site-a");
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
    let script = repository.tracker_script("site-a").unwrap();
    assert!(script.contains("var SITE_ID=\"site-a\";"));
    assert!(script.contains("var ENDPOINT=\"https://studio.example/api/growth/collect\";"));
}
