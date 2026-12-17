//! Explicitly labeled sample catalog for previewing the UI.
//!
//! These are NOT commercial catalog entries and they are not the real Atelier
//! catalog. They exist only to exercise the studio preview and the exporters
//! until the server adapter wires the real data. Every name carries a
//! `(demo)` marker and prices are zero.

use atelier_core::{
    FontFoundryCollection, InfoproductTemplate, LiveTemplateArchetype, ProductNiche,
    ProductSampleContent, ProductTier, SampleMetric, StyleEffectKind, VectorAssetItem,
    VectorCategory, VectorPaintMode, VectorPrimitive, VectorPrimitiveKind, VisualStyle,
    VisualStyleCollection, VisualStyleMsd, VisualStyleTokens,
};

/// Sample catalog products.
pub fn products() -> Vec<InfoproductTemplate> {
    vec![InfoproductTemplate {
        id: "demo-product".to_string(),
        niche: ProductNiche::Branding,
        title: "Sample Product (demo)".to_string(),
        description: "Sample catalog entry used to preview the studio; not a commercial product."
            .to_string(),
        tier: ProductTier::Micro,
        complexity: 1.0,
        interactivity: 1.0,
        price_eur: 0.0,
        formats: vec!["web".to_string(), "app".to_string()],
        style_variants: "demo".to_string(),
        default_archetype: LiveTemplateArchetype::Brandkit,
        sample_content: ProductSampleContent {
            brand_name: "Demo Brand".to_string(),
            badge: "Demo · Sample".to_string(),
            headline: "Sample Headline for Preview".to_string(),
            subheadline: "Explicitly labeled sample copy used to exercise the live preview."
                .to_string(),
            cta_primary: "Primary Action".to_string(),
            cta_secondary: "Secondary Action".to_string(),
            author: "Demo Author".to_string(),
            module_titles: vec![
                "01. Sample Module One".to_string(),
                "02. Sample Module Two".to_string(),
            ],
            metrics: vec![
                SampleMetric {
                    label: "Sample metric".to_string(),
                    value: "0".to_string(),
                },
                SampleMetric {
                    label: "Another metric".to_string(),
                    value: "0%".to_string(),
                },
            ],
            deliverables: vec![
                "Sample deliverable one".to_string(),
                "Sample deliverable two".to_string(),
            ],
        },
        value_stack: None,
        execution_days: None,
        roi_multiplier: None,
        expert_notes: Some("Sample data only; replace with the server catalog.".to_string()),
    }]
}

/// Sample visual styles.
pub fn styles() -> Vec<VisualStyle> {
    vec![
        VisualStyle {
            id: "demo-style-a".to_string(),
            code: "D-A".to_string(),
            name: "Sample Style A (demo)".to_string(),
            collection: VisualStyleCollection::Base,
            category: "Demo".to_string(),
            commercial_rating: 0.0,
            exclusivity: "Demo only".to_string(),
            difficulty: "Demo".to_string(),
            ticket_range: "Demo".to_string(),
            min_price_eur: 0.0,
            prompt: "Sample style prompt for previewing the studio.".to_string(),
            niches: vec!["Demo".to_string()],
            ideal_products: vec!["Sample Product (demo)".to_string()],
            buyer_profile: "Preview only".to_string(),
            msd_specs: VisualStyleMsd {
                palette_note: "Sample light palette.".to_string(),
                typography_note: "Sample sans-serif pairing.".to_string(),
                grid_note: "Sample 12-column grid.".to_string(),
                effects_note: "Flat surfaces.".to_string(),
                core_components: vec!["card".to_string(), "button".to_string()],
            },
            tokens: tokens("#5E6AD2", "#22D3EE", false, 14.0, StyleEffectKind::Flat),
            css_variables_map: None,
        },
        VisualStyle {
            id: "demo-style-b".to_string(),
            code: "D-B".to_string(),
            name: "Sample Style B (demo)".to_string(),
            collection: VisualStyleCollection::Premium,
            category: "Demo".to_string(),
            commercial_rating: 0.0,
            exclusivity: "Demo only".to_string(),
            difficulty: "Demo".to_string(),
            ticket_range: "Demo".to_string(),
            min_price_eur: 0.0,
            prompt: "Sample dark style prompt for previewing the studio.".to_string(),
            niches: vec!["Demo".to_string()],
            ideal_products: vec!["Sample Product (demo)".to_string()],
            buyer_profile: "Preview only".to_string(),
            msd_specs: VisualStyleMsd {
                palette_note: "Sample dark palette.".to_string(),
                typography_note: "Sample serif display with sans body.".to_string(),
                grid_note: "Sample editorial grid.".to_string(),
                effects_note: "Editorial print feel.".to_string(),
                core_components: vec!["hero".to_string(), "quote".to_string()],
            },
            tokens: tokens("#F59E0B", "#EF4444", true, 4.0, StyleEffectKind::Editorial),
            css_variables_map: None,
        },
    ]
}

/// Sample font collections.
pub fn font_collections() -> Vec<FontFoundryCollection> {
    vec![FontFoundryCollection {
        id: "demo-fonts".to_string(),
        name: "Demo Fonts".to_string(),
        subtitle: "Sample font collection".to_string(),
        display_font: "Inter".to_string(),
        body_font: "Inter".to_string(),
        mono_font: "JetBrains Mono".to_string(),
        specimen: "Sample specimen".to_string(),
    }]
}

/// Sample vector assets.
pub fn vector_assets() -> Vec<VectorAssetItem> {
    vec![VectorAssetItem {
        id: "demo-emblem".to_string(),
        name: "Demo Emblem".to_string(),
        category: VectorCategory::SellosYEmblemas,
        tags: vec!["demo".to_string()],
        primitives: vec![VectorPrimitive {
            kind: VectorPrimitiveKind::Circle,
            d: None,
            cx: Some(32.0),
            cy: Some(32.0),
            r: Some(20.0),
            x: None,
            y: None,
            width: None,
            height: None,
            rx: None,
            points: None,
            fill_mode: VectorPaintMode::Accent,
            stroke_mode: Some(VectorPaintMode::Secondary),
            stroke_width: Some(2.0),
            opacity: None,
        }],
    }]
}

fn tokens(
    accent: &str,
    accent_secondary: &str,
    is_dark: bool,
    radius_px: f64,
    effect_style: StyleEffectKind,
) -> VisualStyleTokens {
    let (bg, surface, card, text, muted_text) = if is_dark {
        ("#0B0D11", "#11141B", "#161A23", "#EEF0F6", "#9198A8")
    } else {
        ("#FFFFFF", "#F7F8FA", "#FFFFFF", "#0B0D11", "#5B6472")
    };
    VisualStyleTokens {
        bg: bg.to_string(),
        surface: surface.to_string(),
        card: card.to_string(),
        text: text.to_string(),
        muted_text: muted_text.to_string(),
        accent: accent.to_string(),
        accent_secondary: accent_secondary.to_string(),
        border_color: if is_dark { "#2A2F3A" } else { "#D8DCE4" }.to_string(),
        display_font: "Inter".to_string(),
        body_font: "Inter".to_string(),
        mono_font: "JetBrains Mono".to_string(),
        radius_px,
        border_width_px: 1.0,
        shadow_css: "0 8px 24px rgba(0, 0, 0, 0.18)".to_string(),
        grid_spec: "12-column".to_string(),
        spacing_scale: "4/8/12/16/24/32".to_string(),
        is_dark,
        effect_style,
    }
}
