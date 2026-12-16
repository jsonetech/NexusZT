//! Typed parity and round-trip tests for the Atelier domain model.
//!
//! Every fixture from `tests/fixtures/atelier-angular/` is deserialized into
//! its Rust types, checked for exact counts and representative values, then
//! serialized back and compared with the original JSON. The comparison treats
//! `3` and `3.0` as equal because TypeScript `number` is an `f64` while
//! `serde_json` keeps integer and float representations distinct.

use std::fmt::Debug;

use atelier_core::*;
use serde::{de::DeserializeOwned, Serialize};
use serde_json::{json, Value};

const PRODUCTS: &str = include_str!("fixtures/atelier-angular/products.json");
const STYLES: &str = include_str!("fixtures/atelier-angular/styles.json");
const COMPATIBILITY: &str = include_str!("fixtures/atelier-angular/compatibility.json");
const BUNDLES: &str = include_str!("fixtures/atelier-angular/bundles.json");
const VECTOR_LIBRARY: &str = include_str!("fixtures/atelier-angular/vector-library.json");
const FREELANCER_STARTER: &str = include_str!("fixtures/atelier-angular/freelancer-starter.json");

fn parse(raw: &str) -> Value {
    serde_json::from_str(raw).expect("fixture must be valid JSON")
}

fn section<T>(fixture: &Value, key: &str) -> Vec<T>
where
    T: DeserializeOwned,
{
    serde_json::from_value(fixture[key].clone())
        .unwrap_or_else(|error| panic!("{key} does not match the Rust model: {error}"))
}

/// Structural equality that compares numbers by value, not by representation.
fn json_eq(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(x, y)| json_eq(x, y))
        }
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len()
                && a.iter()
                    .all(|(key, value)| b.get(key).is_some_and(|other| json_eq(value, other)))
        }
        _ => left == right,
    }
}

/// Deserializes, re-serializes, and checks the fixture survived unchanged.
fn assert_round_trip<T>(raw: &Value, label: &str)
where
    T: Serialize + DeserializeOwned + PartialEq + Debug,
{
    let model: T = serde_json::from_value(raw.clone())
        .unwrap_or_else(|error| panic!("{label} does not match the Rust model: {error}"));
    let encoded = serde_json::to_value(&model).expect("model must serialize");
    assert!(
        json_eq(raw, &encoded),
        "{label} changed after a serde_json round-trip\noriginal: {raw}\nencoded: {encoded}"
    );
    let decoded: T = serde_json::from_value(encoded).expect("re-encoded model must deserialize");
    assert_eq!(model, decoded, "{label} typed round-trip mismatch");
}

#[test]
fn products_fixture_maps_to_catalog_types() {
    let fixture = parse(PRODUCTS);
    let catalog: Vec<InfoproductTemplate> = section(&fixture, "INFOPRODUCT_CATALOG");
    let licenses: Vec<LicenseTier> = section(&fixture, "LICENSE_TIERS");
    let checklist: Vec<QaChecklistItem> = section(&fixture, "QA_CHECKLIST");

    assert_eq!(catalog.len(), 150);
    assert_eq!(licenses.len(), 5);
    assert_eq!(checklist.len(), 20);

    let first = &catalog[0];
    assert_eq!(first.id, "001");
    assert_eq!(first.niche, ProductNiche::Consultoria);
    assert_eq!(first.tier, ProductTier::UltraHigh);
    assert_eq!(first.default_archetype, LiveTemplateArchetype::Editorial);
    assert_eq!(first.complexity, 1.0);
    assert_eq!(first.interactivity, 0.9);
    assert_eq!(first.price_eur, 1997.0);
    assert_eq!(first.sample_content.brand_name, "Meridian Partners");
    assert_eq!(first.sample_content.metrics.len(), 3);
    assert_eq!(first.sample_content.metrics[0].label, "Ahorro en diseño");
    assert!(first.value_stack.is_none());
    assert!(first.execution_days.is_none());

    assert_eq!(licenses[0].id, "L1");
    assert_eq!(licenses[0].multiplier, 1.0);
    assert_eq!(licenses[1].multiplier, 1.8);
    assert_eq!(checklist[0].id, "A1");
    assert_eq!(checklist[0].category, "Coherencia Visual");
}

#[test]
fn styles_fixture_maps_to_visual_style_types() {
    let fixture = parse(STYLES);
    let styles: Vec<VisualStyle> = section(&fixture, "VISUAL_STYLES");

    assert_eq!(styles.len(), 183);

    let first = &styles[0];
    assert_eq!(first.id, "001");
    assert_eq!(first.code, "EST-001");
    assert_eq!(first.name, "BENTO GRID");
    assert_eq!(first.collection, VisualStyleCollection::Base);
    assert_eq!(first.commercial_rating, 5.0);
    assert_eq!(first.min_price_eur, 297.0);
    assert_eq!(first.tokens.radius_px, 14.0);
    assert_eq!(first.tokens.border_width_px, 1.0);
    assert!(first.tokens.is_dark);
    assert_eq!(first.tokens.effect_style, StyleEffectKind::Organic);
    assert_eq!(first.msd_specs.core_components.len(), 4);
    assert!(first.css_variables_map.is_none());
}

#[test]
fn compatibility_fixture_maps_to_compatibility_types() {
    let fixture = parse(COMPATIBILITY);
    let matrix: Vec<CompatibilityMatch> = section(&fixture, "COMPATIBILITY_MATRIX");

    assert_eq!(matrix.len(), 120);

    let first = &matrix[0];
    assert_eq!(first.id, "CMP-001");
    assert_eq!(first.product_name, "BRAND KIT COMPLETO");
    assert_eq!(first.part, CompatibilityPart::Uht);
    assert_eq!(first.primary_style_id, "001");
    assert_eq!(first.linked_product_id.as_deref(), Some("021"));
    assert_eq!(
        matrix
            .iter()
            .filter(|entry| entry.linked_product_id.is_some())
            .count(),
        16
    );
}

#[test]
fn bundles_fixture_maps_to_bundle_types() {
    let fixture = parse(BUNDLES);
    let bundles: Vec<StrategicBundle> = section(&fixture, "STRATEGIC_BUNDLES");
    let ecosystems: Vec<IndustryEcosystem> = section(&fixture, "INDUSTRY_ECOSYSTEMS");
    let packaging: Vec<PackagingTierSpec> = section(&fixture, "PACKAGING_TIERS");

    assert_eq!(bundles.len(), 26);
    assert_eq!(ecosystems.len(), 10);
    assert_eq!(packaging.len(), 3);

    let first = &bundles[0];
    assert_eq!(first.id, "A-001");
    assert_eq!(first.packaging_tier, PackagingTierId::Reserve);
    assert_eq!(first.included_products.len(), 5);
    assert_eq!(first.total_value_eur, 4785.0);
    assert_eq!(first.bundle_price_eur, 1997.0);
    assert_eq!(first.savings_percent, 58.0);

    assert_eq!(ecosystems[0].id, "IND-01");
    assert_eq!(ecosystems[0].industry, "STARTUP & TECH");
    assert_eq!(ecosystems[0].tiers.len(), 4);
    assert_eq!(ecosystems[0].tiers[0].price_eur, 997.0);

    assert_eq!(packaging[0].id, PackagingTierId::Archive);
    assert_eq!(packaging[0].colors.len(), 3);
    assert_eq!(packaging[0].unboxing_steps.len(), 4);
}

#[test]
fn vector_library_fixture_maps_to_vector_types() {
    let fixture = parse(VECTOR_LIBRARY);
    let assets: Vec<VectorAssetItem> = section(&fixture, "VECTOR_ASSETS");
    let effects: Vec<TextEffectSpec> = section(&fixture, "TEXT_EFFECT_PRESETS");
    let foundries: Vec<FontFoundryCollection> = section(&fixture, "FONT_FOUNDRY_COLLECTIONS");
    let formats: Vec<MarketingFormatMeta> = section(&fixture, "MARKETING_SUBFORMATS");
    let flows: Vec<AiFlowPreset> = section(&fixture, "AI_FLOW_PRESETS");

    assert_eq!(assets.len(), 20);
    assert_eq!(effects.len(), 6);
    assert_eq!(foundries.len(), 6);
    assert_eq!(formats.len(), 6);
    assert_eq!(flows.len(), 5);

    let first = &assets[0];
    assert_eq!(first.id, "vec-atelier-crest");
    assert_eq!(first.category, VectorCategory::SellosYEmblemas);
    assert_eq!(first.tags.len(), 4);
    assert_eq!(first.primitives.len(), 3);
    let primitive = &first.primitives[0];
    assert_eq!(primitive.kind, VectorPrimitiveKind::Rect);
    assert_eq!(primitive.stroke_width, Some(2.5));
    assert_eq!(primitive.fill_mode, VectorPaintMode::None);
    assert_eq!(primitive.stroke_mode, Some(VectorPaintMode::Accent));
    assert!(primitive.d.is_none());
    assert!(primitive.opacity.is_none());

    assert_eq!(effects[0].id, TextEffectPreset::None);
    assert_eq!(effects[0].name, "Limpio");
    assert_eq!(foundries[0].id, "swiss-grotesk");
    assert_eq!(foundries[0].display_font, "Plus Jakarta Sans");
    assert_eq!(formats[0].id, MarketingSubFormat::PosterBundle);
    assert_eq!(formats[0].ratio_label, "4:5 Editorial");
    assert_eq!(flows[0].id, "launch-suite");
    assert_eq!(flows[0].target_format, LiveTemplateArchetype::Web);
    assert_eq!(
        flows[0].target_marketing_sub_format,
        MarketingSubFormat::Brochure
    );
}

#[test]
fn freelancer_starter_fixture_maps_to_freelancer_types() {
    let fixture = parse(FREELANCER_STARTER);
    let clients: Vec<ClientContact> = section(&fixture, "clients");
    let tasks: Vec<KanbanTask> = section(&fixture, "tasks");
    let habits: Vec<HabitItem> = section(&fixture, "habits");
    let events: Vec<CalendarEventItem> = section(&fixture, "calendarEvents");

    assert_eq!(clients.len(), 3);
    assert_eq!(tasks.len(), 3);
    assert_eq!(habits.len(), 3);
    assert_eq!(events.len(), 3);

    let client = &clients[0];
    assert_eq!(client.id, "cl-1");
    assert_eq!(client.stage, ClientStage::Active);
    assert_eq!(client.deal_value_eur, 2850.0);
    assert_eq!(client.last_contact_date, "2026-12-12");

    let task = &tasks[0];
    assert_eq!(task.column_id, KanbanColumnId::Completed);
    assert_eq!(task.priority, KanbanPriority::Urgent);
    assert_eq!(task.estimated_hours, 4.0);

    let habit = &habits[0];
    assert_eq!(habit.category, HabitCategory::DeepWork);
    assert_eq!(habit.streak_count, 5.0);
    assert_eq!(habit.completed_dates, vec!["{{today}}".to_string()]);

    let event = &events[0];
    assert_eq!(event.event_type, CalendarEventType::Meeting);
    assert!(event.completed);
}

#[test]
fn products_fixture_round_trips() {
    let fixture = parse(PRODUCTS);
    assert_round_trip::<Vec<InfoproductTemplate>>(
        &fixture["INFOPRODUCT_CATALOG"],
        "INFOPRODUCT_CATALOG",
    );
    assert_round_trip::<Vec<LicenseTier>>(&fixture["LICENSE_TIERS"], "LICENSE_TIERS");
    assert_round_trip::<Vec<QaChecklistItem>>(&fixture["QA_CHECKLIST"], "QA_CHECKLIST");
}

#[test]
fn styles_fixture_round_trips() {
    let fixture = parse(STYLES);
    assert_round_trip::<Vec<VisualStyle>>(&fixture["VISUAL_STYLES"], "VISUAL_STYLES");
}

#[test]
fn compatibility_fixture_round_trips() {
    let fixture = parse(COMPATIBILITY);
    assert_round_trip::<Vec<CompatibilityMatch>>(
        &fixture["COMPATIBILITY_MATRIX"],
        "COMPATIBILITY_MATRIX",
    );
}

#[test]
fn bundles_fixture_round_trips() {
    let fixture = parse(BUNDLES);
    assert_round_trip::<Vec<StrategicBundle>>(&fixture["STRATEGIC_BUNDLES"], "STRATEGIC_BUNDLES");
    assert_round_trip::<Vec<IndustryEcosystem>>(
        &fixture["INDUSTRY_ECOSYSTEMS"],
        "INDUSTRY_ECOSYSTEMS",
    );
    assert_round_trip::<Vec<PackagingTierSpec>>(&fixture["PACKAGING_TIERS"], "PACKAGING_TIERS");
}

#[test]
fn vector_library_fixture_round_trips() {
    let fixture = parse(VECTOR_LIBRARY);
    assert_round_trip::<Vec<VectorAssetItem>>(&fixture["VECTOR_ASSETS"], "VECTOR_ASSETS");
    assert_round_trip::<Vec<TextEffectSpec>>(
        &fixture["TEXT_EFFECT_PRESETS"],
        "TEXT_EFFECT_PRESETS",
    );
    assert_round_trip::<Vec<FontFoundryCollection>>(
        &fixture["FONT_FOUNDRY_COLLECTIONS"],
        "FONT_FOUNDRY_COLLECTIONS",
    );
    assert_round_trip::<Vec<MarketingFormatMeta>>(
        &fixture["MARKETING_SUBFORMATS"],
        "MARKETING_SUBFORMATS",
    );
    assert_round_trip::<Vec<AiFlowPreset>>(&fixture["AI_FLOW_PRESETS"], "AI_FLOW_PRESETS");
}

#[test]
fn freelancer_starter_fixture_round_trips() {
    let fixture = parse(FREELANCER_STARTER);
    assert_round_trip::<Vec<ClientContact>>(&fixture["clients"], "clients");
    assert_round_trip::<Vec<KanbanTask>>(&fixture["tasks"], "tasks");
    assert_round_trip::<Vec<HabitItem>>(&fixture["habits"], "habits");
    assert_round_trip::<Vec<CalendarEventItem>>(&fixture["calendarEvents"], "calendarEvents");
}

fn assert_enum<T>(variant: T, expected: &str)
where
    T: Serialize + DeserializeOwned + PartialEq + Debug,
{
    let encoded = serde_json::to_value(&variant).expect("enum must serialize");
    assert_eq!(encoded, json!(expected));
    let decoded: T = serde_json::from_value(encoded).expect("enum must deserialize");
    assert_eq!(decoded, variant);
}

#[test]
fn enums_keep_the_source_strings() {
    assert_enum(ProductNiche::SaludYCoaching, "Salud y Coaching");
    assert_enum(ProductNiche::MarketingYGrowth, "Marketing y Growth");
    assert_enum(ProductTier::LowMid, "Low-Mid");
    assert_enum(ProductTier::UltraHigh, "Ultra High");
    assert_enum(LiveTemplateArchetype::SystemDoc, "system-doc");
    assert_enum(MarketingSubFormat::SkincareLabel, "skincare-label");
    assert_enum(TextEffectPreset::Shadow3d, "shadow-3d");
    assert_enum(VectorCategory::BotanicoYSkincare, "Botánico y Skincare");
    assert_enum(
        VisualStyleCollection::UhtEntrega1,
        "UHT Entrega 1 (087-111)",
    );
    assert_enum(
        VisualStyleCollection::Serie2Propietaria,
        "Serie II Propietaria",
    );
    assert_enum(CompatibilityPart::Uht, "UHT (112-161)");
    assert_enum(PackagingTierId::Vault, "Vault");
    assert_enum(PaperFormat::Landscape, "landscape");
    assert_enum(GrowthRange::Hours24, "24h");
    assert_enum(CampaignFrequency::OnceSession, "once-session");
    assert_enum(SdkPlatformId::AspNetCore, "asp-net-core");
    assert_enum(HabitCategory::ClientOutreach, "client-outreach");
    assert_enum(KanbanColumnId::InProgress, "in_progress");
}

fn saved_project(extra: Value) -> SavedStudioProject {
    let mut base = json!({
        "id": "proj-1",
        "name": "Launch",
        "updatedAt": "2026-12-16T10:00:00Z",
        "productId": "001",
        "styleId": "001",
        "format": "editorial",
        "brandName": "Meridian",
        "badge": "Branding",
        "headline": "Headline",
        "subheadline": "Subheadline",
        "ctaPrimary": "Go",
        "ctaSecondary": "More",
        "author": "Meridian Partners",
        "moduleTitles": ["01. Intro"],
        "customAccent": "#6366F1",
        "customRadiusPx": null,
        "checkedQaIds": ["A1"]
    });
    for (key, value) in extra.as_object().expect("extra must be an object") {
        base[key] = value.clone();
    }
    serde_json::from_value(base).expect("saved project should deserialize")
}

#[test]
fn font_collection_id_preserves_absent_null_and_value() {
    let absent = saved_project(json!({}));
    assert_eq!(absent.font_collection_id, None);
    let encoded = serde_json::to_value(&absent).expect("project must serialize");
    assert!(encoded.get("fontCollectionId").is_none());

    let null = saved_project(json!({ "fontCollectionId": null }));
    assert_eq!(null.font_collection_id, Some(None));
    let encoded = serde_json::to_value(&null).expect("project must serialize");
    assert_eq!(encoded["fontCollectionId"], Value::Null);

    let value = saved_project(json!({ "fontCollectionId": "swiss-grotesk" }));
    assert_eq!(
        value.font_collection_id,
        Some(Some("swiss-grotesk".to_string()))
    );
    let encoded = serde_json::to_value(&value).expect("project must serialize");
    assert_eq!(encoded["fontCollectionId"], "swiss-grotesk");
}

#[test]
fn custom_radius_px_is_a_required_nullable_key() {
    let absent = saved_project(json!({}));
    assert_eq!(absent.custom_radius_px, None);
    let encoded = serde_json::to_value(&absent).expect("project must serialize");
    assert_eq!(encoded["customRadiusPx"], Value::Null);

    let radius = saved_project(json!({ "customRadiusPx": 12.5 }));
    assert_eq!(radius.custom_radius_px, Some(12.5));
    let encoded = serde_json::to_value(&radius).expect("project must serialize");
    assert_eq!(encoded["customRadiusPx"], 12.5);
}

#[test]
fn keyword_field_keeps_the_type_key() {
    let issue: GrowthWebmasterIssue = serde_json::from_value(json!({
        "id": "issue-1",
        "timestamp": "2026-12-16T10:00:00Z",
        "type": "js_error",
        "statusCode": 500,
        "path": "/checkout",
        "message": "boom",
        "device": "mobile"
    }))
    .expect("webmaster issue should deserialize");

    assert_eq!(issue.issue_type, GrowthWebmasterIssueType::JsError);
    let encoded = serde_json::to_value(&issue).expect("issue must serialize");
    assert_eq!(encoded["type"], "js_error");
    assert!(encoded.get("issueType").is_none());
}

#[test]
fn growth_report_maps_event_counts_to_u32() {
    let summary: GrowthReportSummary = serde_json::from_value(json!({
        "siteId": "site-1",
        "range": "7d",
        "quality": "human",
        "totalEvents": 42,
        "humanEvents": 40,
        "botEvents": 2,
        "uniquePaths": 7,
        "conversionRatePct": 3.5,
        "eventCounts": { "page_view": 30, "cta_click": 12 },
        "channels": [{ "name": "Direct", "count": 20, "sharePct": 47.6 }],
        "devices": [],
        "browsers": [],
        "botCategories": [],
        "utmTable": [],
        "webmasterIssues": [],
        "recentEvents": []
    }))
    .expect("growth report should deserialize");

    assert_eq!(summary.range, GrowthRange::Days7);
    assert_eq!(summary.quality, GrowthTrafficQuality::Human);
    assert_eq!(summary.event_counts.get("page_view"), Some(&30_u32));
    assert_eq!(summary.channels[0].share_pct, 47.6);

    let encoded = serde_json::to_value(&summary).expect("report must serialize");
    assert_eq!(encoded["eventCounts"]["page_view"].as_u64(), Some(30));
}
