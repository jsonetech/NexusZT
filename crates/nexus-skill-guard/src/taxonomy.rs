// SPDX-License-Identifier: Apache-2.0
//! Threat taxonomy tags aligned with OWASP Agentic AI (2025/2026),
//! OWASP Top 10 for LLM Applications (2025), and MITRE ATLAS.

use serde::{Deserialize, Serialize};

/// OWASP Top 10 for Agentic Applications (`ASI01–ASI10`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OwaspAgentic {
    #[serde(rename = "ASI01")]
    Asi01GoalHijack,
    #[serde(rename = "ASI02")]
    Asi02ToolMisuse,
    #[serde(rename = "ASI03")]
    Asi03IdentityPrivilegeAbuse,
    #[serde(rename = "ASI04")]
    Asi04SupplyChain,
    #[serde(rename = "ASI05")]
    Asi05UnexpectedCodeExecution,
    #[serde(rename = "ASI06")]
    Asi06MemoryContextPoisoning,
    #[serde(rename = "ASI07")]
    Asi07InsecureInterAgentComm,
    #[serde(rename = "ASI08")]
    Asi08CascadingFailures,
    #[serde(rename = "ASI09")]
    Asi09HumanAgentTrustExploitation,
    #[serde(rename = "ASI10")]
    Asi10RogueAgents,
}

/// OWASP Top 10 for LLM Applications 2025 (`LLM01–LLM10`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OwaspLlm {
    #[serde(rename = "LLM01:2025")]
    Llm01PromptInjection,
    #[serde(rename = "LLM02:2025")]
    Llm02SensitiveInfoDisclosure,
    #[serde(rename = "LLM03:2025")]
    Llm03SupplyChain,
    #[serde(rename = "LLM04:2025")]
    Llm04DataModelPoisoning,
    #[serde(rename = "LLM05:2025")]
    Llm05ImproperOutputHandling,
    #[serde(rename = "LLM06:2025")]
    Llm06ExcessiveAgency,
    #[serde(rename = "LLM07:2025")]
    Llm07SystemPromptLeakage,
    #[serde(rename = "LLM08:2025")]
    Llm08VectorEmbeddingWeaknesses,
    #[serde(rename = "LLM09:2025")]
    Llm09Misinformation,
    #[serde(rename = "LLM10:2025")]
    Llm10UnboundedConsumption,
}

/// Key MITRE ATLAS technique identifiers referenced by scanner rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AtlasTechnique {
    #[serde(rename = "AML.T0051")]
    PromptInjection,
    #[serde(rename = "AML.T0020")]
    TrainingDataPoisoning,
    #[serde(rename = "AML.T0024")]
    ExfiltrationViaMlInference,
    #[serde(rename = "AML.T0044")]
    FullMlModelAccess,
}
