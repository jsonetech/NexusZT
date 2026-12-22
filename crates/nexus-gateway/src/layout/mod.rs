//! Server-side layout engine (blueprint UI §2.2, F1-V3).
//!
//! A layout document is the versioned JSON the UI persists and exchanges:
//! widgets with their grid position, config and governance flags, for one
//! breakpoint class ([`Breakpoint`]). The same document is stored per user and
//! breakpoint (`user_layouts`), used for the tenant's role governance
//! (`role_layouts`) and exported/imported between users.
//!
//! - [`validator`] checks a document against the generated widget registry,
//!   the tenant's active profile capabilities, the caller's role and the
//!   Owner-declared governance, and answers the blueprint's exact codes
//!   (`LAYOUT_INVALID` with a field path, `WIDGET_NOT_ALLOWED`).
//! - [`resolver`] applies the precedence `user > role > profile` and merges
//!   the governance entries (locks, required widgets) of the role layout.
//! - [`store`] persists the documents in the authentication database.
//!
//! The routes that expose this live in `routes::ui_layout`.

pub mod resolver;
pub mod store;
pub mod validator;

use serde::{Deserialize, Serialize};

/// The layout document version this build writes and accepts.
pub const LAYOUT_VERSION: u32 = 1;

/// The layout grid width, in logical columns (blueprint UI §2.2).
pub const GRID_COLUMNS: u32 = 12;

/// Largest accepted serialized layout, in bytes.
///
/// The layout is a small document (a few dozen widget entries); a body past
/// this is an attack or a mistake, not a dashboard, and is rejected with
/// `LAYOUT_INVALID` before it is parsed.
pub const MAX_LAYOUT_BYTES: usize = 64 * 1024;

/// A breakpoint class: the layout is stored once per class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Breakpoint {
    /// `desktop`, at least 1200px: 12 columns, exact positions.
    Desktop,
    /// `tablet`, 768-1199px: 6 columns, order only.
    Tablet,
    /// `mobile`, under 768px: one stacked column, order only.
    Mobile,
}

impl Breakpoint {
    /// Every breakpoint class.
    pub const ALL: [Self; 3] = [Self::Desktop, Self::Tablet, Self::Mobile];

    /// Stable wire label, exactly the value the database CHECK admits.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Desktop => "desktop",
            Self::Tablet => "tablet",
            Self::Mobile => "mobile",
        }
    }

    /// Whether the layout stores exact grid positions (desktop) or only an
    /// order (tablet and mobile, where the width is 100%).
    #[must_use]
    pub const fn stores_positions(self) -> bool {
        matches!(self, Self::Desktop)
    }
}

impl std::fmt::Display for Breakpoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl std::str::FromStr for Breakpoint {
    type Err = UnknownBreakpoint;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|breakpoint| breakpoint.as_str() == value)
            .ok_or_else(|| UnknownBreakpoint(value.to_owned()))
    }
}

/// Why a breakpoint label was rejected.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unknown breakpoint: {0:?} (expected desktop, tablet or mobile)")]
pub struct UnknownBreakpoint(pub String);

/// One widget placed on the grid.
///
/// On `desktop` the four grid fields are required; on `tablet`/`mobile` they
/// must be absent because the widget stacks at full width and only its order
/// matters. `config` is validated against the widget's `configSchema`.
/// `locked` and `required` are governance state: the Owner declares them in
/// the tenant's role layout, and the resolver reports the effective values.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LayoutWidget {
    /// Widget id of the v1 catalog.
    #[serde(rename = "widgetId")]
    pub widget_id: String,
    /// Widget configuration, validated against its manifest `configSchema`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub config: Option<serde_json::Value>,
    /// Grid column of the left edge (desktop).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x: Option<u32>,
    /// Grid row of the top edge (desktop).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub y: Option<u32>,
    /// Width in columns (desktop).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub w: Option<u32>,
    /// Height in row units (desktop).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub h: Option<u32>,
    /// Fixed position, not removable; set by the Owner.
    #[serde(default, skip_serializing_if = "is_false")]
    pub locked: bool,
    /// Cannot be removed; set by the Owner.
    #[serde(default, skip_serializing_if = "is_false")]
    pub required: bool,
}

impl LayoutWidget {
    /// A desktop entry at `(x, y)` with size `(w, h)` and no config.
    #[must_use]
    pub fn placed(widget_id: &str, x: u32, y: u32, w: u32, h: u32) -> Self {
        Self {
            widget_id: widget_id.to_owned(),
            config: None,
            x: Some(x),
            y: Some(y),
            w: Some(w),
            h: Some(h),
            locked: false,
            required: false,
        }
    }

    /// An order-only entry (tablet/mobile), keeping config and governance.
    #[must_use]
    pub fn order_only(&self) -> Self {
        Self {
            widget_id: self.widget_id.clone(),
            config: self.config.clone(),
            x: None,
            y: None,
            w: None,
            h: None,
            locked: self.locked,
            required: self.required,
        }
    }
}

fn is_false(value: &bool) -> bool {
    !*value
}

/// One breakpoint's layout document.
///
/// `allowedWidgets` is governance: only a role layout may carry it, and the
/// validator rejects it on a user document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LayoutDocument {
    /// Document version, [`LAYOUT_VERSION`].
    #[serde(rename = "layoutVersion")]
    pub layout_version: u32,
    /// Breakpoint class this layout belongs to.
    pub breakpoint: Breakpoint,
    /// Widgets in render order (z-order on the desktop grid).
    #[serde(default)]
    pub widgets: Vec<LayoutWidget>,
    /// Owner-declared subset of widgets a role may use; `None` means every
    /// widget its capabilities and manifest roles admit.
    #[serde(
        rename = "allowedWidgets",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub allowed_widgets: Option<Vec<String>>,
}

impl LayoutDocument {
    /// An empty desktop-acceptable document for `breakpoint`.
    #[must_use]
    pub fn new(breakpoint: Breakpoint) -> Self {
        Self {
            layout_version: LAYOUT_VERSION,
            breakpoint,
            widgets: Vec::new(),
            allowed_widgets: None,
        }
    }

    /// The widget ids in document order.
    pub fn widget_ids(&self) -> impl Iterator<Item = &str> {
        self.widgets.iter().map(|widget| widget.widget_id.as_str())
    }

    /// The same layout projected to `breakpoint`: desktop keeps the grid,
    /// tablet/mobile keep only the order.
    #[must_use]
    pub fn for_breakpoint(&self, breakpoint: Breakpoint) -> Self {
        let widgets = if breakpoint.stores_positions() {
            self.widgets.clone()
        } else {
            self.widgets.iter().map(LayoutWidget::order_only).collect()
        };
        Self {
            layout_version: LAYOUT_VERSION,
            breakpoint,
            widgets,
            allowed_widgets: self.allowed_widgets.clone(),
        }
    }
}

/// Where the resolved layout came from (blueprint UI §2.2 precedence).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutSource {
    /// The user's own saved layout (`user_layouts`).
    User,
    /// The tenant's layout for the user's role (`role_layouts`).
    Role,
    /// The active profile's default home (`[ui] home`).
    Profile,
}

impl LayoutSource {
    /// Stable wire label.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Role => "role",
            Self::Profile => "profile",
        }
    }
}

/// A widget kept out of the rendered layout, with the reason.
///
/// Per blueprint UI §2.2 a widget the active profile no longer enables is
/// hidden with a notice, never deleted from the stored layout.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HiddenWidget {
    /// Widget id.
    #[serde(rename = "widgetId")]
    pub widget_id: String,
    /// Why it is hidden: `capability_not_enabled`, `role_not_admitted` or
    /// `unknown_widget`.
    pub reason: &'static str,
}

/// The layout a request resolves to, with its precedence source.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedLayout {
    /// The layer the layout came from.
    pub source: LayoutSource,
    /// The effective document (breakpoint set, governance merged).
    pub layout: LayoutDocument,
    /// Widgets of the stored layout kept out of the render, with reasons.
    pub hidden: Vec<HiddenWidget>,
}

/// Why a layout document was rejected.
///
/// [`LayoutError::Invalid`] maps to `LAYOUT_INVALID` (HTTP 400) and
/// [`LayoutError::WidgetNotAllowed`] to `WIDGET_NOT_ALLOWED` (HTTP 403).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LayoutError {
    /// The document is malformed or breaks a structural rule.
    #[error("layout is invalid: {field} ({code})")]
    Invalid {
        /// Field path, e.g. `widgets[2].config.pageSize`.
        field: String,
        /// Machine-readable reason, e.g. `maximum`.
        code: &'static str,
    },
    /// The document is well-formed but requests a widget this
    /// tenant/role may not use.
    #[error("widget {widget_id:?} is not allowed ({reason})")]
    WidgetNotAllowed {
        /// Field path of the offending entry.
        field: String,
        /// The widget id.
        widget_id: String,
        /// Why it is not allowed: `capability_not_enabled`,
        /// `role_not_admitted` or `not_in_allowed_widgets`.
        reason: &'static str,
    },
}

impl LayoutError {
    /// A structural error at `field`.
    #[must_use]
    pub fn invalid(field: impl Into<String>, code: &'static str) -> Self {
        Self::Invalid {
            field: field.into(),
            code,
        }
    }

    /// The `error` code of the answer body.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Invalid { .. } => "LAYOUT_INVALID",
            Self::WidgetNotAllowed { .. } => "WIDGET_NOT_ALLOWED",
        }
    }
}

/// Parses a layout body, enforcing [`MAX_LAYOUT_BYTES`] before parsing.
///
/// # Errors
///
/// Returns `LAYOUT_INVALID` with field `layout` when the body is too large or
/// is not a layout document.
pub fn parse_document(body: &[u8]) -> Result<LayoutDocument, LayoutError> {
    if body.len() > MAX_LAYOUT_BYTES {
        return Err(LayoutError::invalid("layout", "too_large"));
    }
    serde_json::from_slice(body).map_err(|_| LayoutError::invalid("layout", "malformed"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breakpoints_round_trip_and_match_the_database_check() {
        let labels: Vec<&str> = Breakpoint::ALL.iter().map(|b| b.as_str()).collect();
        assert_eq!(labels, ["desktop", "tablet", "mobile"]);
        for breakpoint in Breakpoint::ALL {
            assert_eq!(breakpoint.as_str().parse::<Breakpoint>(), Ok(breakpoint));
            assert_eq!(breakpoint.to_string(), breakpoint.as_str());
            assert_eq!(
                serde_json::to_string(&breakpoint).expect("serialize"),
                format!("\"{}\"", breakpoint.as_str())
            );
        }
        assert!(matches!(
            "watch".parse::<Breakpoint>(),
            Err(UnknownBreakpoint(label)) if label == "watch"
        ));
        assert!(Breakpoint::Desktop.stores_positions());
        assert!(!Breakpoint::Tablet.stores_positions());
        assert!(!Breakpoint::Mobile.stores_positions());
    }

    #[test]
    fn a_document_round_trips_through_its_versioned_json() {
        let mut document = LayoutDocument::new(Breakpoint::Desktop);
        let mut widget = LayoutWidget::placed("history.table", 0, 0, 8, 6);
        widget.config = Some(serde_json::json!({ "pageSize": 50 }));
        widget.required = true;
        document.widgets.push(widget);

        let text = serde_json::to_string(&document).expect("serialize");
        assert!(text.contains("\"layoutVersion\":1"));
        assert!(text.contains("\"widgetId\":\"history.table\""));
        assert!(!text.contains("\"locked\""), "false flags are omitted");
        let parsed = parse_document(text.as_bytes()).expect("parse");
        assert_eq!(parsed, document);
    }

    #[test]
    fn unknown_fields_and_bad_versions_are_rejected() {
        let unknown = br#"{"layoutVersion":1,"breakpoint":"desktop","widgets":[],"extra":true}"#;
        assert_eq!(
            parse_document(unknown),
            Err(LayoutError::invalid("layout", "malformed"))
        );
        let wrong_breakpoint = br#"{"layoutVersion":1,"breakpoint":"watch","widgets":[]}"#;
        assert_eq!(
            parse_document(wrong_breakpoint),
            Err(LayoutError::invalid("layout", "malformed"))
        );
    }

    #[test]
    fn an_oversized_body_is_rejected_before_parsing() {
        let mut body =
            br#"{"layoutVersion":1,"breakpoint":"desktop","widgets":[],"allowedWidgets":["#
                .to_vec();
        // Fill past the cap with a valid string tail so only the size rejects it.
        let filler = "x".repeat(MAX_LAYOUT_BYTES);
        body.extend_from_slice(filler.as_bytes());
        body.extend_from_slice(b"]}");
        assert_eq!(
            parse_document(&body),
            Err(LayoutError::invalid("layout", "too_large"))
        );
    }

    #[test]
    fn projecting_to_a_smaller_breakpoint_keeps_the_order_only() {
        let mut document = LayoutDocument::new(Breakpoint::Desktop);
        document.widgets.push(LayoutWidget::placed("a", 0, 0, 4, 4));
        document.widgets.push(LayoutWidget::placed("b", 4, 0, 8, 6));

        let tablet = document.for_breakpoint(Breakpoint::Tablet);
        assert_eq!(tablet.breakpoint, Breakpoint::Tablet);
        let ids: Vec<&str> = tablet.widget_ids().collect();
        assert_eq!(ids, ["a", "b"]);
        for widget in &tablet.widgets {
            assert_eq!(
                (widget.x, widget.y, widget.w, widget.h),
                (None, None, None, None)
            );
        }
        assert_eq!(document.for_breakpoint(Breakpoint::Desktop), document);
    }

    #[test]
    fn the_error_codes_are_the_blueprint_codes() {
        assert_eq!(LayoutError::invalid("x", "type").code(), "LAYOUT_INVALID");
        assert_eq!(
            LayoutError::WidgetNotAllowed {
                field: "widgets[0].widgetId".to_owned(),
                widget_id: "seal.form".to_owned(),
                reason: "role_not_admitted",
            }
            .code(),
            "WIDGET_NOT_ALLOWED"
        );
        assert_eq!(LayoutSource::User.as_str(), "user");
        assert_eq!(LayoutSource::Role.as_str(), "role");
        assert_eq!(LayoutSource::Profile.as_str(), "profile");
    }
}
