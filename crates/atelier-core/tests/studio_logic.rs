//! Pure studio rules: site ids, QA score, and recommendation selection.

use atelier_core::*;
use serde_json::Value;

const PRODUCTS: &str = include_str!("fixtures/atelier-angular/products.json");
const STYLES: &str = include_str!("fixtures/atelier-angular/styles.json");
const COMPATIBILITY: &str = include_str!("fixtures/atelier-angular/compatibility.json");

fn fixture(raw: &str) -> Value {
    serde_json::from_str(raw).expect("fixture must be valid JSON")
}

fn products() -> Vec<InfoproductTemplate> {
    let fixture = fixture(PRODUCTS);
    serde_json::from_value(fixture["INFOPRODUCT_CATALOG"].clone())
        .expect("products must match the Rust model")
}

fn styles() -> Vec<VisualStyle> {
    let fixture = fixture(STYLES);
    serde_json::from_value(fixture["VISUAL_STYLES"].clone())
        .expect("styles must match the Rust model")
}

fn compatibility() -> Vec<CompatibilityMatch> {
    let fixture = fixture(COMPATIBILITY);
    serde_json::from_value(fixture["COMPATIBILITY_MATRIX"].clone())
        .expect("compatibility matrix must match the Rust model")
}

fn product_with_niche(niche: ProductNiche) -> InfoproductTemplate {
    let mut product = products()
        .into_iter()
        .next()
        .expect("the catalog fixture is not empty");
    product.niche = niche;
    product
}

// ---------------------------------------------------------------------------
// active_site_id
// ---------------------------------------------------------------------------

#[test]
fn active_site_id_slugifies_the_style_id() {
    let cases = [
        ("021", "001", "atelier-021-001"),
        ("021", "087", "atelier-021-087"),
        ("021", "S2-01", "atelier-021-s201"),
        ("021", "S2-23", "atelier-021-s223"),
        ("PRJ-X", "A B-c_d", "atelier-PRJ-X-abcd"),
        ("021", "éÑ-12", "atelier-021-12"),
        ("", "", "atelier--"),
    ];
    for (product_id, style_id, expected) in cases {
        assert_eq!(active_site_id(product_id, style_id), expected);
    }
}

// ---------------------------------------------------------------------------
// qa_score
// ---------------------------------------------------------------------------

#[test]
fn qa_score_is_five_points_per_checked_item() {
    assert_eq!(qa_score(0), 0);
    assert_eq!(qa_score(1), 5);
    assert_eq!(qa_score(6), 30);
    assert_eq!(qa_score(20), 100);
}

// ---------------------------------------------------------------------------
// recommendation
// ---------------------------------------------------------------------------

#[test]
fn recommendation_prefers_a_direct_linked_product_match() {
    let products = products();
    let styles = styles();
    let matrix = compatibility();

    let product = products
        .iter()
        .find(|product| product.id == "021")
        .expect("product 021 must exist");
    let direct = matrix
        .iter()
        .find(|entry| entry.linked_product_id.as_deref() == Some("021"))
        .expect("product 021 must have a direct compatibility entry");

    let recommendation = recommendation(product, &styles, &matrix).expect("styles are not empty");
    assert_eq!(recommendation.primary.id, "001");
    assert_eq!(recommendation.secondary.id, "019");
    assert_eq!(recommendation.alternative.id, "029");
    assert_eq!(recommendation.rationale, direct.rationale);
    assert_eq!(
        recommendation.source_label,
        format!("{} · {}", direct.product_name, direct.category)
    );
}

#[test]
fn recommendation_falls_back_to_the_niche_match() {
    let styles = styles();
    let mut entry = compatibility()
        .into_iter()
        .next()
        .expect("the matrix fixture is not empty");
    entry.id = "CMP-NICHE".to_string();
    entry.linked_product_id = None;
    entry.category = "METODOLOGÍAS & FRAMEWORKS".to_string();
    entry.rationale = "niche rationale".to_string();

    let product = product_with_niche(ProductNiche::Consultoria);
    let recommendation =
        recommendation(&product, &styles, &[entry.clone()]).expect("styles are not empty");

    assert_eq!(recommendation.rationale, "niche rationale");
    assert_eq!(
        recommendation.source_label,
        format!("{} · {}", entry.product_name, entry.category)
    );
}

#[test]
fn recommendation_prefers_the_direct_entry_over_a_niche_entry() {
    let styles = styles();
    let template = compatibility()
        .into_iter()
        .next()
        .expect("the matrix fixture is not empty");

    let mut niche_entry = template.clone();
    niche_entry.id = "CMP-NICHE".to_string();
    niche_entry.linked_product_id = None;
    niche_entry.category = "BRANDING & IDENTIDAD".to_string();
    niche_entry.rationale = "niche".to_string();

    let mut direct_entry = template;
    direct_entry.id = "CMP-DIRECT".to_string();
    direct_entry.linked_product_id = Some("021".to_string());
    direct_entry.rationale = "direct".to_string();

    let products = products();
    let product = products
        .iter()
        .find(|product| product.id == "021")
        .expect("product 021 must exist");
    let recommendation = recommendation(product, &styles, &[niche_entry, direct_entry])
        .expect("styles are not empty");
    assert_eq!(recommendation.rationale, "direct");
}

#[test]
fn recommendation_without_any_match_uses_the_fixed_trio() {
    let styles = styles();
    let product = product_with_niche(ProductNiche::Consultoria);
    let recommendation = recommendation(&product, &styles, &[]).expect("styles are not empty");

    assert_eq!(recommendation.primary.id, "001");
    assert_eq!(recommendation.secondary.id, "002");
    assert_eq!(recommendation.alternative.id, "019");
    assert_eq!(recommendation.rationale, DEFAULT_RECOMMENDATION_RATIONALE);
    assert_eq!(recommendation.source_label, "Consultoría");
}

#[test]
fn recommendation_style_lookup_falls_back_by_index_modulo_length() {
    let all_styles = styles();
    let short_styles = &all_styles[..2];

    let mut entry = compatibility()
        .into_iter()
        .next()
        .expect("the matrix fixture is not empty");
    entry.linked_product_id = None;
    entry.category = "REPORTES".to_string();
    entry.primary_style_id = "missing-primary".to_string();
    entry.secondary_style_id = "missing-secondary".to_string();
    entry.alternative_style_id = "missing-alternative".to_string();

    let product = product_with_niche(ProductNiche::Consultoria);
    let recommendation = recommendation(&product, short_styles, &[entry])
        .expect("the short style slice is not empty");

    assert_eq!(recommendation.primary.id, short_styles[0].id);
    assert_eq!(recommendation.secondary.id, short_styles[1].id);
    // Index 2 wraps around a two-element slice.
    assert_eq!(recommendation.alternative.id, short_styles[0].id);
}

#[test]
fn recommendation_returns_none_without_styles() {
    let product = product_with_niche(ProductNiche::Branding);
    assert_eq!(recommendation(&product, &[], &compatibility()), None);
}

// ---------------------------------------------------------------------------
// find_best_compatibility_for_product
// ---------------------------------------------------------------------------

#[test]
fn compatibility_matches_every_niche_keyword() {
    let cases: &[(ProductNiche, &str)] = &[
        (ProductNiche::Consultoria, "CONSULTORÍA"),
        (ProductNiche::Consultoria, "METODOLOGÍAS"),
        (ProductNiche::Consultoria, "REPORTES"),
        (ProductNiche::Branding, "BRANDING"),
        (ProductNiche::Creadores, "MEDIA KITS"),
        (ProductNiche::Creadores, "TEMPLATES DE CONTENIDO"),
        (ProductNiche::Educacion, "PRODUCTOS EDUCATIVOS"),
        (ProductNiche::Educacion, "EDUCACIÓN"),
        (ProductNiche::Finanzas, "FINANCIEROS"),
        (ProductNiche::Finanzas, "PITCH DECKS"),
        (ProductNiche::SaludYCoaching, "SALUD"),
        (ProductNiche::MarketingYGrowth, "PITCH DECKS"),
        (ProductNiche::MarketingYGrowth, "MEDIA KITS"),
        (ProductNiche::MarketingYGrowth, "TEMPLATES"),
    ];

    let template = compatibility()
        .into_iter()
        .next()
        .expect("the matrix fixture is not empty");

    for (niche, keyword) in cases {
        let mut decoy = template.clone();
        decoy.id = "CMP-DECOY".to_string();
        decoy.category = "ZZZ".to_string();
        let mut matching = template.clone();
        matching.id = format!("CMP-{keyword}");
        matching.category = format!("prefix {keyword} suffix");
        let product = product_with_niche(*niche);
        let matrix = [decoy, matching.clone()];

        let found =
            find_best_compatibility_for_product(&product, &matrix).expect("the keyword must match");
        assert_eq!(found.id, matching.id, "niche {niche:?} keyword {keyword}");
    }
}

#[test]
fn compatibility_matching_is_case_insensitive() {
    let mut entry = compatibility()
        .into_iter()
        .next()
        .expect("the matrix fixture is not empty");
    entry.id = "CMP-CASE".to_string();
    entry.category = "branding & identidad".to_string();
    let product = product_with_niche(ProductNiche::Branding);
    assert_eq!(
        find_best_compatibility_for_product(&product, &[entry]).map(|entry| entry.id.clone()),
        Some("CMP-CASE".to_string())
    );
}

#[test]
fn compatibility_returns_none_when_no_category_matches() {
    let mut entry = compatibility()
        .into_iter()
        .next()
        .expect("the matrix fixture is not empty");
    entry.category = "ZZZ".to_string();
    let product = product_with_niche(ProductNiche::Branding);
    assert_eq!(
        find_best_compatibility_for_product(&product, &[entry]),
        None
    );
}
