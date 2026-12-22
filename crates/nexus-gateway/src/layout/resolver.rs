//! Layout resolution: the blueprint's precedence `user > role > profile`,
//! with the role layout's governance (locks, required widgets) merged in and
//! widgets the active profile or the role no longer admits hidden with a
//! notice.
//!
//! The profile default is the profile's `[ui] home`, composed into the grid:
//! on desktop each widget is packed left to right at its manifest
//! `defaultSize`; on tablet/mobile only the order is kept.

use serde_json::json;

use crate::{
    authn::roles::Role,
    profile::{
        registry::{WidgetManifest, WidgetRegistry, WidgetSize},
        schema::{Capability, HomeEntry, Profile},
    },
};

use super::{
    Breakpoint, HiddenWidget, LayoutDocument, LayoutSource, LayoutWidget, ResolvedLayout,
    GRID_COLUMNS, LAYOUT_VERSION,
};

/// Resolves the layout of one request.
///
/// Precedence is `user` (the caller's saved document for this profile and
/// breakpoint), then `role` (the tenant's document for the caller's role),
/// then `profile` (the profile default home). Locks and required entries of
/// the role layout are applied on top of whichever layer won, and widgets the
/// profile does not enable (or the role does not admit) are moved to
/// [`ResolvedLayout::hidden`], never dropped from storage.
pub fn resolve(
    profile: &Profile,
    role: Role,
    breakpoint: Breakpoint,
    user: Option<&LayoutDocument>,
    role_layout: Option<&LayoutDocument>,
) -> ResolvedLayout {
    let (source, mut layout) = match user {
        Some(document) => (LayoutSource::User, normalize(document, breakpoint)),
        None => match role_layout {
            Some(document) => (LayoutSource::Role, document.for_breakpoint(breakpoint)),
            None => (LayoutSource::Profile, profile_default(profile, breakpoint)),
        },
    };
    if let Some(governance) = role_layout {
        merge_governance(&mut layout, governance);
    }
    layout.breakpoint = breakpoint;
    layout.layout_version = LAYOUT_VERSION;
    layout.allowed_widgets = None;

    let enabled: Vec<Capability> = profile
        .capabilities
        .items
        .iter()
        .filter_map(|id| Capability::from_id(id))
        .collect();
    let registry = WidgetRegistry::embedded();
    let mut hidden = Vec::new();
    layout.widgets.retain(|widget| {
        let reason = match registry.manifest(&widget.widget_id) {
            None => Some("unknown_widget"),
            Some(manifest) => match Capability::from_id(&manifest.capability) {
                Some(capability) if !enabled.contains(&capability) => {
                    Some("capability_not_enabled")
                }
                _ if !manifest.admits_role(role) => Some("role_not_admitted"),
                _ => None,
            },
        };
        match reason {
            Some(reason) => {
                hidden.push(HiddenWidget {
                    widget_id: widget.widget_id.clone(),
                    reason,
                });
                false
            }
            None => true,
        }
    });

    ResolvedLayout {
        source,
        layout,
        hidden,
    }
}

/// The profile's default home as a layout: packed on the desktop grid, in
/// order only on tablet/mobile.
#[must_use]
pub fn profile_default(profile: &Profile, breakpoint: Breakpoint) -> LayoutDocument {
    let registry = WidgetRegistry::embedded();
    let mut document = LayoutDocument::new(breakpoint);
    let (mut x, mut y, mut row_height) = (0, 0, 0);
    for entry in &profile.ui.home {
        let widget_id = entry.widget();
        // The loader validates every home widget; skipping an unknown one
        // instead of panicking keeps a hand-built profile usable.
        let Some(manifest) = registry.manifest(widget_id) else {
            continue;
        };
        let size = manifest.default_size.unwrap_or(WidgetSize { w: 4, h: 4 });
        let mut widget = LayoutWidget {
            widget_id: widget_id.to_owned(),
            config: default_config(entry, manifest),
            x: None,
            y: None,
            w: None,
            h: None,
            locked: false,
            required: false,
        };
        if breakpoint.stores_positions() {
            let w = size.w.clamp(1, GRID_COLUMNS);
            let h = size.h.max(1);
            if x + w > GRID_COLUMNS {
                x = 0;
                y += row_height;
                row_height = 0;
            }
            widget.x = Some(x);
            widget.y = Some(y);
            widget.w = Some(w);
            widget.h = Some(h);
            x += w;
            row_height = row_height.max(h);
        }
        document.widgets.push(widget);
    }
    document
}

/// The default config of a home entry: the schema binding, when the profile
/// names one and the widget's schema declares the property.
fn default_config(entry: &HomeEntry, manifest: &WidgetManifest) -> Option<serde_json::Value> {
    let schema_id = entry.schema_id()?;
    let declared = manifest
        .config_schema
        .as_ref()
        .and_then(|schema| schema.get("properties"))
        .and_then(|properties| properties.get("schemaId"))
        .is_some();
    declared.then(|| json!({ "schemaId": schema_id }))
}

/// Projects a stored document onto `breakpoint` when it was stored for another
/// class (rows are keyed by breakpoint, so this is only for defense).
fn normalize(document: &LayoutDocument, breakpoint: Breakpoint) -> LayoutDocument {
    if document.breakpoint == breakpoint {
        document.clone()
    } else {
        document.for_breakpoint(breakpoint)
    }
}

/// Applies the role layout's governance to the resolved layout: locked entries
/// keep the role's position and config, required entries are re-added when the
/// user removed them, and the effective flags are reported.
fn merge_governance(layout: &mut LayoutDocument, governance: &LayoutDocument) {
    let stores_positions = layout.breakpoint.stores_positions();
    for entry in &governance.widgets {
        match layout
            .widgets
            .iter()
            .position(|widget| widget.widget_id == entry.widget_id)
        {
            Some(index) => {
                let merged = &mut layout.widgets[index];
                if entry.locked && stores_positions {
                    merged.x = entry.x;
                    merged.y = entry.y;
                    merged.w = entry.w;
                    merged.h = entry.h;
                    merged.config = entry.config.clone();
                }
                merged.locked = entry.locked;
                merged.required = entry.required || merged.required;
            }
            None if entry.locked || entry.required => layout.widgets.push(if stores_positions {
                entry.clone()
            } else {
                entry.order_only()
            }),
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::loader::ProfileCatalog;

    fn haccp() -> Profile {
        ProfileCatalog::load()
            .expect("load")
            .get("haccp")
            .expect("haccp")
            .clone()
    }

    fn entry(widget_id: &str, x: u32) -> LayoutWidget {
        LayoutWidget::placed(widget_id, x, 0, 4, 4)
    }

    #[test]
    fn the_profile_default_packs_the_home_inside_the_grid() {
        let profile = haccp();
        let layout = profile_default(&profile, Breakpoint::Desktop);
        let ids: Vec<&str> = layout.widget_ids().collect();
        let expected: Vec<&str> = profile.ui.home.iter().map(HomeEntry::widget).collect();
        assert_eq!(ids, expected, "the home order is preserved");
        assert_eq!(
            (layout.widgets[0].x, layout.widgets[0].y),
            (Some(0), Some(0))
        );

        for (index, widget) in layout.widgets.iter().enumerate() {
            let (x, y, w, h) = (
                widget.x.expect("desktop x"),
                widget.y.expect("desktop y"),
                widget.w.expect("desktop w"),
                widget.h.expect("desktop h"),
            );
            assert!(x + w <= GRID_COLUMNS, "widgets[{index}] leaves the grid");
            assert!(w >= 1 && h >= 1);
            for other in &layout.widgets[..index] {
                let overlaps = x < other.x.expect("x") + other.w.expect("w")
                    && other.x.expect("x") < x + w
                    && y < other.y.expect("y") + other.h.expect("h")
                    && other.y.expect("y") < y + h;
                assert!(!overlaps, "widgets[{index}] overlaps a previous widget");
            }
        }

        // A configured home entry binds its schema when the widget declares it.
        let capture = layout
            .widgets
            .iter()
            .find(|widget| widget.widget_id == "capture.quick")
            .expect("capture.quick is in the home");
        assert_eq!(
            capture.config,
            Some(json!({ "schemaId": "haccp.temperature.v1" }))
        );
    }

    #[test]
    fn the_profile_default_on_tablet_keeps_only_the_order() {
        let layout = profile_default(&haccp(), Breakpoint::Tablet);
        assert_eq!(layout.breakpoint, Breakpoint::Tablet);
        for widget in &layout.widgets {
            assert_eq!(
                (widget.x, widget.y, widget.w, widget.h),
                (None, None, None, None)
            );
        }
    }

    #[test]
    fn precedence_is_user_then_role_then_profile() {
        let profile = haccp();
        let user = LayoutDocument {
            widgets: vec![entry("history.table", 0)],
            ..LayoutDocument::new(Breakpoint::Desktop)
        };
        let role = LayoutDocument {
            widgets: vec![entry("seal.form", 0)],
            ..LayoutDocument::new(Breakpoint::Desktop)
        };

        let resolved = resolve(
            &profile,
            Role::Operator,
            Breakpoint::Desktop,
            Some(&user),
            Some(&role),
        );
        assert_eq!(resolved.source, LayoutSource::User);
        assert_eq!(resolved.layout.widgets[0].widget_id, "history.table");

        let resolved = resolve(
            &profile,
            Role::Operator,
            Breakpoint::Desktop,
            None,
            Some(&role),
        );
        assert_eq!(resolved.source, LayoutSource::Role);
        assert_eq!(resolved.layout.widgets[0].widget_id, "seal.form");

        let resolved = resolve(&profile, Role::Operator, Breakpoint::Desktop, None, None);
        assert_eq!(resolved.source, LayoutSource::Profile);
    }

    #[test]
    fn a_role_lock_overrides_the_user_position() {
        let profile = haccp();
        let user = LayoutDocument {
            widgets: vec![entry("seal.form", 8)],
            ..LayoutDocument::new(Breakpoint::Desktop)
        };
        let mut role = LayoutDocument {
            widgets: vec![entry("seal.form", 0)],
            ..LayoutDocument::new(Breakpoint::Desktop)
        };
        role.widgets[0].locked = true;

        let resolved = resolve(
            &profile,
            Role::Operator,
            Breakpoint::Desktop,
            Some(&user),
            Some(&role),
        );
        assert_eq!(resolved.source, LayoutSource::User);
        assert_eq!(resolved.layout.widgets[0].x, Some(0), "the lock wins");
        assert!(resolved.layout.widgets[0].locked);
    }

    #[test]
    fn a_required_role_widget_is_merged_into_the_user_layout() {
        let profile = haccp();
        let user = LayoutDocument {
            widgets: vec![entry("history.table", 0)],
            ..LayoutDocument::new(Breakpoint::Desktop)
        };
        let mut role = LayoutDocument {
            widgets: vec![entry("verify.upload", 0)],
            ..LayoutDocument::new(Breakpoint::Desktop)
        };
        role.widgets[0].required = true;

        let resolved = resolve(
            &profile,
            Role::Auditor,
            Breakpoint::Desktop,
            Some(&user),
            Some(&role),
        );
        let ids: Vec<&str> = resolved.layout.widget_ids().collect();
        assert_eq!(ids, ["history.table", "verify.upload"]);
        let merged = resolved
            .layout
            .widgets
            .iter()
            .find(|widget| widget.widget_id == "verify.upload")
            .expect("merged");
        assert!(merged.required);
    }

    #[test]
    fn a_widget_the_profile_no_longer_enables_is_hidden_with_a_reason() {
        let profile = haccp();
        // audit.export needs `audit.export`, which HACCP does not enable.
        let user = LayoutDocument {
            widgets: vec![entry("history.table", 0), entry("audit.export", 8)],
            ..LayoutDocument::new(Breakpoint::Desktop)
        };
        let resolved = resolve(
            &profile,
            Role::Auditor,
            Breakpoint::Desktop,
            Some(&user),
            None,
        );
        let ids: Vec<&str> = resolved.layout.widget_ids().collect();
        assert_eq!(ids, ["history.table"]);
        assert_eq!(
            resolved.hidden,
            [HiddenWidget {
                widget_id: "audit.export".to_owned(),
                reason: "capability_not_enabled",
            }]
        );
    }

    #[test]
    fn a_widget_the_role_does_not_admit_is_hidden_with_a_reason() {
        let profile = haccp();
        // verify.upload is in the HACCP home but an Operator may not render it.
        let resolved = resolve(&profile, Role::Operator, Breakpoint::Desktop, None, None);
        assert!(
            resolved
                .hidden
                .iter()
                .any(|hidden| hidden.widget_id == "verify.upload"
                    && hidden.reason == "role_not_admitted"),
            "{:?}",
            resolved.hidden
        );
        assert!(!resolved.layout.widget_ids().any(|id| id == "verify.upload"));
    }

    #[test]
    fn an_unknown_stored_widget_is_hidden() {
        let profile = haccp();
        let user = LayoutDocument {
            widgets: vec![entry("haccp.temperature", 0)],
            ..LayoutDocument::new(Breakpoint::Desktop)
        };
        let resolved = resolve(
            &profile,
            Role::Owner,
            Breakpoint::Desktop,
            Some(&user),
            None,
        );
        assert!(resolved.layout.widgets.is_empty());
        assert_eq!(resolved.hidden[0].reason, "unknown_widget");
    }
}
