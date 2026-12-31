// SPDX-License-Identifier: Apache-2.0
//! Strict `agentskills.io` `SKILL.md` YAML frontmatter parser and validator.

use std::collections::BTreeMap;

use serde::Serialize;
use thiserror::Error;

/// Maximum allowed length of `name` per `agentskills.io`.
pub const MAX_NAME_LEN: usize = 64;

/// Maximum allowed length of `description` per `agentskills.io`.
pub const MAX_DESCRIPTION_LEN: usize = 1024;

/// Validated `SKILL.md` frontmatter fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SkillFrontmatter {
    pub name: String,
    pub description: String,
    pub license: Option<String>,
    pub compatibility: Option<String>,
    pub allowed_tools: Vec<String>,
    pub metadata: BTreeMap<String, String>,
}

/// Errors produced by [`parse_frontmatter`].
#[derive(Debug, Error, PartialEq, Eq)]
pub enum FrontmatterError {
    #[error("missing opening YAML frontmatter delimiter '---'")]
    MissingOpeningDelimiter,
    #[error("missing closing YAML frontmatter delimiter '---'")]
    MissingClosingDelimiter,
    #[error("missing required field `{0}`")]
    MissingField(&'static str),
    #[error("invalid skill name `{0}`: must be 1..=64 lowercase [a-z0-9-] chars, no leading/trailing '-'")]
    InvalidName(String),
    #[error("invalid description: must be non-empty and <= {MAX_DESCRIPTION_LEN} characters")]
    InvalidDescription,
}

fn unquote(raw: &str) -> String {
    let s = raw.trim();
    if s.len() >= 2
        && ((s.starts_with('"') && s.ends_with('"')) || (s.starts_with('\'') && s.ends_with('\'')))
    {
        s[1..s.len() - 1].to_owned()
    } else {
        s.to_owned()
    }
}

fn valid_skill_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MAX_NAME_LEN
        && !name.starts_with('-')
        && !name.ends_with('-')
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Parse and validate `agentskills.io` YAML frontmatter from a `SKILL.md` string.
pub fn parse_frontmatter(markdown: &str) -> Result<SkillFrontmatter, FrontmatterError> {
    let normalized = markdown.replace("\r\n", "\n");
    let rest = normalized
        .strip_prefix("---\n")
        .ok_or(FrontmatterError::MissingOpeningDelimiter)?;
    let end = rest
        .find("\n---")
        .ok_or(FrontmatterError::MissingClosingDelimiter)?;
    let block = &rest[..end];

    let mut name: Option<String> = None;
    let mut description: Option<String> = None;
    let mut license: Option<String> = None;
    let mut compatibility: Option<String> = None;
    let mut allowed_tools = Vec::new();
    let mut metadata = BTreeMap::new();

    for line in block.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((k, v)) = trimmed.split_once(':') else {
            continue;
        };
        let key = k.trim();
        let val = unquote(v);
        match key {
            "name" => name = Some(val),
            "description" => description = Some(val),
            "license" => license = Some(val),
            "compatibility" => compatibility = Some(val),
            "allowed-tools" => {
                allowed_tools = val
                    .trim_matches(|c| c == '[' || c == ']')
                    .split([',', ' '])
                    .map(|s| s.trim().trim_matches('"').trim_matches('\''))
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
                    .collect();
            }
            other => {
                metadata.insert(other.to_owned(), val);
            }
        }
    }

    let name = name.ok_or(FrontmatterError::MissingField("name"))?;
    if !valid_skill_name(&name) {
        return Err(FrontmatterError::InvalidName(name));
    }
    let description = description.ok_or(FrontmatterError::MissingField("description"))?;
    if description.trim().is_empty() || description.len() > MAX_DESCRIPTION_LEN {
        return Err(FrontmatterError::InvalidDescription);
    }

    Ok(SkillFrontmatter {
        name,
        description,
        license,
        compatibility,
        allowed_tools,
        metadata,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_agentskills_frontmatter() {
        let md = "---\nname: d2-c2sp-verify\ndescription: Verify D2/C2SP checkpoints offline.\nlicense: Apache-2.0\nallowed-tools: [Read, Grep]\n---\n# Body\n";
        let fm = parse_frontmatter(md).unwrap();
        assert_eq!(fm.name, "d2-c2sp-verify");
        assert_eq!(fm.license.as_deref(), Some("Apache-2.0"));
        assert_eq!(fm.allowed_tools, vec!["Read", "Grep"]);
    }

    #[test]
    fn rejects_invalid_names_and_missing_fields() {
        assert_eq!(
            parse_frontmatter("no frontmatter").unwrap_err(),
            FrontmatterError::MissingOpeningDelimiter
        );
        assert!(matches!(
            parse_frontmatter("---\nname: Bad_Name\ndescription: ok\n---\n"),
            Err(FrontmatterError::InvalidName(_))
        ));
        assert!(matches!(
            parse_frontmatter("---\nname: -bad\ndescription: ok\n---\n"),
            Err(FrontmatterError::InvalidName(_))
        ));
        assert_eq!(
            parse_frontmatter("---\nname: ok\n---\n").unwrap_err(),
            FrontmatterError::MissingField("description")
        );
    }
}
