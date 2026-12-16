//! Architectural-prompt exporter.
//!
//! Ports `CodeExporter.buildArchitecturalPrompt` from `code-exporter.ts`.

use crate::model::{
    LiveTemplateArchetype, MarketingSubFormat, ProductNiche, TextEffectPreset, VectorAssetItem,
    VisualStyleCollection,
};

use super::ExportPayload;

/// Canonical wire string of [`LiveTemplateArchetype`].
fn archetype_str(value: LiveTemplateArchetype) -> &'static str {
    match value {
        LiveTemplateArchetype::Web => "web",
        LiveTemplateArchetype::App => "app",
        LiveTemplateArchetype::Editorial => "editorial",
        LiveTemplateArchetype::Brandkit => "brandkit",
        LiveTemplateArchetype::Marketing => "marketing",
        LiveTemplateArchetype::SystemDoc => "system-doc",
    }
}

/// Canonical wire string of [`MarketingSubFormat`].
fn marketing_sub_format_str(value: MarketingSubFormat) -> &'static str {
    match value {
        MarketingSubFormat::PosterBundle => "poster-bundle",
        MarketingSubFormat::EtsyBanner => "etsy-banner",
        MarketingSubFormat::Brochure => "brochure",
        MarketingSubFormat::SkincareLabel => "skincare-label",
        MarketingSubFormat::BusinessCard => "business-card",
        MarketingSubFormat::MenuCalendar => "menu-calendar",
    }
}

/// Canonical wire string of [`TextEffectPreset`].
fn text_effect_str(value: TextEffectPreset) -> &'static str {
    match value {
        TextEffectPreset::None => "none",
        TextEffectPreset::Shadow3d => "shadow-3d",
        TextEffectPreset::Outline => "outline",
        TextEffectPreset::Arch => "arch",
        TextEffectPreset::DoubleLayer => "double-layer",
        TextEffectPreset::Metallic => "metallic",
    }
}

/// Canonical wire string of [`ProductNiche`].
fn product_niche_str(value: ProductNiche) -> &'static str {
    match value {
        ProductNiche::Consultoria => "Consultoría",
        ProductNiche::Branding => "Branding",
        ProductNiche::Creadores => "Creadores",
        ProductNiche::Educacion => "Educación",
        ProductNiche::Finanzas => "Finanzas",
        ProductNiche::SaludYCoaching => "Salud y Coaching",
        ProductNiche::MarketingYGrowth => "Marketing y Growth",
    }
}

/// Canonical wire string of [`VisualStyleCollection`].
fn style_collection_str(value: VisualStyleCollection) -> &'static str {
    match value {
        VisualStyleCollection::Base => "Base (001-050)",
        VisualStyleCollection::Premium => "Premium (051-086)",
        VisualStyleCollection::UhtEntrega1 => "UHT Entrega 1 (087-111)",
        VisualStyleCollection::UhtEntrega2 => "UHT Entrega 2 (112-136)",
        VisualStyleCollection::UhtEntrega3 => "UHT Entrega 3 (137-161)",
        VisualStyleCollection::Serie2Propietaria => "Serie II Propietaria",
    }
}

/// Resolves the vector asset by id with the TypeScript fallback to the first
/// asset of the library.
fn resolve_vector_asset<'a>(
    vector_assets: &'a [VectorAssetItem],
    vector_asset_id: &str,
) -> Option<&'a VectorAssetItem> {
    vector_assets
        .iter()
        .find(|asset| asset.id == vector_asset_id)
        .or_else(|| vector_assets.first())
}

/// Renders the Spanish architectural prompt for a payload.
///
/// `vector_assets` replaces the `VECTOR_ASSETS` import of the Angular service.
/// The lookup falls back to the first asset, like the TypeScript
/// `?? VECTOR_ASSETS[0]`. When the library is empty the emblem line renders
/// `Emblema Vectorial: ()`; the TypeScript version would throw on `undefined`.
pub fn build_architectural_prompt(
    payload: &ExportPayload,
    vector_assets: &[VectorAssetItem],
) -> String {
    let tokens = &payload.tokens;
    let asset = resolve_vector_asset(vector_assets, &payload.vector_asset_id);
    let asset_name = asset.map(|asset| asset.name.as_str()).unwrap_or("");
    let asset_id = asset.map(|asset| asset.id.as_str()).unwrap_or("");

    format!(
        "SISTEMA DE DISEÑO E IMPLEMENTACIÓN\n\
Producto: [{}] {} ({})\n\
Formato destino: {} ({})\n\
Estilo aplicado: [{}] {} ({})\n\
Efecto Tipográfico: {} | Tracking: {}em\n\
Emblema Vectorial: {} ({})\n\
\n\
PALETA HEXADECIMAL:\n\
- Fondo: {}\n\
- Superficie: {}\n\
- Tarjetas: {}\n\
- Texto principal: {}\n\
- Acento primario: {}\n\
- Acento secundario: {}\n\
\n\
TIPOGRAFÍA Y GEOMETRÍA:\n\
- Display: {}\n\
- Cuerpo: {}\n\
- Tabular: {}\n\
- Radio: {}px | Borde: {}px | Grid: {}\n\
\n\
DIRECCIÓN ARTÍSTICA:\n\
{}\n\
\n\
CONTENIDO DEL PROYECTO:\n\
- Marca: {}\n\
- Titular: {}\n\
- Subtítulo: {}\n\
- CTA Principal: {}",
        payload.product.id,
        payload.product.title,
        product_niche_str(payload.product.niche),
        archetype_str(payload.format).to_uppercase(),
        marketing_sub_format_str(payload.marketing_sub_format),
        payload.style.code,
        payload.style.name,
        style_collection_str(payload.style.collection),
        text_effect_str(payload.text_effect),
        payload.text_tracking,
        asset_name,
        asset_id,
        tokens.bg,
        tokens.surface,
        tokens.card,
        tokens.text,
        tokens.accent,
        tokens.accent_secondary,
        tokens.display_font,
        tokens.body_font,
        tokens.mono_font,
        tokens.radius_px,
        tokens.border_width_px,
        tokens.grid_spec,
        payload.style.prompt,
        payload.brand_name,
        payload.headline,
        payload.subheadline,
        payload.cta_primary,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Serialize;
    use serde_json::Value;

    /// Canonical wire string produced by serde for a unit enum.
    fn wire<T: Serialize>(value: T) -> String {
        match serde_json::to_value(value) {
            Ok(Value::String(text)) => text,
            other => panic!("expected a string enum, got {other:?}"),
        }
    }

    #[test]
    fn enum_labels_match_the_serde_wire_strings() {
        for niche in [
            ProductNiche::Consultoria,
            ProductNiche::Branding,
            ProductNiche::Creadores,
            ProductNiche::Educacion,
            ProductNiche::Finanzas,
            ProductNiche::SaludYCoaching,
            ProductNiche::MarketingYGrowth,
        ] {
            assert_eq!(product_niche_str(niche), wire(niche));
        }
        for archetype in [
            LiveTemplateArchetype::Web,
            LiveTemplateArchetype::App,
            LiveTemplateArchetype::Editorial,
            LiveTemplateArchetype::Brandkit,
            LiveTemplateArchetype::Marketing,
            LiveTemplateArchetype::SystemDoc,
        ] {
            assert_eq!(archetype_str(archetype), wire(archetype));
        }
        for sub_format in [
            MarketingSubFormat::PosterBundle,
            MarketingSubFormat::EtsyBanner,
            MarketingSubFormat::Brochure,
            MarketingSubFormat::SkincareLabel,
            MarketingSubFormat::BusinessCard,
            MarketingSubFormat::MenuCalendar,
        ] {
            assert_eq!(marketing_sub_format_str(sub_format), wire(sub_format));
        }
        for effect in [
            TextEffectPreset::None,
            TextEffectPreset::Shadow3d,
            TextEffectPreset::Outline,
            TextEffectPreset::Arch,
            TextEffectPreset::DoubleLayer,
            TextEffectPreset::Metallic,
        ] {
            assert_eq!(text_effect_str(effect), wire(effect));
        }
        for collection in [
            VisualStyleCollection::Base,
            VisualStyleCollection::Premium,
            VisualStyleCollection::UhtEntrega1,
            VisualStyleCollection::UhtEntrega2,
            VisualStyleCollection::UhtEntrega3,
            VisualStyleCollection::Serie2Propietaria,
        ] {
            assert_eq!(style_collection_str(collection), wire(collection));
        }
    }
}
