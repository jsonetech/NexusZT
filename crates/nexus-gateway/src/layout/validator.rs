//! Layout validation: structure, registry membership, capability and role
//! gates, governance, and widget config against the manifest `configSchema`.
//!
//! Blueprint UI §2.2/§7 fixes the codes: a malformed or over-limit document is
//! `LAYOUT_INVALID` with the offending field path, and a widget the tenant or
//! role may not use is `WIDGET_NOT_ALLOWED`. The mapping used here:
//!
//! - `LAYOUT_INVALID`: unknown widget id, duplicate widget, bad version,
//!   grid out of bounds or below `minSize`, config outside its schema,
//!   oversized body, governance fields on a user document.
//! - `WIDGET_NOT_ALLOWED`: capability not enabled by the active profile,
//!   role not admitted by `manifest.roles`, widget outside the Owner's
//!   `allowedWidgets`.

use crate::{
    authn::roles::Role,
    profile::{
        registry::{WidgetManifest, WidgetRegistry, WidgetSize},
        schema::Capability,
    },
};

use super::{Breakpoint, LayoutDocument, LayoutError, LayoutWidget, GRID_COLUMNS, LAYOUT_VERSION};

/// What a layout is validated against.
#[derive(Debug, Clone)]
pub struct LayoutPolicy<'a> {
    /// Capabilities enabled by the tenant's active profile.
    pub enabled: &'a [Capability],
    /// Role of the user saving the layout.
    pub role: Role,
    /// Owner-declared widget subset of the role layout, if any.
    pub allowed_widgets: Option<&'a [String]>,
    /// The role layout: its `locked` and `required` entries constrain a user
    /// document.
    pub governance: Option<&'a LayoutDocument>,
    /// Whether governance fields (`allowedWidgets`) are legal in this
    /// document; true only for a role layout itself.
    pub allow_governance_fields: bool,
}

impl<'a> LayoutPolicy<'a> {
    /// A policy for a user document: every capability enabled, no
    /// governance.
    #[must_use]
    pub fn new(enabled: &'a [Capability], role: Role) -> Self {
        Self {
            enabled,
            role,
            allowed_widgets: None,
            governance: None,
            allow_governance_fields: false,
        }
    }
}

/// Validates one layout document.
///
/// # Errors
///
/// Returns the first [`LayoutError`] found, with its field path.
pub fn validate_layout(
    document: &LayoutDocument,
    policy: &LayoutPolicy<'_>,
) -> Result<(), LayoutError> {
    if document.layout_version != LAYOUT_VERSION {
        return Err(LayoutError::invalid("layoutVersion", "version"));
    }

    if let Some(allowed) = &document.allowed_widgets {
        if !policy.allow_governance_fields {
            return Err(LayoutError::invalid("allowedWidgets", "forbidden"));
        }
        let registry = WidgetRegistry::embedded();
        for (index, widget_id) in allowed.iter().enumerate() {
            if registry.manifest(widget_id).is_none() {
                return Err(LayoutError::invalid(
                    format!("allowedWidgets[{index}]"),
                    "unknown_widget",
                ));
            }
        }
    }

    let mut seen: Vec<&str> = Vec::with_capacity(document.widgets.len());
    for (index, widget) in document.widgets.iter().enumerate() {
        validate_widget(widget, index, &seen, policy, document.breakpoint)?;
        seen.push(widget.widget_id.as_str());
    }

    if let Some(governance) = policy.governance {
        validate_governance(document, governance)?;
    }

    Ok(())
}

/// Validates one widget entry; `seen` holds the ids of the entries before it.
fn validate_widget(
    widget: &LayoutWidget,
    index: usize,
    seen: &[&str],
    policy: &LayoutPolicy<'_>,
    breakpoint: Breakpoint,
) -> Result<(), LayoutError> {
    let path = format!("widgets[{index}]");
    let registry = WidgetRegistry::embedded();
    let Some(manifest) = registry.manifest(&widget.widget_id) else {
        return Err(LayoutError::invalid(
            format!("{path}.widgetId"),
            "unknown_widget",
        ));
    };

    let capability = Capability::from_id(&manifest.capability).ok_or_else(|| {
        // The registry test proves every manifest names a capability; this is
        // the defensive answer if the generated file ever drifts.
        LayoutError::invalid(format!("{path}.widgetId"), "unknown_capability")
    })?;
    if !policy.enabled.contains(&capability) {
        return Err(LayoutError::WidgetNotAllowed {
            field: format!("{path}.widgetId"),
            widget_id: widget.widget_id.clone(),
            reason: "capability_not_enabled",
        });
    }
    if !manifest.admits_role(policy.role) {
        return Err(LayoutError::WidgetNotAllowed {
            field: format!("{path}.widgetId"),
            widget_id: widget.widget_id.clone(),
            reason: "role_not_admitted",
        });
    }
    if let Some(allowed) = policy.allowed_widgets {
        if !allowed.iter().any(|id| id == &widget.widget_id) {
            return Err(LayoutError::WidgetNotAllowed {
                field: format!("{path}.widgetId"),
                widget_id: widget.widget_id.clone(),
                reason: "not_in_allowed_widgets",
            });
        }
    }
    if seen.contains(&widget.widget_id.as_str()) {
        return Err(LayoutError::invalid(
            format!("{path}.widgetId"),
            "duplicate",
        ));
    }

    validate_grid(widget, manifest, &path, breakpoint)?;
    validate_config(widget, manifest, &path)?;
    Ok(())
}

/// Grid rules: desktop needs an in-bounds position of at least `minSize`;
/// tablet/mobile carry no grid fields at all (the widget stacks at full
/// width and only its order is stored).
fn validate_grid(
    widget: &LayoutWidget,
    manifest: &WidgetManifest,
    path: &str,
    breakpoint: Breakpoint,
) -> Result<(), LayoutError> {
    if !breakpoint.stores_positions() {
        for (name, value) in [
            ("x", widget.x),
            ("y", widget.y),
            ("w", widget.w),
            ("h", widget.h),
        ] {
            if value.is_some() {
                return Err(LayoutError::invalid(format!("{path}.{name}"), "breakpoint"));
            }
        }
        return Ok(());
    }

    for (name, value) in [
        ("x", widget.x),
        ("y", widget.y),
        ("w", widget.w),
        ("h", widget.h),
    ] {
        if value.is_none() {
            return Err(LayoutError::invalid(format!("{path}.{name}"), "required"));
        }
    }
    // The checks above proved every field is present.
    let (x, w) = (widget.x.unwrap_or(0), widget.w.unwrap_or(0));
    let h = widget.h.unwrap_or(0);
    let minimum = manifest.min_size.unwrap_or(WidgetSize { w: 1, h: 1 });
    if w < minimum.w {
        return Err(LayoutError::invalid(format!("{path}.w"), "min_size"));
    }
    if h < minimum.h {
        return Err(LayoutError::invalid(format!("{path}.h"), "min_size"));
    }
    if x.saturating_add(w) > GRID_COLUMNS {
        return Err(LayoutError::invalid(format!("{path}.w"), "columns"));
    }
    Ok(())
}

/// Validates `widget.config` against the manifest `configSchema`.
fn validate_config(
    widget: &LayoutWidget,
    manifest: &WidgetManifest,
    path: &str,
) -> Result<(), LayoutError> {
    let Some(config) = &widget.config else {
        return Ok(());
    };
    let field = format!("{path}.config");
    match &manifest.config_schema {
        Some(schema) => validate_value(config, schema, &field),
        // No schema: only an empty object has a defined meaning.
        None if config.as_object().is_some_and(serde_json::Map::is_empty) => Ok(()),
        None => Err(LayoutError::invalid(field, "unexpected")),
    }
}

/// Validates one JSON value against the configSchema subset the manifests use:
/// `type` (object, string, integer, boolean, array), `properties`, `required`,
/// `enum`, `minimum`, `maximum`, `additionalProperties: false` and `items`.
fn validate_value(
    value: &serde_json::Value,
    schema: &serde_json::Value,
    path: &str,
) -> Result<(), LayoutError> {
    let schema_type = schema.get("type").and_then(serde_json::Value::as_str);
    match schema_type {
        Some("object") => validate_object(value, schema, path)?,
        Some("string") => {
            let Some(text) = value.as_str() else {
                return Err(LayoutError::invalid(path, "type"));
            };
            if let Some(values) = schema.get("enum").and_then(serde_json::Value::as_array) {
                if !values.iter().any(|allowed| allowed.as_str() == Some(text)) {
                    return Err(LayoutError::invalid(path, "enum"));
                }
            }
        }
        Some("integer") => {
            let Some(number) = as_integer(value) else {
                return Err(LayoutError::invalid(path, "type"));
            };
            if let Some(min) = schema.get("minimum").and_then(serde_json::Value::as_i64) {
                if number < i128::from(min) {
                    return Err(LayoutError::invalid(path, "minimum"));
                }
            }
            if let Some(max) = schema.get("maximum").and_then(serde_json::Value::as_i64) {
                if number > i128::from(max) {
                    return Err(LayoutError::invalid(path, "maximum"));
                }
            }
        }
        Some("boolean") => {
            if !value.is_boolean() {
                return Err(LayoutError::invalid(path, "type"));
            }
        }
        Some("array") => {
            let Some(items) = value.as_array() else {
                return Err(LayoutError::invalid(path, "type"));
            };
            if let Some(item_schema) = schema.get("items") {
                for (index, item) in items.iter().enumerate() {
                    validate_value(item, item_schema, &format!("{path}[{index}]"))?;
                }
            }
        }
        // An untyped schema accepts anything; the manifests always type.
        _ => {}
    }
    Ok(())
}

/// The object branch of [`validate_value`].
fn validate_object(
    value: &serde_json::Value,
    schema: &serde_json::Value,
    path: &str,
) -> Result<(), LayoutError> {
    let Some(object) = value.as_object() else {
        return Err(LayoutError::invalid(path, "type"));
    };
    let properties = schema
        .get("properties")
        .and_then(serde_json::Value::as_object);
    for (key, item) in object {
        match properties.and_then(|properties| properties.get(key)) {
            Some(property) => validate_value(item, property, &format!("{path}.{key}"))?,
            None if schema.get("additionalProperties") == Some(&serde_json::Value::Bool(false)) => {
                return Err(LayoutError::invalid(
                    format!("{path}.{key}"),
                    "additional_property",
                ));
            }
            None => {}
        }
    }
    if let Some(required) = schema.get("required").and_then(serde_json::Value::as_array) {
        for name in required.iter().filter_map(serde_json::Value::as_str) {
            if !object.contains_key(name) {
                return Err(LayoutError::invalid(format!("{path}.{name}"), "required"));
            }
        }
    }
    Ok(())
}

/// A JSON number as an integer, or `None` for floats and non-numbers.
fn as_integer(value: &serde_json::Value) -> Option<i128> {
    if let Some(number) = value.as_i64() {
        Some(i128::from(number))
    } else {
        value.as_u64().map(i128::from)
    }
}

/// A saved user document must keep the role layout's governance entries:
/// `locked` widgets at their exact position and config, `required` widgets
/// present.
fn validate_governance(
    document: &LayoutDocument,
    governance: &LayoutDocument,
) -> Result<(), LayoutError> {
    for entry in &governance.widgets {
        let index = document
            .widgets
            .iter()
            .position(|widget| widget.widget_id == entry.widget_id);
        let Some(index) = index else {
            if entry.locked {
                return Err(LayoutError::invalid("widgets", "locked"));
            }
            if entry.required {
                return Err(LayoutError::invalid("widgets", "required"));
            }
            continue;
        };
        if !entry.locked {
            continue;
        }
        let saved = &document.widgets[index];
        if document.breakpoint.stores_positions()
            && (saved.x, saved.y, saved.w, saved.h) != (entry.x, entry.y, entry.w, entry.h)
        {
            return Err(LayoutError::invalid(format!("widgets[{index}]"), "locked"));
        }
        if saved.config != entry.config {
            return Err(LayoutError::invalid(
                format!("widgets[{index}].config"),
                "locked",
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::layout::{Breakpoint, LayoutWidget};

    const EVERY_CAPABILITY: &[Capability] = &Capability::ALL;

    fn policy<'a>(enabled: &'a [Capability], role: Role) -> LayoutPolicy<'a> {
        LayoutPolicy::new(enabled, role)
    }

    fn doc(widgets: Vec<LayoutWidget>) -> LayoutDocument {
        LayoutDocument {
            layout_version: LAYOUT_VERSION,
            breakpoint: Breakpoint::Desktop,
            widgets,
            allowed_widgets: None,
        }
    }

    fn entry(widget_id: &str) -> LayoutWidget {
        LayoutWidget::placed(widget_id, 0, 0, 4, 4)
    }

    fn error(document: &LayoutDocument, policy: &LayoutPolicy<'_>) -> LayoutError {
        validate_layout(document, policy).expect_err("must be rejected")
    }

    #[test]
    fn a_well_formed_document_is_accepted() {
        let document = doc(vec![
            LayoutWidget::placed("history.table", 0, 0, 8, 6),
            LayoutWidget::placed("export.button", 8, 0, 3, 2),
        ]);
        assert_eq!(
            validate_layout(&document, &policy(EVERY_CAPABILITY, Role::Owner)),
            Ok(())
        );
    }

    #[test]
    fn the_document_version_must_be_one() {
        let mut document = doc(vec![]);
        document.layout_version = 2;
        assert_eq!(
            error(&document, &policy(EVERY_CAPABILITY, Role::Owner)),
            LayoutError::invalid("layoutVersion", "version")
        );
    }

    #[test]
    fn an_unknown_widget_id_is_invalid() {
        let document = doc(vec![entry("haccp.temperature")]);
        assert_eq!(
            error(&document, &policy(EVERY_CAPABILITY, Role::Owner)),
            LayoutError::invalid("widgets[0].widgetId", "unknown_widget")
        );
    }

    #[test]
    fn a_widget_of_a_disabled_capability_is_not_allowed() {
        // audit.export needs `audit.export`, which this policy does not enable.
        let document = doc(vec![entry("audit.export")]);
        let enabled = [Capability::AttestationHistory];
        assert_eq!(
            error(&document, &policy(&enabled, Role::Owner)),
            LayoutError::WidgetNotAllowed {
                field: "widgets[0].widgetId".to_owned(),
                widget_id: "audit.export".to_owned(),
                reason: "capability_not_enabled",
            }
        );
    }

    #[test]
    fn a_widget_the_role_is_not_admitted_to_is_not_allowed() {
        // seal.form lists Owner and Operator; verify.upload lists Owner,
        // Verifier and Auditor.
        let document = doc(vec![entry("seal.form")]);
        assert_eq!(
            error(&document, &policy(EVERY_CAPABILITY, Role::Verifier)),
            LayoutError::WidgetNotAllowed {
                field: "widgets[0].widgetId".to_owned(),
                widget_id: "seal.form".to_owned(),
                reason: "role_not_admitted",
            }
        );
    }

    #[test]
    fn a_widget_outside_allowed_widgets_is_not_allowed() {
        let document = doc(vec![entry("history.table")]);
        let allowed = vec!["seal.form".to_owned()];
        let mut policy = policy(EVERY_CAPABILITY, Role::Owner);
        policy.allowed_widgets = Some(&allowed);
        assert_eq!(
            error(&document, &policy),
            LayoutError::WidgetNotAllowed {
                field: "widgets[0].widgetId".to_owned(),
                widget_id: "history.table".to_owned(),
                reason: "not_in_allowed_widgets",
            }
        );
    }

    #[test]
    fn a_widget_appears_at_most_once() {
        let document = doc(vec![entry("history.table"), entry("history.table")]);
        assert_eq!(
            error(&document, &policy(EVERY_CAPABILITY, Role::Owner)),
            LayoutError::invalid("widgets[1].widgetId", "duplicate")
        );
    }

    #[test]
    fn desktop_entries_need_a_grid_position() {
        let mut widget = entry("history.table");
        widget.w = None;
        let document = doc(vec![widget]);
        assert_eq!(
            error(&document, &policy(EVERY_CAPABILITY, Role::Owner)),
            LayoutError::invalid("widgets[0].w", "required")
        );
    }

    #[test]
    fn a_widget_cannot_leave_the_twelve_column_grid() {
        let document = doc(vec![LayoutWidget::placed("history.table", 10, 0, 4, 6)]);
        assert_eq!(
            error(&document, &policy(EVERY_CAPABILITY, Role::Owner)),
            LayoutError::invalid("widgets[0].w", "columns")
        );
        let document = doc(vec![LayoutWidget::placed("history.table", 0, 0, 20, 6)]);
        assert_eq!(
            error(&document, &policy(EVERY_CAPABILITY, Role::Owner)),
            LayoutError::invalid("widgets[0].w", "columns")
        );
    }

    #[test]
    fn a_widget_below_its_min_size_is_rejected() {
        // history.table has minSize 4x3.
        let document = doc(vec![LayoutWidget::placed("history.table", 0, 0, 2, 3)]);
        assert_eq!(
            error(&document, &policy(EVERY_CAPABILITY, Role::Owner)),
            LayoutError::invalid("widgets[0].w", "min_size")
        );
        let document = doc(vec![LayoutWidget::placed("history.table", 0, 0, 4, 1)]);
        assert_eq!(
            error(&document, &policy(EVERY_CAPABILITY, Role::Owner)),
            LayoutError::invalid("widgets[0].h", "min_size")
        );
    }

    #[test]
    fn tablet_and_mobile_entries_carry_no_grid_fields() {
        let mut document = doc(vec![LayoutWidget::placed("history.table", 0, 0, 8, 6)]);
        document.breakpoint = Breakpoint::Tablet;
        assert_eq!(
            error(&document, &policy(EVERY_CAPABILITY, Role::Owner)),
            LayoutError::invalid("widgets[0].x", "breakpoint")
        );

        let mut order_only = LayoutDocument::new(Breakpoint::Mobile);
        order_only
            .widgets
            .push(LayoutWidget::order_only(&entry("history.table")));
        assert_eq!(
            validate_layout(&order_only, &policy(EVERY_CAPABILITY, Role::Owner)),
            Ok(())
        );
    }

    #[test]
    fn config_must_be_an_object_of_the_declared_type() {
        let mut widget = entry("history.table");
        widget.config = Some(json!({ "pageSize": "many" }));
        let document = doc(vec![widget]);
        assert_eq!(
            error(&document, &policy(EVERY_CAPABILITY, Role::Owner)),
            LayoutError::invalid("widgets[0].config.pageSize", "type")
        );
    }

    #[test]
    fn config_limits_are_enforced() {
        // The blueprint's example: pageSize > 200 is rejected (§7).
        let mut widget = entry("history.table");
        widget.config = Some(json!({ "pageSize": 500 }));
        let document = doc(vec![widget]);
        assert_eq!(
            error(&document, &policy(EVERY_CAPABILITY, Role::Owner)),
            LayoutError::invalid("widgets[0].config.pageSize", "maximum")
        );

        let mut widget = entry("history.table");
        widget.config = Some(json!({ "pageSize": 5 }));
        let document = doc(vec![widget]);
        assert_eq!(
            error(&document, &policy(EVERY_CAPABILITY, Role::Owner)),
            LayoutError::invalid("widgets[0].config.pageSize", "minimum")
        );
    }

    #[test]
    fn config_enums_and_unknown_keys_are_enforced() {
        let mut widget = entry("export.button");
        widget.config = Some(json!({ "scope": "everything" }));
        let document = doc(vec![widget]);
        assert_eq!(
            error(&document, &policy(EVERY_CAPABILITY, Role::Owner)),
            LayoutError::invalid("widgets[0].config.scope", "enum")
        );

        let mut widget = entry("history.table");
        widget.config = Some(json!({ "bogus": true }));
        let document = doc(vec![widget]);
        assert_eq!(
            error(&document, &policy(EVERY_CAPABILITY, Role::Owner)),
            LayoutError::invalid("widgets[0].config.bogus", "additional_property")
        );
    }

    #[test]
    fn array_items_are_validated_with_their_index() {
        let mut widget = entry("history.table");
        widget.config = Some(json!({ "columns": ["id", 7] }));
        let document = doc(vec![widget]);
        assert_eq!(
            error(&document, &policy(EVERY_CAPABILITY, Role::Owner)),
            LayoutError::invalid("widgets[0].config.columns[1]", "type")
        );
    }

    #[test]
    fn a_user_document_cannot_carry_governance_fields() {
        let mut document = doc(vec![]);
        document.allowed_widgets = Some(vec!["history.table".to_owned()]);
        assert_eq!(
            error(&document, &policy(EVERY_CAPABILITY, Role::Owner)),
            LayoutError::invalid("allowedWidgets", "forbidden")
        );

        let mut policy = policy(EVERY_CAPABILITY, Role::Owner);
        policy.allow_governance_fields = true;
        assert_eq!(validate_layout(&document, &policy), Ok(()));
        document.allowed_widgets = Some(vec!["haccp.temperature".to_owned()]);
        assert_eq!(
            error(&document, &policy),
            LayoutError::invalid("allowedWidgets[0]", "unknown_widget")
        );
    }

    #[test]
    fn a_locked_widget_cannot_be_moved_or_reconfigured() {
        let mut governance = doc(vec![LayoutWidget::placed("seal.form", 0, 0, 8, 8)]);
        governance.widgets[0].locked = true;
        let mut policy = policy(EVERY_CAPABILITY, Role::Owner);
        policy.governance = Some(&governance);

        let moved = doc(vec![LayoutWidget::placed("seal.form", 4, 0, 8, 8)]);
        assert_eq!(
            error(&moved, &policy),
            LayoutError::invalid("widgets[0]", "locked")
        );

        let mut reconfigured = doc(vec![LayoutWidget::placed("seal.form", 0, 0, 8, 8)]);
        reconfigured.widgets[0].config = Some(json!({ "showAdvanced": true }));
        assert_eq!(
            error(&reconfigured, &policy),
            LayoutError::invalid("widgets[0].config", "locked")
        );

        let kept = doc(vec![LayoutWidget::placed("seal.form", 0, 0, 8, 8)]);
        assert_eq!(validate_layout(&kept, &policy), Ok(()));
    }

    #[test]
    fn a_locked_or_required_widget_cannot_be_removed() {
        let mut governance = doc(vec![
            LayoutWidget::placed("seal.form", 0, 0, 8, 8),
            LayoutWidget::placed("verify.upload", 0, 8, 6, 5),
        ]);
        governance.widgets[0].locked = true;
        governance.widgets[1].required = true;
        let mut policy = policy(EVERY_CAPABILITY, Role::Owner);
        policy.governance = Some(&governance);

        let removed_locked = doc(vec![LayoutWidget::placed("verify.upload", 0, 8, 6, 5)]);
        assert_eq!(
            error(&removed_locked, &policy),
            LayoutError::invalid("widgets", "locked")
        );

        let removed_required = doc(vec![LayoutWidget::placed("seal.form", 0, 0, 8, 8)]);
        assert_eq!(
            error(&removed_required, &policy),
            LayoutError::invalid("widgets", "required")
        );
    }
}
