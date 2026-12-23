//! Typed shape of an industry profile document (blueprint B2.2) and the
//! closed sets its cross-references are validated against.
//!
//! Every struct denies unknown fields: a profile that grows a key the loader
//! does not know fails to parse instead of being silently ignored. The
//! capability enum, the widget registry ([`super::registry`]) and the
//! vocabulary key set mirror the blueprint's UI part; industry specifics live
//! only in the TOML documents.
//!
//! Field names are the TOML ones (`snake_case`), and the API serializes a
//! profile with the same names so a stored document reads back identically.

use std::collections::BTreeMap;
use std::fmt;

use nexus_acp::receipt::ReceiptKind;
use serde::{Deserialize, Serialize};

/// A closed product capability (blueprint §4.2).
///
/// This enum is closed by version: an industry composes from existing
/// capabilities and never adds one. `device.enroll` and `verify.portal` are
/// part of the enum but have no widget in v1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Capability {
    /// Capture and seal a receipt (`SealForm`).
    AttestationSeal,
    /// Receipt history with filters (`HistoryTable`).
    AttestationHistory,
    /// Export a verifiable bundle (`ExportPanel`).
    BundleExport,
    /// Verify a bundle (`VerifyPanel`).
    BundleVerify,
    /// Capture without a network and sync later (`OfflineQueue`).
    OfflineCapture,
    /// Enroll a device (`DeviceEnroll`) - v2, no widget in v1.
    DeviceEnroll,
    /// Manage the tenant's users (`UserAdmin`).
    AdminUsers,
    /// Manage the industry profile (`ProfileAdmin`).
    AdminProfile,
    /// Auditor export (`AuditExport`).
    AuditExport,
    /// Verifier portal (`VerifierPortal`) - v2, no widget in v1.
    VerifyPortal,
    /// Navigation, exact claim and contextual help - no domain.
    UiMeta,
}

impl Capability {
    /// Every capability of the closed enum, in blueprint order.
    pub const ALL: [Self; 11] = [
        Self::AttestationSeal,
        Self::AttestationHistory,
        Self::BundleExport,
        Self::BundleVerify,
        Self::OfflineCapture,
        Self::DeviceEnroll,
        Self::AdminUsers,
        Self::AdminProfile,
        Self::AuditExport,
        Self::VerifyPortal,
        Self::UiMeta,
    ];

    /// Stable wire id, exactly the string a profile writes.
    #[must_use]
    pub const fn as_id(self) -> &'static str {
        match self {
            Self::AttestationSeal => "attestation.seal",
            Self::AttestationHistory => "attestation.history",
            Self::BundleExport => "bundle.export",
            Self::BundleVerify => "bundle.verify",
            Self::OfflineCapture => "offline.capture",
            Self::DeviceEnroll => "device.enroll",
            Self::AdminUsers => "admin.users",
            Self::AdminProfile => "admin.profile",
            Self::AuditExport => "audit.export",
            Self::VerifyPortal => "verify.portal",
            Self::UiMeta => "ui.meta",
        }
    }

    /// Resolves a profile string; `None` for an id outside the enum.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|capability| capability.as_id() == id)
    }
}

impl fmt::Display for Capability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_id())
    }
}

/// The capability `widget` belongs to, or `None` for an unknown widget id.
///
/// Widget ids come from the generated registry ([`super::registry`]), never
/// from a hand-kept table.
#[must_use]
pub fn widget_capability(widget: &str) -> Option<Capability> {
    super::registry::WidgetRegistry::embedded().capability(widget)
}

/// Vocabulary keys a profile may declare (blueprint UI §6.1).
///
/// Keys are generic UI labels - `receipt`, `verifier`, `seal.action`,
/// `history.title`, ... - and never an industry name (a key like
/// `domain.field.label` is forbidden). Only the values carry industry text. The
/// set grows with the UI's string catalog; it is deliberately not open-ended.
pub const GENERIC_VOCABULARY_KEYS: &[&str] = &[
    "receipt",
    "receipts",
    "verifier",
    "verifiers",
    "seal.action",
    "seal.submit",
    "history.title",
    "history.empty",
    "verify.action",
    "verify.upload",
    "verify.result",
    "export.action",
    "audit.export",
    "nav.seal",
    "nav.history",
    "nav.verify",
    "nav.export",
    "nav.admin",
    "field.required",
    "field.optional",
    "offline.queued",
    "sync.pending",
    "claim.text",
    "help.topic",
    "admin.users",
    "admin.profile",
    "tenant.keys",
    "profile.active",
    "profile.catalog",
];

/// Why a profile document was rejected by [`Profile::validate`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ValidationError {
    /// The profile id is not a safe path/API component.
    #[error("profile id {0:?} must be lowercase ascii letters, digits or '-'")]
    InvalidProfileId(String),
    /// A profile is versioned from 1.
    #[error("profile version must be at least 1")]
    ZeroVersion,
    /// A capability string outside [`Capability::ALL`].
    #[error("unknown capability {0:?}")]
    UnknownCapability(String),
    /// A widget id outside the widget registry.
    #[error("unknown widget {0:?}")]
    UnknownWidget(String),
    /// A home widget whose capability the profile does not enable.
    #[error("widget {widget:?} needs capability {capability}, which the profile does not enable")]
    CapabilityNotEnabled {
        /// The widget id.
        widget: String,
        /// The capability the widget belongs to.
        capability: Capability,
    },
    /// A nav entry for a capability the profile does not enable.
    #[error("nav capability {0:?} is not enabled by the profile")]
    NavCapabilityNotEnabled(String),
    /// A vocabulary key that is not generic.
    #[error("vocabulary key {0:?} is not a generic UI key")]
    NonGenericVocabularyKey(String),
    /// Two questions share an id.
    #[error("duplicate question id {0:?}")]
    DuplicateQuestionId(String),
    /// Two payload schemas share an id.
    #[error("duplicate payload schema id {0:?}")]
    DuplicateSchemaId(String),
    /// A payload schema has an empty id.
    #[error("payload schema id must not be empty")]
    EmptySchemaId,
    /// A receipt kind code no [`ReceiptKind`] has.
    #[error("receipt kind code {0} is not a known ReceiptKind")]
    UnknownKindCode(u32),
    /// A schema id referenced from the document but not declared.
    #[error("unknown schema id {0:?}")]
    UnknownSchemaId(String),
    /// An `enum` field without allowed values.
    #[error("enum field {field:?} of schema {schema:?} has no values")]
    EnumFieldWithoutValues {
        /// The payload schema id.
        schema: String,
        /// The field name.
        field: String,
    },
    /// `values` on a non-`enum` field.
    #[error("field {field:?} of schema {schema:?} declares values but is not an enum")]
    UnexpectedFieldValues {
        /// The payload schema id.
        schema: String,
        /// The field name.
        field: String,
    },
    /// `max_len` on a non-`string` field.
    #[error("field {field:?} of schema {schema:?} declares max_len but is not a string")]
    UnexpectedFieldMaxLen {
        /// The payload schema id.
        schema: String,
        /// The field name.
        field: String,
    },
}

/// Every problem found in one document, so a fix sees all of them at once.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ValidationErrors(pub Vec<ValidationError>);

impl fmt::Display for ValidationErrors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, error) in self.0.iter().enumerate() {
            if index > 0 {
                f.write_str("; ")?;
            }
            write!(f, "{error}")?;
        }
        Ok(())
    }
}

impl std::error::Error for ValidationErrors {}

/// One industry profile document (blueprint B2.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    /// Stable profile id, also the TOML file name.
    pub id: String,
    /// Human name shown in the profile catalog.
    pub name: String,
    /// Document version, from 1.
    pub version: u32,
    /// Label substitution: generic UI key -> text.
    #[serde(default)]
    pub vocabulary: BTreeMap<String, String>,
    /// Registration wizard decision tree.
    #[serde(default)]
    pub questions: Vec<Question>,
    /// Enabled capabilities of the closed enum.
    pub capabilities: Capabilities,
    /// Home composition and navigation.
    pub ui: UiSection,
    /// Payload schemas sealed under this profile.
    #[serde(default)]
    pub payload_schemas: Vec<PayloadSchema>,
    /// Regulatory traceability of sealed evidence.
    #[serde(default)]
    pub compliance_map: Vec<ComplianceRule>,
}

/// The `[capabilities]` table: the enabled capability ids.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Capabilities {
    /// Capability ids, each one of [`Capability::ALL`].
    pub items: Vec<String>,
}

/// The `[ui]` table: home composition and navigation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UiSection {
    /// Default schema of widgets that do not name one (`$profile.primarySchema`).
    pub primary_schema: Option<String>,
    /// Widgets of the home, in order.
    pub home: Vec<HomeEntry>,
    /// Sidebar navigation entries.
    #[serde(default)]
    pub nav: Vec<NavItem>,
}

/// One `home` entry: a widget id, or a widget bound to a payload schema.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum HomeEntry {
    /// A widget with its default configuration.
    Plain(String),
    /// A widget with an explicit schema binding.
    Configured(HomeWidget),
}

impl HomeEntry {
    /// The widget id, however the entry was written.
    #[must_use]
    pub fn widget(&self) -> &str {
        match self {
            Self::Plain(widget) => widget,
            Self::Configured(configured) => &configured.widget,
        }
    }

    /// The payload schema the entry is bound to, if any.
    #[must_use]
    pub fn schema_id(&self) -> Option<&str> {
        match self {
            Self::Plain(_) => None,
            Self::Configured(configured) => configured.schema_id.as_deref(),
        }
    }
}

/// A home widget with an explicit schema binding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HomeWidget {
    /// Widget id of the v1 catalog.
    pub widget: String,
    /// Payload schema the widget seals with.
    pub schema_id: Option<String>,
}

/// One `[ui] nav` entry: a capability and the vocabulary key of its label.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NavItem {
    /// Capability id of the closed enum, enabled by the profile.
    pub capability: String,
    /// Generic vocabulary key of the label.
    pub label_key: String,
}

/// One registration question of the wizard.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Question {
    /// Stable question id.
    pub id: String,
    /// Question text shown to the user.
    pub text: String,
    /// Answers the user can choose from.
    pub choices: Vec<String>,
}

/// One `[[payload_schemas]]` entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PayloadSchema {
    /// Stable schema id (`<domain>.<name>.v<n>`), referenced by widgets.
    pub id: String,
    /// Wire code of the nexus-acp [`ReceiptKind`] the payload seals as.
    pub kind_code: u32,
    /// Typed fields of the payload.
    pub fields: Vec<SchemaField>,
}

/// One typed field of a [`PayloadSchema`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SchemaField {
    /// Field name inside the payload.
    pub name: String,
    /// Field type.
    #[serde(rename = "type")]
    pub field_type: FieldType,
    /// Whether the payload must carry the field (default `false`).
    #[serde(default)]
    pub required: bool,
    /// Unit of a numeric field (`mC`, ...).
    pub unit: Option<String>,
    /// Maximum length of a string field.
    pub max_len: Option<u64>,
    /// Allowed values of an `enum` field.
    pub values: Option<Vec<String>>,
}

/// The field types of a payload schema (blueprint B2.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FieldType {
    /// Integer number.
    Int,
    /// UTF-8 string.
    String,
    /// Boolean.
    Bool,
    /// One of a closed list of strings.
    Enum,
}

/// One `[[compliance_map]]` entry: a rule and the evidence that proves it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComplianceRule {
    /// The regulatory rule, as cited to an auditor.
    pub rule: String,
    /// Receipt kind the evidence seals as.
    pub kind_code: u32,
    /// Payload schema the evidence belongs to, when it names one.
    pub schema_id: Option<String>,
    /// Payload fields the rule needs.
    pub fields: Vec<String>,
}

impl Profile {
    /// Checks every cross-reference of the document against the closed sets.
    ///
    /// Capability ids must exist in [`Capability::ALL`], widgets in the
    /// generated widget registry ([`super::registry`]) and use an enabled
    /// capability, kind codes must decode with [`ReceiptKind::from_code`], every
    /// referenced schema id must be declared in this profile's own
    /// `payload_schemas`, and vocabulary keys must be generic.
    ///
    /// # Errors
    ///
    /// Returns every broken reference found, not just the first.
    pub fn validate(&self) -> Result<(), ValidationErrors> {
        let mut errors = Vec::new();

        if self.id.is_empty()
            || !self
                .id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        {
            errors.push(ValidationError::InvalidProfileId(self.id.clone()));
        }
        if self.version == 0 {
            errors.push(ValidationError::ZeroVersion);
        }

        let mut enabled: Vec<Capability> = Vec::new();
        for item in &self.capabilities.items {
            match Capability::from_id(item) {
                Some(capability) => enabled.push(capability),
                None => errors.push(ValidationError::UnknownCapability(item.clone())),
            }
        }

        for key in self.vocabulary.keys() {
            if !GENERIC_VOCABULARY_KEYS.contains(&key.as_str()) {
                errors.push(ValidationError::NonGenericVocabularyKey(key.clone()));
            }
        }

        let mut question_ids = std::collections::BTreeSet::new();
        for question in &self.questions {
            if !question_ids.insert(question.id.as_str()) {
                errors.push(ValidationError::DuplicateQuestionId(question.id.clone()));
            }
        }

        let mut schema_ids: Vec<&str> = Vec::new();
        for schema in &self.payload_schemas {
            if schema.id.trim().is_empty() {
                errors.push(ValidationError::EmptySchemaId);
            }
            if schema_ids.contains(&schema.id.as_str()) {
                errors.push(ValidationError::DuplicateSchemaId(schema.id.clone()));
            }
            schema_ids.push(&schema.id);
            if ReceiptKind::from_code(schema.kind_code).is_err() {
                errors.push(ValidationError::UnknownKindCode(schema.kind_code));
            }
            for field in &schema.fields {
                match field.field_type {
                    FieldType::Enum => {
                        if field.values.as_ref().is_none_or(Vec::is_empty) {
                            errors.push(ValidationError::EnumFieldWithoutValues {
                                schema: schema.id.clone(),
                                field: field.name.clone(),
                            });
                        }
                    }
                    _ => {
                        if field.values.is_some() {
                            errors.push(ValidationError::UnexpectedFieldValues {
                                schema: schema.id.clone(),
                                field: field.name.clone(),
                            });
                        }
                    }
                }
                if field.max_len.is_some() && field.field_type != FieldType::String {
                    errors.push(ValidationError::UnexpectedFieldMaxLen {
                        schema: schema.id.clone(),
                        field: field.name.clone(),
                    });
                }
            }
        }

        if let Some(schema_id) = &self.ui.primary_schema {
            if !schema_ids.contains(&schema_id.as_str()) {
                errors.push(ValidationError::UnknownSchemaId(schema_id.clone()));
            }
        }
        for entry in &self.ui.home {
            let widget = entry.widget();
            match widget_capability(widget) {
                Some(capability) if enabled.contains(&capability) => {}
                Some(capability) => errors.push(ValidationError::CapabilityNotEnabled {
                    widget: widget.to_owned(),
                    capability,
                }),
                None => errors.push(ValidationError::UnknownWidget(widget.to_owned())),
            }
            if let Some(schema_id) = entry.schema_id() {
                if !schema_ids.contains(&schema_id) {
                    errors.push(ValidationError::UnknownSchemaId(schema_id.to_owned()));
                }
            }
        }
        for nav in &self.ui.nav {
            match Capability::from_id(&nav.capability) {
                Some(capability) if enabled.contains(&capability) => {}
                Some(_) => errors.push(ValidationError::NavCapabilityNotEnabled(
                    nav.capability.clone(),
                )),
                None => errors.push(ValidationError::UnknownCapability(nav.capability.clone())),
            }
            if !GENERIC_VOCABULARY_KEYS.contains(&nav.label_key.as_str()) {
                errors.push(ValidationError::NonGenericVocabularyKey(
                    nav.label_key.clone(),
                ));
            }
        }

        for rule in &self.compliance_map {
            if ReceiptKind::from_code(rule.kind_code).is_err() {
                errors.push(ValidationError::UnknownKindCode(rule.kind_code));
            }
            if let Some(schema_id) = &rule.schema_id {
                if !schema_ids.contains(&schema_id.as_str()) {
                    errors.push(ValidationError::UnknownSchemaId(schema_id.clone()));
                }
            }
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(ValidationErrors(errors))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_capability_enum_is_the_blueprint_enum() {
        let ids: Vec<&str> = Capability::ALL.iter().map(|c| c.as_id()).collect();
        assert_eq!(
            ids,
            [
                "attestation.seal",
                "attestation.history",
                "bundle.export",
                "bundle.verify",
                "offline.capture",
                "device.enroll",
                "admin.users",
                "admin.profile",
                "audit.export",
                "verify.portal",
                "ui.meta",
            ]
        );
        for capability in Capability::ALL {
            assert_eq!(Capability::from_id(capability.as_id()), Some(capability));
            assert_eq!(capability.to_string(), capability.as_id());
        }
        assert_eq!(Capability::from_id("haccp.temperature"), None);
    }

    #[test]
    fn vocabulary_keys_are_generic_and_dotted_lowercase() {
        for key in GENERIC_VOCABULARY_KEYS {
            assert_eq!(*key, key.to_lowercase(), "{key}");
            assert!(
                key.split('.').all(|segment| !segment.is_empty()
                    && segment
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')),
                "{key}"
            );
            for industry in ["haccp", "ai-act", "ai_act", "food", "temperature"] {
                assert!(!key.contains(industry), "{key} carries {industry}");
            }
        }
        for expected in ["receipt", "verifier", "seal.action", "history.title"] {
            assert!(GENERIC_VOCABULARY_KEYS.contains(&expected), "{expected}");
        }
    }
}
