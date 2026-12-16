//! Static parity fixtures extracted from the Atelier Angular app.
//!
//! The fixtures are snapshots of TypeScript data modules, not runtime
//! goldens. Provenance, source paths, and counts are documented in
//! `tests/fixtures/atelier-angular/README.md`.

use serde_json::Value;

fn fixture(name: &str) -> Value {
    let raw = match name {
        "products.json" => include_str!("fixtures/atelier-angular/products.json"),
        "styles.json" => include_str!("fixtures/atelier-angular/styles.json"),
        "compatibility.json" => include_str!("fixtures/atelier-angular/compatibility.json"),
        "bundles.json" => include_str!("fixtures/atelier-angular/bundles.json"),
        "vector-library.json" => include_str!("fixtures/atelier-angular/vector-library.json"),
        "freelancer-starter.json" => {
            include_str!("fixtures/atelier-angular/freelancer-starter.json")
        }
        other => panic!("unknown fixture: {other}"),
    };
    serde_json::from_str(raw).unwrap_or_else(|error| panic!("{name} is not valid JSON: {error}"))
}

fn count(fixture: &Value, key: &str) -> usize {
    fixture[key]
        .as_array()
        .unwrap_or_else(|| panic!("{key} is not an array"))
        .len()
}

#[test]
fn products_fixture_matches_source_counts() {
    let products = fixture("products.json");
    assert_eq!(count(&products, "INFOPRODUCT_CATALOG"), 150);
    assert_eq!(count(&products, "LICENSE_TIERS"), 5);
    assert_eq!(count(&products, "QA_CHECKLIST"), 20);
}

#[test]
fn styles_fixture_matches_source_counts() {
    let styles = fixture("styles.json");
    assert_eq!(count(&styles, "VISUAL_STYLES"), 183);
}

#[test]
fn compatibility_fixture_matches_source_counts() {
    let compatibility = fixture("compatibility.json");
    assert_eq!(count(&compatibility, "COMPATIBILITY_MATRIX"), 120);
}

#[test]
fn bundles_fixture_matches_source_counts() {
    let bundles = fixture("bundles.json");
    assert_eq!(count(&bundles, "STRATEGIC_BUNDLES"), 26);
    assert_eq!(count(&bundles, "INDUSTRY_ECOSYSTEMS"), 10);
    assert_eq!(count(&bundles, "PACKAGING_TIERS"), 3);
}

#[test]
fn vector_library_fixture_matches_source_counts() {
    let vectors = fixture("vector-library.json");
    assert_eq!(count(&vectors, "VECTOR_ASSETS"), 20);
    assert_eq!(count(&vectors, "TEXT_EFFECT_PRESETS"), 6);
    assert_eq!(count(&vectors, "FONT_FOUNDRY_COLLECTIONS"), 6);
    assert_eq!(count(&vectors, "MARKETING_SUBFORMATS"), 6);
    assert_eq!(count(&vectors, "AI_FLOW_PRESETS"), 5);
}

#[test]
fn freelancer_starter_fixture_matches_service_defaults() {
    let starter = fixture("freelancer-starter.json");
    assert_eq!(count(&starter, "clients"), 3);
    assert_eq!(count(&starter, "tasks"), 3);
    assert_eq!(count(&starter, "habits"), 3);
    assert_eq!(count(&starter, "calendarEvents"), 3);
}
