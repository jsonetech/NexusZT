//! Embedded profile catalog: the shipped documents, parsed and validated.
//!
//! The two shipped profiles are compiled in with [`include_str!`], so loading
//! never depends on the working directory or on files beside the binary. The
//! catalog parses and validates them on construction; a broken document is a
//! [`LoadError`], never a silently skipped profile.

use std::collections::BTreeMap;

use super::schema::{Profile, ValidationErrors};

/// One embedded profile document.
struct ShippedProfile {
    /// Repository-relative path, for error messages.
    file: &'static str,
    /// The document itself.
    document: &'static str,
}

/// The profiles shipped in this build.
const SHIPPED: &[ShippedProfile] = &[
    ShippedProfile {
        file: "config/profiles/haccp.toml",
        document: include_str!("../../../../config/profiles/haccp.toml"),
    },
    ShippedProfile {
        file: "config/profiles/ai-act.toml",
        document: include_str!("../../../../config/profiles/ai-act.toml"),
    },
];

/// Errors from parsing or validating a profile document.
#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    /// The TOML does not match the typed document (a syntax error or an
    /// unknown field).
    #[error("profile {file}: {source}")]
    Parse {
        /// Repository-relative path of the document.
        file: &'static str,
        /// The TOML error.
        #[source]
        source: toml::de::Error,
    },
    /// The document parses but a cross-reference is broken.
    #[error("profile {file} is invalid: {source}")]
    Invalid {
        /// Repository-relative path of the document.
        file: &'static str,
        /// Every broken reference found.
        #[source]
        source: ValidationErrors,
    },
    /// Two documents declare the same profile id.
    #[error("duplicate profile id {id:?}")]
    DuplicateId {
        /// The repeated id.
        id: String,
    },
}

/// The profiles available to this gateway, by id.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProfileCatalog {
    profiles: BTreeMap<String, Profile>,
}

impl ProfileCatalog {
    /// Parses and validates the shipped profiles.
    ///
    /// # Errors
    ///
    /// Returns [`LoadError`] if a shipped document does not parse, breaks a
    /// cross-reference, or two documents share an id.
    pub fn load() -> Result<Self, LoadError> {
        let mut profiles = BTreeMap::new();
        for shipped in SHIPPED {
            let profile: Profile =
                toml::from_str(shipped.document).map_err(|source| LoadError::Parse {
                    file: shipped.file,
                    source,
                })?;
            profile.validate().map_err(|source| LoadError::Invalid {
                file: shipped.file,
                source,
            })?;
            if profiles.contains_key(&profile.id) {
                return Err(LoadError::DuplicateId { id: profile.id });
            }
            profiles.insert(profile.id.clone(), profile);
        }
        Ok(Self { profiles })
    }

    /// The profile with `id`, if the catalog has it.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&Profile> {
        self.profiles.get(id)
    }

    /// Every profile, ordered by id.
    pub fn list(&self) -> impl Iterator<Item = &Profile> {
        self.profiles.values()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::schema::ValidationError;

    /// The HACCP document as shipped, for tampering in tests only: the files
    /// themselves are never edited to produce an error case.
    ///
    /// Normalized to LF because the checkout may hand `include_str!` CRLF
    /// (core.autocrlf on Windows) and the tampers below split on line endings.
    fn haccp() -> String {
        SHIPPED[0].document.replace("\r\n", "\n")
    }

    fn validate_tampered(document: &str) -> Result<Profile, LoadError> {
        let profile: Profile = toml::from_str(document).map_err(|source| LoadError::Parse {
            file: "tampered",
            source,
        })?;
        profile.validate().map_err(|source| LoadError::Invalid {
            file: "tampered",
            source,
        })?;
        Ok(profile)
    }

    fn invalid_errors(document: &str) -> Vec<ValidationError> {
        match validate_tampered(document) {
            Err(LoadError::Invalid { source, .. }) => source.0,
            other => panic!("expected a validation error, got {other:?}"),
        }
    }

    #[test]
    fn both_shipped_profiles_load() {
        let catalog = ProfileCatalog::load().expect("the shipped profiles must load");
        assert!(catalog.get("haccp").is_some());
        assert!(catalog.get("ai-act").is_some());
        assert_eq!(catalog.get("missing"), None);
    }

    #[test]
    fn the_catalog_lists_profiles_by_id() {
        let catalog = ProfileCatalog::load().expect("load");
        let ids: Vec<&str> = catalog.list().map(|profile| profile.id.as_str()).collect();
        assert_eq!(ids, ["ai-act", "haccp"]);
    }

    #[test]
    fn the_shipped_profiles_use_the_full_b2_2_schema() {
        let catalog = ProfileCatalog::load().expect("load");
        for profile in catalog.list() {
            assert!(!profile.vocabulary.is_empty(), "{}", profile.id);
            assert!(!profile.questions.is_empty(), "{}", profile.id);
            assert!(!profile.capabilities.items.is_empty(), "{}", profile.id);
            assert!(!profile.ui.home.is_empty(), "{}", profile.id);
            assert!(!profile.ui.nav.is_empty(), "{}", profile.id);
            assert!(!profile.payload_schemas.is_empty(), "{}", profile.id);
            assert!(!profile.compliance_map.is_empty(), "{}", profile.id);
            assert!(profile.ui.primary_schema.is_some(), "{}", profile.id);
        }
    }

    #[test]
    fn an_unknown_field_is_rejected() {
        let document = haccp().replace("id = \"haccp\"\n", "id = \"haccp\"\nextra = true\n");
        assert!(matches!(
            validate_tampered(&document),
            Err(LoadError::Parse { .. })
        ));
    }

    #[test]
    fn a_capability_outside_the_enum_is_rejected() {
        let document = haccp().replace("\"attestation.seal\"", "\"haccp.seal\"");
        let errors = invalid_errors(&document);
        assert!(
            errors.contains(&ValidationError::UnknownCapability("haccp.seal".to_owned())),
            "{errors:?}"
        );
    }

    #[test]
    fn a_kind_code_outside_receipt_kind_is_rejected() {
        let document = haccp().replace("kind_code = 2", "kind_code = 99");
        let errors = invalid_errors(&document);
        assert!(
            errors.contains(&ValidationError::UnknownKindCode(99)),
            "{errors:?}"
        );
    }

    #[test]
    fn a_schema_id_that_is_not_declared_is_rejected() {
        // Only the references change; the [[payload_schemas]] declaration keeps
        // its id, so the document now points at a schema it does not define.
        let document = haccp()
            .replace(
                "primary_schema = \"haccp.temperature.v1\"",
                "primary_schema = \"haccp.missing.v1\"",
            )
            .replace(
                "schema_id = \"haccp.temperature.v1\"",
                "schema_id = \"haccp.missing.v1\"",
            );
        let errors = invalid_errors(&document);
        assert!(
            errors.contains(&ValidationError::UnknownSchemaId(
                "haccp.missing.v1".to_owned()
            )),
            "{errors:?}"
        );
    }

    #[test]
    fn a_non_generic_vocabulary_key_is_rejected() {
        // Quoted, so it stays one flat key of the vocabulary map.
        let document = haccp().replace(
            "receipt = \"Sanitary record\"",
            "\"haccp.temperature.label\" = \"Sanitary record\"",
        );
        let errors = invalid_errors(&document);
        assert!(
            errors.contains(&ValidationError::NonGenericVocabularyKey(
                "haccp.temperature.label".to_owned()
            )),
            "{errors:?}"
        );
    }

    #[test]
    fn a_widget_outside_the_registry_is_rejected() {
        let document = haccp().replace("\"history.table\"", "\"haccp.history\"");
        let errors = invalid_errors(&document);
        assert!(
            errors.contains(&ValidationError::UnknownWidget("haccp.history".to_owned())),
            "{errors:?}"
        );
    }

    #[test]
    fn a_nav_entry_for_a_disabled_capability_is_rejected() {
        // `audit.export` exists in the enum but the HACCP profile does not
        // enable it, so it cannot appear in the nav.
        let document = haccp().replace(
            "{ capability = \"bundle.export\", label_key = \"nav.export\" }",
            "{ capability = \"audit.export\", label_key = \"nav.export\" }",
        );
        let errors = invalid_errors(&document);
        assert!(
            errors.contains(&ValidationError::NavCapabilityNotEnabled(
                "audit.export".to_owned()
            )),
            "{errors:?}"
        );
    }

    #[test]
    fn a_home_widget_of_a_disabled_capability_is_rejected() {
        // Remove attestation.history from capabilities: history.table needs it.
        let document = haccp().replace("  \"attestation.history\",\n", "");
        let errors = invalid_errors(&document);
        assert!(
            errors.iter().any(|error| matches!(
                error,
                ValidationError::CapabilityNotEnabled { widget, .. } if widget == "history.table"
            )),
            "{errors:?}"
        );
        assert!(
            errors.contains(&ValidationError::NavCapabilityNotEnabled(
                "attestation.history".to_owned()
            )),
            "{errors:?}"
        );
    }

    #[test]
    fn the_shipped_profiles_only_reference_registry_widgets_and_enabled_capabilities() {
        use crate::profile::registry::WidgetRegistry;
        use crate::profile::schema::Capability;

        let registry = WidgetRegistry::embedded();
        let catalog = ProfileCatalog::load().expect("load");
        let mut referenced = 0;
        for profile in catalog.list() {
            for entry in &profile.ui.home {
                let widget = entry.widget();
                let capability = registry.capability(widget).unwrap_or_else(|| {
                    panic!("{}: widget {widget:?} is not in the registry", profile.id)
                });
                assert!(
                    Capability::ALL.contains(&capability),
                    "{widget}: {capability}"
                );
                assert!(
                    profile
                        .capabilities
                        .items
                        .iter()
                        .any(|item| item == capability.as_id()),
                    "{}: widget {widget:?} needs {capability}, which the profile does not enable",
                    profile.id
                );
                referenced += 1;
            }
        }
        assert!(referenced > 0, "no shipped profile referenced a widget");
    }

    #[test]
    fn an_enum_field_without_values_is_rejected() {
        let document = haccp().replace(
            "values = [\"storage\", \"cooking\", \"chilling\"]",
            "values = []",
        );
        let errors = invalid_errors(&document);
        assert!(
            errors.contains(&ValidationError::EnumFieldWithoutValues {
                schema: "haccp.temperature.v1".to_owned(),
                field: "stage".to_owned(),
            }),
            "{errors:?}"
        );
    }
}
