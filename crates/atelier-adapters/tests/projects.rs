//! Integration tests of the SQLite project library.
//!
//! Each test opens a throwaway SQLite database under a unique temporary
//! directory and removes the directory on drop. Standard library only.

#![cfg(feature = "server")]

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

use atelier_adapters::SqliteProjectRepository;
use atelier_core::model::{
    BrandKitDna, LiveTemplateArchetype, MarketingSubFormat, SavedStudioProject, TextEffectPreset,
};
use atelier_core::ports::{Favorites, ProjectRepository, StoreError};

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
            "atelier-projects-{label}-{}-{nanos}-{counter}",
            std::process::id()
        ));
        fs::create_dir_all(&root).unwrap();
        Self { root }
    }

    fn db_path(&self) -> PathBuf {
        self.root.join("atelier.sqlite")
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// Opens a fresh database. The tuple order matters: the repository is dropped
/// before the directory, so the connection closes before cleanup.
fn repository(label: &str) -> (TempDir, SqliteProjectRepository) {
    let dir = TempDir::new(label);
    let repo = SqliteProjectRepository::open(dir.db_path()).unwrap();
    (dir, repo)
}

// ── Fixtures ────────────────────────────────────────────────────────────

fn project(id: &str, name: &str, updated_at: &str) -> SavedStudioProject {
    SavedStudioProject {
        id: id.to_string(),
        name: name.to_string(),
        updated_at: updated_at.to_string(),
        product_id: "021".to_string(),
        style_id: "001".to_string(),
        format: LiveTemplateArchetype::Brandkit,
        marketing_sub_format: Some(MarketingSubFormat::PosterBundle),
        text_effect: Some(TextEffectPreset::None),
        text_tracking: Some(-0.02),
        vector_asset_id: Some("vec-atelier-crest".to_string()),
        font_collection_id: Some(Some("swiss-grotesk".to_string())),
        project_notes: Some("notes".to_string()),
        brand_name: "Atelier Kinetix".to_string(),
        badge: "Badge".to_string(),
        headline: "Headline".to_string(),
        subheadline: "Sub".to_string(),
        cta_primary: "CTA".to_string(),
        cta_secondary: "CTA2".to_string(),
        author: "Author".to_string(),
        module_titles: vec!["01. Module".to_string()],
        custom_accent: "#000000".to_string(),
        custom_radius_px: None,
        checked_qa_ids: vec!["A1".to_string()],
    }
}

fn brand_dna() -> BrandKitDna {
    BrandKitDna {
        brand_name: "Atelier Kinetix".to_string(),
        tagline: "Systems".to_string(),
        website_url: "https://example.com".to_string(),
        primary_color: "#111111".to_string(),
        secondary_color: "#222222".to_string(),
        font_collection_id: "swiss-grotesk".to_string(),
        vector_asset_id: "vec-atelier-crest".to_string(),
        voice_notes: "Sober".to_string(),
    }
}

fn favorites() -> Favorites {
    Favorites {
        product_ids: vec!["021".to_string()],
        style_ids: vec!["087".to_string()],
    }
}

// ── Migration and persistence ───────────────────────────────────────────

#[test]
fn open_migrates_idempotently_and_persists_across_connections() {
    let dir = TempDir::new("migrate");
    {
        let repo = SqliteProjectRepository::open(dir.db_path()).unwrap();
        repo.save(project("PRJ-1", "One", "2026-12-17T10:00:00.000Z"))
            .unwrap();
    }

    // Reopening runs the same migration again without losing data.
    let repo = SqliteProjectRepository::open(dir.db_path()).unwrap();
    let listed = repo.list().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, "PRJ-1");
}

#[test]
fn open_failures_do_not_leak_the_database_path() {
    let dir = TempDir::new("open-failure");
    let missing = dir.root.join("missing").join("atelier.sqlite");

    let error = SqliteProjectRepository::open(&missing).err().unwrap();
    let rendered = error.to_string();
    assert!(
        !rendered.contains(&dir.root.display().to_string()),
        "{rendered}"
    );
    assert!(!rendered.contains("atelier.sqlite"), "{rendered}");
}

// ── Projects ───────────────────────────────────────────────────────────

#[test]
fn save_list_and_delete_round_trip() {
    let (_dir, repo) = repository("projects");
    assert!(repo.list().unwrap().is_empty());

    repo.save(project("PRJ-1", "Older", "2026-12-17T09:00:00.000Z"))
        .unwrap();
    repo.save(project("PRJ-2", "Newer", "2026-12-17T10:00:00.000Z"))
        .unwrap();

    let ids: Vec<String> = repo
        .list()
        .unwrap()
        .into_iter()
        .map(|project| project.id)
        .collect();
    assert_eq!(ids, ["PRJ-2", "PRJ-1"]);

    // Saving an existing id updates it in place and moves it first.
    repo.save(project("PRJ-1", "Renamed", "2026-12-17T11:00:00.000Z"))
        .unwrap();
    let listed = repo.list().unwrap();
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0].id, "PRJ-1");
    assert_eq!(listed[0].name, "Renamed");

    repo.delete("PRJ-1").unwrap();
    assert_eq!(repo.list().unwrap().len(), 1);
    assert_eq!(
        repo.delete("PRJ-1").unwrap_err(),
        StoreError::NotFound("PRJ-1".to_string())
    );
}

// ── Brand DNA and favorites ────────────────────────────────────────────

#[test]
fn brand_dna_and_favorites_upsert() {
    let (_dir, repo) = repository("brand");

    // Before anything is stored, the adapter serves the browser defaults.
    let default = repo.brand_dna().unwrap();
    assert_eq!(default.brand_name, "Atelier Kinetix");
    assert_eq!(default.vector_asset_id, "vec-atelier-crest");
    assert_eq!(repo.favorites().unwrap(), Favorites::default());

    let mut dna = brand_dna();
    repo.save_brand_dna(dna.clone()).unwrap();
    assert_eq!(repo.brand_dna().unwrap(), dna);

    dna.primary_color = "#000000".to_string();
    repo.save_brand_dna(dna.clone()).unwrap();
    assert_eq!(repo.brand_dna().unwrap(), dna);

    repo.save_favorites(favorites()).unwrap();
    assert_eq!(repo.favorites().unwrap(), favorites());

    let changed = Favorites {
        product_ids: vec!["001".to_string()],
        style_ids: Vec::new(),
    };
    repo.save_favorites(changed.clone()).unwrap();
    assert_eq!(repo.favorites().unwrap(), changed);
}

// ── Backup ─────────────────────────────────────────────────────────────

#[test]
fn backup_matches_the_browser_document_shape() {
    let (_dir, repo) = repository("backup");
    repo.save(project("PRJ-1", "One", "2026-12-17T10:00:00.000Z"))
        .unwrap();
    repo.save_brand_dna(brand_dna()).unwrap();
    repo.save_favorites(favorites()).unwrap();

    let backup = repo.export_backup().unwrap();

    // Pretty-printed with two spaces and the TypeScript key order.
    assert!(backup.starts_with("{\n  \"exportedAt\": \""), "{backup}");
    assert!(backup.contains("\n  \"brandKitDna\": {"), "{backup}");
    assert!(backup.contains("\n  \"projects\": ["), "{backup}");

    let value: Value = serde_json::from_str(&backup).unwrap();
    assert_eq!(value.as_object().unwrap().len(), 5);
    assert_eq!(value["brandKitDna"]["brandName"], "Atelier Kinetix");
    assert_eq!(value["projects"][0]["id"], "PRJ-1");
    assert_eq!(value["favoriteProductIds"], json!(["021"]));
    assert_eq!(value["favoriteStyleIds"], json!(["087"]));

    let exported_at = value["exportedAt"].as_str().unwrap();
    assert_eq!(exported_at.len(), 24, "{exported_at}");
    assert!(exported_at.ends_with('Z'));
    assert_eq!(&exported_at[4..5], "-");
    assert_eq!(&exported_at[10..11], "T");
}

#[test]
fn import_restores_a_full_backup() {
    let (_source_dir, source) = repository("import-source");
    source
        .save(project("PRJ-1", "One", "2026-12-17T10:00:00.000Z"))
        .unwrap();
    source
        .save(project("PRJ-2", "Two", "2026-12-17T11:00:00.000Z"))
        .unwrap();
    source.save_brand_dna(brand_dna()).unwrap();
    source.save_favorites(favorites()).unwrap();
    let backup = source.export_backup().unwrap();

    let (_target_dir, target) = repository("import-target");
    target.import_backup(&backup).unwrap();

    assert_eq!(target.list().unwrap(), source.list().unwrap());
    assert_eq!(target.brand_dna().unwrap(), source.brand_dna().unwrap());
    assert_eq!(target.favorites().unwrap(), source.favorites().unwrap());
}

#[test]
fn import_rejects_invalid_documents_without_touching_state() {
    let (_dir, repo) = repository("import-invalid");
    repo.save(project("PRJ-1", "One", "2026-12-17T10:00:00.000Z"))
        .unwrap();
    let before = repo.list().unwrap();

    for raw in [
        "not json",
        "[]",
        "null",
        r#"{"projects": "nope"}"#,
        r#"{"projects": [{"id": "PRJ-9"}]}"#,
    ] {
        assert!(
            matches!(repo.import_backup(raw), Err(StoreError::InvalidPayload(_))),
            "document {raw} should be rejected"
        );
    }

    assert_eq!(repo.list().unwrap(), before);
}

#[test]
fn import_applies_only_the_sections_present() {
    let (_dir, repo) = repository("import-partial");
    repo.save(project("PRJ-OLD", "Old", "2026-12-17T08:00:00.000Z"))
        .unwrap();
    repo.save_brand_dna(brand_dna()).unwrap();
    repo.save_favorites(favorites()).unwrap();

    // Only `projects` is present: the list is replaced, the rest is kept.
    repo.import_backup(r#"{"projects": []}"#).unwrap();
    assert!(repo.list().unwrap().is_empty());
    assert_eq!(repo.brand_dna().unwrap(), brand_dna());
    assert_eq!(repo.favorites().unwrap(), favorites());

    // Only one favorites list is present: the other one is kept.
    repo.import_backup(r#"{"favoriteProductIds": ["001"]}"#)
        .unwrap();
    let favorites = repo.favorites().unwrap();
    assert_eq!(favorites.product_ids, ["001"]);
    assert_eq!(favorites.style_ids, ["087"]);
}

// ── Concurrency ────────────────────────────────────────────────────────

#[test]
fn concurrent_reads_share_the_arc() {
    let (_dir, repo) = repository("concurrent");
    repo.save(project("PRJ-1", "One", "2026-12-17T10:00:00.000Z"))
        .unwrap();

    let repo: Arc<dyn ProjectRepository> = Arc::new(repo);
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let repo = Arc::clone(&repo);
            std::thread::spawn(move || repo.list().unwrap().len())
        })
        .collect();

    for handle in handles {
        assert_eq!(handle.join().unwrap(), 1);
    }
}
