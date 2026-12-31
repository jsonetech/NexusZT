// SPDX-License-Identifier: Apache-2.0
//! NVIDIA Trustworthy-AI **Skill Card** validator and draft-placeholder gate.

use serde::Serialize;
use thiserror::Error;

/// Required section keywords checked in a governance Skill Card.
pub const REQUIRED_SECTIONS: &[&str] = &[
    "description",
    "owner",
    "license",
    "requirements",
    "risks",
    "mitigations",
];

/// Draft placeholders that block release-mode approval when present.
pub const DRAFT_PLACEHOLDERS: &[&str] = &["[VERIFY]", "[SELECT]", "TODO:", "TBD"];

/// Structured validation result for a Skill Card document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SkillCardReport {
    pub valid: bool,
    pub missing_sections: Vec<String>,
    pub unresolved_placeholders: Vec<String>,
}

/// Errors produced by [`validate_skill_card`] in strict/release mode.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum SkillCardError {
    #[error("skill card missing required section(s): {0}")]
    MissingSections(String),
    #[error("skill card contains unresolved draft placeholder(s): {0}")]
    UnresolvedPlaceholders(String),
}

/// Inspect a Skill Card Markdown document and optionally enforce fail-closed
/// release approval (zero missing sections, zero draft placeholders).
pub fn validate_skill_card(
    markdown: &str,
    strict_release: bool,
) -> Result<SkillCardReport, SkillCardError> {
    let lower = markdown.to_ascii_lowercase();
    let missing_sections: Vec<String> = REQUIRED_SECTIONS
        .iter()
        .filter(|sec| !lower.contains(**sec))
        .map(|s| (*s).to_owned())
        .collect();
    let unresolved_placeholders: Vec<String> = DRAFT_PLACEHOLDERS
        .iter()
        .filter(|tok| markdown.contains(**tok))
        .map(|s| (*s).to_owned())
        .collect();

    let report = SkillCardReport {
        valid: missing_sections.is_empty() && unresolved_placeholders.is_empty(),
        missing_sections: missing_sections.clone(),
        unresolved_placeholders: unresolved_placeholders.clone(),
    };

    if strict_release {
        if !missing_sections.is_empty() {
            return Err(SkillCardError::MissingSections(missing_sections.join(", ")));
        }
        if !unresolved_placeholders.is_empty() {
            return Err(SkillCardError::UnresolvedPlaceholders(
                unresolved_placeholders.join(", "),
            ));
        }
    }

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_skill_card_passes_strict_gate() {
        let card = "# Skill Card\n## Description\nok\n## Owner\nNexusZT\n## License\nApache-2.0\n## Requirements\nRust\n## Risks\nLow\n## Mitigations\nStatic scan\n";
        let report = validate_skill_card(card, true).unwrap();
        assert!(report.valid);
    }

    #[test]
    fn draft_placeholder_and_missing_sections_fail_closed() {
        let draft = "# Skill Card\n## Description\n[VERIFY] pending\n## Owner\nTeam\n## License\nApache-2.0\n## Requirements\nNone\n## Risks\nNone\n## Mitigations\nNone\n";
        assert!(matches!(
            validate_skill_card(draft, true),
            Err(SkillCardError::UnresolvedPlaceholders(_))
        ));
        assert!(matches!(
            validate_skill_card("# Empty card", true),
            Err(SkillCardError::MissingSections(_))
        ));
    }
}
