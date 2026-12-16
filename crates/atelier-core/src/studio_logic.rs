//! Pure studio rules extracted from the Angular signals.
//!
//! Ports the signal-backed computed values of `StudioState` as plain
//! functions with explicit inputs: [`active_site_id`], [`qa_score`],
//! [`recommendation`], and [`find_best_compatibility_for_product`]. No signal,
//! no service, no browser state is involved.

use crate::model::{CompatibilityMatch, InfoproductTemplate, ProductNiche, VisualStyle};

/// Default rationale used when no compatibility entry matches a product.
pub const DEFAULT_RECOMMENDATION_RATIONALE: &str =
    "Equilibrio óptimo entre jerarquía modular, legibilidad y conversión comercial.";

/// Style trio recommended for a product, mirroring `StudioRecommendation`.
///
/// The styles are borrowed from the catalog slice passed to
/// [`recommendation`]; `rationale` and `source_label` are owned strings.
#[derive(Debug, Clone, PartialEq)]
pub struct StudioRecommendation<'a> {
    /// Recommended primary style.
    pub primary: &'a VisualStyle,
    /// Recommended secondary style.
    pub secondary: &'a VisualStyle,
    /// Recommended alternative style.
    pub alternative: &'a VisualStyle,
    /// Why the trio fits.
    pub rationale: String,
    /// Human label of the source of the recommendation.
    pub source_label: String,
}

/// Builds the site identifier of the active product and style.
///
/// Ports `activeSiteId`: the style id is lowercased and stripped of every
/// character outside `[a-z0-9]`, then embedded as `atelier-{product}-{slug}`.
/// The product id is used verbatim.
pub fn active_site_id(product_id: &str, style_id: &str) -> String {
    let slug: String = style_id
        .to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        .collect();
    format!("atelier-{product_id}-{slug}")
}

/// Quality-assurance score: five points per checked item.
///
/// The TypeScript signal is a `number`, but the value is always an exact
/// non-negative integer, so the port returns `usize`.
pub fn qa_score(checked_count: usize) -> usize {
    checked_count * 5
}

/// Finds the first compatibility entry that fits a product's niche.
///
/// Ports the private `findBestCompatibilityForProduct`. Each niche maps to
/// case-insensitive category keywords, and the first matrix entry whose
/// category contains any keyword wins. The TypeScript `?? ['BRANDING']`
/// fallback is unreachable in the typed port because [`ProductNiche`] is an
/// exhaustive enum, so every niche has an explicit keyword list.
pub fn find_best_compatibility_for_product<'a>(
    product: &InfoproductTemplate,
    compatibility_matrix: &'a [CompatibilityMatch],
) -> Option<&'a CompatibilityMatch> {
    let keywords = niche_keywords(product.niche);
    compatibility_matrix.iter().find(|entry| {
        let category = entry.category.to_uppercase();
        keywords.iter().any(|keyword| category.contains(keyword))
    })
}

/// Recommends a style trio for a product.
///
/// Ports `StudioState.recommendation`: a direct matrix hit by
/// `linked_product_id` wins, otherwise [`find_best_compatibility_for_product`]
/// is tried. The style ids of the winning entry are resolved against
/// `styles`; a missing id falls back to `styles[index % styles.len()]`. With no
/// matrix match at all, the fixed `001`/`002`/`019` trio is used and the
/// product niche becomes the source label.
///
/// Returns `None` only when `styles` is empty: the TypeScript version indexes
/// an empty array and produces `undefined` styles, which the typed port
/// rejects instead of fabricating.
pub fn recommendation<'a>(
    product: &InfoproductTemplate,
    styles: &'a [VisualStyle],
    compatibility_matrix: &[CompatibilityMatch],
) -> Option<StudioRecommendation<'a>> {
    if styles.is_empty() {
        return None;
    }

    let direct = compatibility_matrix
        .iter()
        .find(|entry| entry.linked_product_id.as_deref() == Some(product.id.as_str()));
    let matched =
        direct.or_else(|| find_best_compatibility_for_product(product, compatibility_matrix));

    let find_style = |style_id: &str, fallback_index: usize| -> &'a VisualStyle {
        styles
            .iter()
            .find(|style| style.id == style_id)
            .unwrap_or(&styles[fallback_index % styles.len()])
    };

    Some(match matched {
        Some(entry) => StudioRecommendation {
            primary: find_style(&entry.primary_style_id, 0),
            secondary: find_style(&entry.secondary_style_id, 1),
            alternative: find_style(&entry.alternative_style_id, 2),
            rationale: entry.rationale.clone(),
            source_label: format!("{} · {}", entry.product_name, entry.category),
        },
        None => StudioRecommendation {
            primary: find_style("001", 0),
            secondary: find_style("002", 1),
            alternative: find_style("019", 2),
            rationale: DEFAULT_RECOMMENDATION_RATIONALE.to_string(),
            source_label: niche_label(product.niche).to_string(),
        },
    })
}

/// Category keywords used to match a product niche, in source order.
fn niche_keywords(niche: ProductNiche) -> &'static [&'static str] {
    match niche {
        ProductNiche::Consultoria => &["CONSULTORÍA", "METODOLOGÍAS", "REPORTES"],
        ProductNiche::Branding => &["BRANDING"],
        ProductNiche::Creadores => &["MEDIA KITS", "TEMPLATES DE CONTENIDO"],
        ProductNiche::Educacion => &["PRODUCTOS EDUCATIVOS", "EDUCACIÓN"],
        ProductNiche::Finanzas => &["FINANCIEROS", "PITCH DECKS"],
        ProductNiche::SaludYCoaching => &["SALUD"],
        ProductNiche::MarketingYGrowth => &["PITCH DECKS", "MEDIA KITS", "TEMPLATES"],
    }
}

/// The TypeScript string value of a niche.
fn niche_label(niche: ProductNiche) -> &'static str {
    match niche {
        ProductNiche::Consultoria => "Consultoría",
        ProductNiche::Branding => "Branding",
        ProductNiche::Creadores => "Creadores",
        ProductNiche::Educacion => "Educación",
        ProductNiche::Finanzas => "Finanzas",
        ProductNiche::SaludYCoaching => "Salud y Coaching",
        ProductNiche::MarketingYGrowth => "Marketing y Growth",
    }
}
