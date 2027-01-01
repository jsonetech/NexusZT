// SPDX-License-Identifier: Apache-2.0
//! Clean-room agent skill governance crate for NexusZT.
//!
//! Implements the deterministic Tier-1 governance pipeline aligned with:
//! - `agentskills.io` `SKILL.md` frontmatter specification
//! - NVIDIA Trustworthy-AI Governance **Skill Cards**
//! - **SkillSpector**-inspired static security scanning (Aho-Corasick, zero LLM/Python)
//! - **OWASP Top 10 for Agentic AI (`ASI01–ASI10`)**, **OWASP LLM 2025 (`LLM01–LLM10`)**,
//!   and **MITRE ATLAS** threat mappings
//! - **OpenSSF Model Signing (OMS)** detached signature verification SPI seam

#![forbid(unsafe_code)]

pub mod frontmatter;
pub mod scanner;
pub mod signing;
pub mod skill_card;
pub mod taxonomy;

pub use frontmatter::{parse_frontmatter, FrontmatterError, SkillFrontmatter};
pub use scanner::{ScanFinding, ScanReport, ScanSeverity, ScanVerdict, SkillScanner};
pub use signing::{
    hash_directory_deterministic, SkillDigestError, SkillSignatureError, SkillSignatureVerifier,
    X509OmsVerifier,
};
pub use skill_card::{validate_skill_card, SkillCardError, SkillCardReport};
pub use taxonomy::{AtlasTechnique, OwaspAgentic, OwaspLlm};
