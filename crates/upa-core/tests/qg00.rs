//! End-to-end `QG-00` evaluation over the constitution aggregate.

use serde_json::{json, Value};
use upa_core::{CivilDate, Constitution, Gate, GateOutcome, ProjectState, Qg00, ViolationCode};

fn activation_json() -> Value {
    json!({
        "schema": "upa/activation/v1",
        "project": {
            "code": "acme-landing",
            "public_name": "Acme Landing",
            "locale_default": "en",
            "locales_supported": ["en", "es"],
            "direction": "ltr"
        },
        "execution": {
            "mode": "MARKETPLACE",
            "delivery": "BATCHED",
            "state_file": "PROJECT_STATE.json",
            "stop_on_gate_fail": true,
            "max_clarifying_questions": 3
        },
        "runtime": { "web": true, "native": false, "hosted": false },
        "targets": {
            "level": "FLOOR",
            "engines": ["A-current", "C-current"],
            "verified_at": "2026-11-24",
            "staleness_limit_days": 45
        },
        "stack": {
            "web": "static",
            "bundler": "vite",
            "package_manager": "pnpm",
            "versions_pinned": true
        },
        "contracts": {
            "zero_third_party_deps": true,
            "vanilla_css_source": true,
            "utilities_framework_as_consumer": false,
            "strict_types": true,
            "signals_first": true,
            "progressive_enhancement": true,
            "native_first_animation": true
        },
        "budgets": {
            "web": {
                "initial_transfer_kb": 1200.0,
                "initial_with_video_kb": 3500.0,
                "css_gzip_kb": 60.0,
                "critical_inline_raw_kb": 8.0,
                "js_route_gzip_kb": 170.0,
                "fonts_kb": 120.0,
                "lcp_ms_p75": 2000.0,
                "inp_ms_p75": 150.0,
                "cls_p75": 0.05,
                "ttfb_ms_p75": 600.0,
                "theme_switch_ms_p95": 16.0,
                "fouc_ms": 0.0
            }
        },
        "jurisdiction": {
            "primary": "EU",
            "accessibility_act_applies": true,
            "consumer_digital_sales": false,
            "ai_disclosure_required": false
        },
        "ai_policy": {
            "generative_assets": "allowed-with-disclosure",
            "generative_body_text": "forbidden",
            "provenance_credentials": true,
            "network_after_download": false
        },
        "commerce": {
            "model": "MoR",
            "price_source": "catalogo-unico",
            "licenses": ["personal", "commercial"],
            "refund_policy_days": 14
        },
        "skills": [{ "id": "s1", "domain": "typography" }]
    })
}

fn baseline_json() -> Value {
    json!({
        "$schema": "upa/baseline-registry/v1",
        "verifiedAt": "2026-11-24",
        "operationalDate": "2026-12-15",
        "stalenessDays": 21,
        "stalenessLimit": 45,
        "state": "FRESH",
        "expiresAt": "2027-01-08",
        "engines": {
            "A": { "stable": "158", "released": "2026-11-17" },
            "B": { "stable": "158", "released": "2026-11-19" },
            "C": { "stable": "161", "released": "2026-11-24" },
            "D": { "stable": "27.2", "released": "2026-10-26" }
        },
        "features": [
            {
                "key": "scroll-driven-animations",
                "status": "newly",
                "engines": { "A": "115", "C": "159", "D": "26" },
                "fallbackRequired": false,
                "fallbackStrategy": "static final state",
                "verifiedBy": "T0-registry",
                "confidence": "high"
            }
        ],
        "conflicts": []
    })
}

fn state_json() -> Value {
    json!({
        "$schema": "upa/project-state/v1",
        "system": "UPA-2027",
        "systemVersion": "1.0.0",
        "project": "acme-landing",
        "executionMode": "MARKETPLACE",
        "operationalDate": "2026-12-15",
        "baselineVerifiedAt": "2026-11-24",
        "registryState": "FRESH",
        "target": "FLOOR",
        "runtimes": { "web": true, "native": false, "hosted": false },
        "currentBatch": "B00",
        "phases": { "P00": "PASS", "P01": "PENDING" },
        "gates": {
            "QG-00": {
                "result": "PASS",
                "evidence": "docs/evidence/qg00.json",
                "at": "2026-12-15T10:00:00Z"
            }
        },
        "batches": [],
        "risksOpen": [],
        "inferredDecisions": [],
        "signature": null
    })
}

fn constitution(activation: Value, baseline: Value, state: Value, today: &str) -> Constitution {
    Constitution::new(
        serde_json::from_value(activation).expect("activation fixture"),
        serde_json::from_value(baseline).expect("baseline fixture"),
        Some(serde_json::from_value::<ProjectState>(state).expect("state fixture")),
        CivilDate::parse(today).expect("date fixture"),
    )
}

fn codes(outcome: &GateOutcome) -> Vec<ViolationCode> {
    outcome
        .violations()
        .iter()
        .map(|violation| violation.code)
        .collect()
}

#[test]
fn qg00_passes_with_a_fresh_registry() {
    let constitution = constitution(
        activation_json(),
        baseline_json(),
        state_json(),
        "2026-12-15",
    );
    assert_eq!(
        constitution.rules().registry_state,
        Some(upa_core::RegistryState::Fresh)
    );
    let outcome = Qg00.evaluate(&constitution);
    assert!(outcome.is_pass(), "expected PASS, got {outcome:?}");
    assert_eq!(outcome.gate(), upa_core::GateId::Qg00);
}

#[test]
fn qg00_fails_when_the_registry_expired() {
    let constitution = constitution(
        activation_json(),
        baseline_json(),
        state_json(),
        "2027-02-01",
    );
    let outcome = Qg00.evaluate(&constitution);
    assert!(!outcome.is_pass());
    assert!(codes(&outcome).contains(&ViolationCode::RegistryExpired));
}

#[test]
fn qg00_stale_on_the_expiry_day_requires_tested_fallbacks() {
    let mut baseline = baseline_json();
    baseline["operationalDate"] = json!("2027-01-08");
    baseline["stalenessDays"] = json!(45);
    baseline["state"] = json!("STALE");
    let mut state = state_json();
    state["operationalDate"] = json!("2027-01-08");
    state["registryState"] = json!("STALE");

    let stale = constitution(
        activation_json(),
        baseline.clone(),
        state.clone(),
        "2027-01-08",
    );
    assert_eq!(
        stale.rules().registry_state,
        Some(upa_core::RegistryState::Stale)
    );
    let outcome = Qg00.evaluate(&stale);
    assert!(!outcome.is_pass());
    assert!(codes(&outcome).contains(&ViolationCode::RegistryStale));

    baseline["features"][0]["fallbackTested"] = json!(true);
    let recovered = constitution(activation_json(), baseline, state, "2027-01-08");
    let outcome = Qg00.evaluate(&recovered);
    assert!(outcome.is_pass(), "expected PASS, got {outcome:?}");
}

#[test]
fn qg00_fails_on_unresolved_activation_fields() {
    let mut activation = activation_json();
    activation["project"]["public_name"] = json!("REQUERIDO");
    let constitution = constitution(activation, baseline_json(), state_json(), "2026-12-15");
    let outcome = Qg00.evaluate(&constitution);
    assert!(!outcome.is_pass());
    assert!(codes(&outcome).contains(&ViolationCode::PlaceholderUnresolved));
}

#[test]
fn qg00_fails_when_a_load_bearing_feature_has_no_tested_fallback() {
    let mut baseline = baseline_json();
    baseline["features"] = json!([{
        "key": "anchor-positioning",
        "status": "limited",
        "engines": { "A": "157", "D": "27", "C": null },
        "fallbackRequired": true,
        "fallbackStrategy": "static positioning under the trigger",
        "loadBearing": true
    }]);
    let constitution = constitution(activation_json(), baseline, state_json(), "2026-12-15");
    let outcome = Qg00.evaluate(&constitution);
    assert!(!outcome.is_pass());
    assert!(codes(&outcome).contains(&ViolationCode::LoadBearingWithoutFallback));
}

#[test]
fn qg00_fails_when_project_state_disagrees() {
    let mut state = state_json();
    state["target"] = json!("EVERGREEN");
    let constitution = constitution(activation_json(), baseline_json(), state, "2026-12-15");
    let outcome = Qg00.evaluate(&constitution);
    assert!(!outcome.is_pass());
    assert!(codes(&outcome).contains(&ViolationCode::ProjectStateInconsistent));
}

#[test]
fn qg00_reports_a_notice_when_activation_anchor_differs_from_the_registry() {
    let mut activation = activation_json();
    activation["targets"]["verified_at"] = json!("2026-12-01");
    let constitution = constitution(activation, baseline_json(), state_json(), "2026-12-15");
    assert!(constitution
        .rules()
        .notices
        .iter()
        .any(|notice| notice.contains("registry prevails")));
    assert!(Qg00.evaluate(&constitution).is_pass());
}
