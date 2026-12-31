// SPDX-License-Identifier: Apache-2.0
//! Native ACP Hub catalog, local binary detection, presets, and `acp.json` persistence.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};

use crate::policy::Policy;
use crate::safe_resolver::{SafeFileError, SafeFileResolver};

/// Section in the ACP Hub UI (matches JetBrains ACP Hub).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentSection {
    /// Featured first-party/tier-1 ACP agents (Junie, Claude, Codex, Copilot).
    Featured,
    /// Installed / locally provisioned ACP agents.
    Installed,
    /// Available ACP Registry agents ready to install.
    Available,
}

/// Active interaction mode for an ACP agent.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentMode {
    /// Interactive ACP Chat protocol mode.
    #[default]
    Chat,
    /// Terminal / CLI ACP mode.
    Terminal,
}

/// Policy preset selectable via "Manage Presets...".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AcpPreset {
    /// Preset identifier.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Short description.
    pub description: String,
    /// Maximum tool calls per turn.
    pub max_tool_calls_per_turn: u32,
    /// Maximum execute calls per turn.
    pub max_execute_per_turn: u32,
}

/// Single ACP agent entry returned by the ACP Hub.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AcpAgentEntry {
    /// Unique agent identifier.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Version string (e.g. `v0.117.0`).
    pub version: String,
    /// Short description.
    pub description: String,
    /// Author or organization.
    pub author: String,
    /// External homepage / docs URL.
    pub homepage_url: String,
    /// Executable command name or path.
    pub command: String,
    /// Default CLI arguments to launch the agent in ACP mode.
    pub args: Vec<String>,
    /// Hub section (`featured`, `installed`, `available`).
    pub section: AgentSection,
    /// Whether the agent supports Terminal mode in addition to Chat.
    pub supports_terminal: bool,
    /// Whether the agent is installed (detected on PATH or provisioned in `acp.json`).
    pub installed: bool,
    /// Whether the agent is currently enabled in the Hub.
    pub enabled: bool,
    /// Active interaction mode (`chat` or `terminal`).
    pub active_mode: AgentMode,
    /// Whether the binary was detected locally on `PATH`.
    pub detected_on_path: bool,
}

/// Per-agent persisted override stored inside `acp.json`.
///
/// Unknown keys are an error: a misspelt `enabled` or `command` would otherwise be dropped
/// silently and the default used in its place.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AcpAgentConfigOverride {
    /// Whether the agent is enabled.
    #[serde(default)]
    pub enabled: bool,
    /// Whether the agent is marked installed/provisioned.
    #[serde(default)]
    pub installed: bool,
    /// Selected interaction mode.
    #[serde(default)]
    pub mode: AgentMode,
    /// Optional custom executable override.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// Optional custom arguments override.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub args: Option<Vec<String>>,
}

/// Persisted `acp.json` configuration file (`~/.nexus-zt/acp.json`).
///
/// Unknown keys are an error (see [`AcpAgentConfigOverride`]); `version` is what tells a
/// future layout apart from a typo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AcpConfigFile {
    /// Schema version.
    #[serde(default = "default_version")]
    pub version: u32,
    /// Active policy preset id.
    #[serde(default = "default_preset_id")]
    pub active_preset: String,
    /// Per-agent configuration overrides keyed by agent id.
    #[serde(default)]
    pub agents: BTreeMap<String, AcpAgentConfigOverride>,
}

fn default_version() -> u32 {
    1
}

fn default_preset_id() -> String {
    "workspace-dev".to_owned()
}

impl Default for AcpConfigFile {
    fn default() -> Self {
        let mut agents = BTreeMap::new();
        for id in ["junie", "claude", "codex", "github-copilot"] {
            agents.insert(
                id.to_owned(),
                AcpAgentConfigOverride {
                    enabled: true,
                    installed: true,
                    mode: AgentMode::Chat,
                    command: None,
                    args: None,
                },
            );
        }
        Self {
            version: 1,
            active_preset: default_preset_id(),
            agents,
        }
    }
}

/// Full ACP Hub state returned to the UI and MCP tools.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AcpHubState {
    /// Path to `acp.json`.
    pub acp_json_path: String,
    /// Active policy preset id.
    pub active_preset: String,
    /// Available presets.
    pub presets: Vec<AcpPreset>,
    /// Full list of agents across Featured, Installed, and Available.
    pub agents: Vec<AcpAgentEntry>,
    /// Why `acp.json` could not be used, when it exists but is unreadable or malformed. While
    /// this is set every agent shows as disabled: the file is never guessed at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub config_error: Option<String>,
}

/// Errors returned by ACP Hub operations.
#[derive(Debug, thiserror::Error)]
pub enum HubError {
    /// Agent id does not exist in the catalog.
    #[error("unknown ACP agent id: {0}")]
    UnknownAgent(String),
    /// Preset id does not exist.
    #[error("unknown ACP preset id: {0}")]
    UnknownPreset(String),
    /// Malformed or unsafe executable command path.
    #[error("invalid ACP agent command: {0}")]
    InvalidCommand(String),
    /// A configuration that was refused: bad shape, unsafe values, or an attempt to change
    /// what an agent launches through the API.
    #[error("invalid ACP configuration: {0}")]
    InvalidConfig(String),
    /// A hub file exists but cannot be read or parsed. It is left untouched.
    #[error("ACP file {path} cannot be used: {reason}")]
    Config {
        /// The file.
        path: String,
        /// What is wrong with it.
        reason: String,
    },
    /// File system error.
    #[error("ACP Hub I/O error: {0}")]
    Io(#[from] std::io::Error),
    /// JSON parse/serialization error.
    #[error("ACP Hub JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

impl HubError {
    /// `true` when the caller asked for something that cannot be done (an unknown agent or
    /// preset, an unsafe command, a refused configuration); `false` when the fault is on this
    /// side of the API (I/O, a damaged file).
    #[must_use]
    pub fn is_client_error(&self) -> bool {
        matches!(
            self,
            Self::UnknownAgent(_)
                | Self::UnknownPreset(_)
                | Self::InvalidCommand(_)
                | Self::InvalidConfig(_)
        )
    }
}

/// None of `NEXUS_ACP_STATE_DIR`, `USERPROFILE` and `HOME` is set to anything.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error(
    "cannot locate the ACP state directory: set NEXUS_ACP_STATE_DIR, or HOME / USERPROFILE \
     (all three are unset or empty)"
)]
pub struct StateDirUnknown;

/// Where the ACP state lives: `NEXUS_ACP_STATE_DIR`, else `.nexus-zt` in the home directory
/// (`USERPROFILE`, then `HOME`). A blank value counts as unset.
///
/// # Errors
///
/// Returns [`StateDirUnknown`] when there is nothing to build a path from. There is no fall
/// back to the working directory: the state holds the signing key, the receipt log and the
/// policy, and a repository checked out there must not be able to supply its own.
pub fn try_default_state_dir() -> Result<PathBuf, StateDirUnknown> {
    state_dir_from(
        std::env::var_os("NEXUS_ACP_STATE_DIR"),
        std::env::var_os("USERPROFILE"),
        std::env::var_os("HOME"),
    )
}

/// The part of [`try_default_state_dir`] that does not read the environment.
fn state_dir_from(
    explicit: Option<OsString>,
    userprofile: Option<OsString>,
    home: Option<OsString>,
) -> Result<PathBuf, StateDirUnknown> {
    let usable = |value: Option<OsString>| value.filter(|v| !v.to_string_lossy().trim().is_empty());
    if let Some(dir) = usable(explicit) {
        return Ok(PathBuf::from(dir));
    }
    let home = usable(userprofile)
        .or_else(|| usable(home))
        .ok_or(StateDirUnknown)?;
    Ok(PathBuf::from(home).join(".nexus-zt"))
}

/// Returns the default ACP state directory (see [`try_default_state_dir`]).
///
/// # Panics
///
/// Panics if the directory cannot be located. Entry points call
/// [`try_default_state_dir`] first and report the error; the gateway does so when it starts.
#[must_use]
pub fn default_state_dir() -> PathBuf {
    try_default_state_dir().unwrap_or_else(|err| panic!("{err}"))
}

/// The ACP receipt log: `NEXUS_ACP_RECEIPT_LOG` when it is set to something other than blank,
/// else `acp-receipts.jsonl` in `state_dir`.
///
/// The proxy that writes the log, the gateway that starts it and the admin endpoints that read
/// it all ask here, so that they cannot end up looking at different files.
#[must_use]
pub fn receipt_log_path(state_dir: &Path) -> PathBuf {
    receipt_log_from(std::env::var_os("NEXUS_ACP_RECEIPT_LOG"), state_dir)
}

/// The part of [`receipt_log_path`] that does not read the environment.
fn receipt_log_from(explicit: Option<OsString>, state_dir: &Path) -> PathBuf {
    match explicit {
        Some(path) if !path.to_string_lossy().trim().is_empty() => PathBuf::from(path),
        _ => state_dir.join("acp-receipts.jsonl"),
    }
}

/// Built-in policy presets.
#[must_use]
pub fn builtin_presets() -> Vec<AcpPreset> {
    vec![
        AcpPreset {
            id: "zero-trust-strict".to_owned(),
            name: "Zero-Trust Strict".to_owned(),
            description: "Read/search only in roots; all writes and execute commands require explicit approval.".to_owned(),
            max_tool_calls_per_turn: 16,
            max_execute_per_turn: 0,
        },
        AcpPreset {
            id: "workspace-dev".to_owned(),
            name: "Workspace Dev".to_owned(),
            description: "Auto-allow read/edit/move inside workspace roots; ask on execute and external paths.".to_owned(),
            max_tool_calls_per_turn: 32,
            max_execute_per_turn: 4,
        },
        AcpPreset {
            id: "sandbox-full".to_owned(),
            name: "Sandbox Full".to_owned(),
            description: "Expanded per-turn budgets for isolated sandbox or CI evaluation runs.".to_owned(),
            max_tool_calls_per_turn: 64,
            max_execute_per_turn: 16,
        },
    ]
}

struct CatalogDef {
    id: &'static str,
    name: &'static str,
    version: &'static str,
    description: &'static str,
    author: &'static str,
    homepage_url: &'static str,
    command: &'static str,
    args: &'static [&'static str],
    section: AgentSection,
    supports_terminal: bool,
}

const CATALOG: &[CatalogDef] = &[
    // --- Featured (4) ---
    CatalogDef {
        id: "junie",
        name: "Junie",
        version: "v4231.4.0",
        description: "AI Coding Agent by JetBrains",
        author: "JetBrains",
        homepage_url: "https://www.jetbrains.com/junie/",
        command: "junie",
        args: &["acp"],
        section: AgentSection::Featured,
        supports_terminal: true,
    },
    CatalogDef {
        id: "claude",
        name: "Claude",
        version: "v0.117.0",
        description: "ACP wrapper for Anthropic's Claude",
        author: "Anthropic / Zed",
        homepage_url: "https://github.com/zed-industries/claude-code-acp",
        command: "claude-code-acp",
        args: &[],
        section: AgentSection::Featured,
        supports_terminal: true,
    },
    CatalogDef {
        id: "codex",
        name: "Codex",
        version: "v2.13.0",
        description: "ACP adapter for OpenAI's coding assistant",
        author: "OpenAI / Zed",
        homepage_url: "https://github.com/zed-industries/codex-acp",
        command: "codex-acp",
        args: &[],
        section: AgentSection::Featured,
        supports_terminal: true,
    },
    CatalogDef {
        id: "github-copilot",
        name: "GitHub Copilot",
        version: "v1.579.0",
        description: "GitHub's AI pair programmer",
        author: "GitHub",
        homepage_url: "https://github.com/features/copilot",
        command: "copilot",
        args: &["--acp"],
        section: AgentSection::Featured,
        supports_terminal: true,
    },
    // --- Installed / Registry Catalog (18) ---
    CatalogDef {
        id: "opencode",
        name: "OpenCode",
        version: "v2.5.1",
        description: "The open source coding agent",
        author: "OpenCode",
        homepage_url: "https://opencode.ai",
        command: "opencode",
        args: &["acp"],
        section: AgentSection::Installed,
        supports_terminal: true,
    },
    CatalogDef {
        id: "agoragentic",
        name: "Agoragentic",
        version: "v1.3.0",
        description: "Agent marketplace with 174+ AI capabilities",
        author: "Agoragentic",
        homepage_url: "https://agoragentic.com",
        command: "agoragentic-acp",
        args: &[],
        section: AgentSection::Installed,
        supports_terminal: false,
    },
    CatalogDef {
        id: "codebuddy-code",
        name: "Codebuddy Code",
        version: "v2.190.0",
        description: "Tencent Cloud's official intelligent coding tool",
        author: "Tencent Cloud",
        homepage_url: "https://copilot.tencent.com",
        command: "codebuddy",
        args: &["--acp"],
        section: AgentSection::Installed,
        supports_terminal: false,
    },
    CatalogDef {
        id: "bob",
        name: "Bob",
        version: "v2.1.0",
        description: "IBM Bob is your AI-Powered Development Partner",
        author: "IBM",
        homepage_url: "https://ibm.com",
        command: "bob-acp",
        args: &[],
        section: AgentSection::Installed,
        supports_terminal: false,
    },
    CatalogDef {
        id: "deepagents",
        name: "DeepAgents",
        version: "v0.1.7",
        description: "Batteries-included AI coding and general purpose agent",
        author: "LangChain",
        homepage_url: "https://github.com/langchain-ai/deepagents",
        command: "deepagents",
        args: &["acp"],
        section: AgentSection::Installed,
        supports_terminal: false,
    },
    CatalogDef {
        id: "glm-agent",
        name: "GLM Agent",
        version: "v1.19.0",
        description: "ACP agent powered by Zhipu AI's GLM Coding Plan",
        author: "Zhipu AI",
        homepage_url: "https://z.ai",
        command: "glm-agent",
        args: &["acp"],
        section: AgentSection::Installed,
        supports_terminal: false,
    },
    CatalogDef {
        id: "cline",
        name: "Cline",
        version: "v3.0.76",
        description: "Autonomous coding agent CLI - capable of creating/editing files",
        author: "Cline",
        homepage_url: "https://cline.bot",
        command: "cline",
        args: &["--acp"],
        section: AgentSection::Installed,
        supports_terminal: false,
    },
    CatalogDef {
        id: "factory-droid",
        name: "Factory Droid",
        version: "v1.31.0",
        description: "Factory Droid - AI coding agent powered by Factory AI",
        author: "Factory AI",
        homepage_url: "https://factory.ai",
        command: "droid",
        args: &["acp"],
        section: AgentSection::Installed,
        supports_terminal: false,
    },
    CatalogDef {
        id: "google-antigravity",
        name: "Google Antigravity",
        version: "v1.5.2",
        description: "Google's AI coding agent",
        author: "Google",
        homepage_url: "https://antigravity.google",
        command: "agy",
        args: &["acp"],
        section: AgentSection::Installed,
        supports_terminal: false,
    },
    CatalogDef {
        id: "goose",
        name: "goose",
        version: "v1.62.0",
        description: "A local, extensible, open source AI agent that automates tasks",
        author: "Block",
        homepage_url: "https://block.github.io/goose",
        command: "goose",
        args: &["acp"],
        section: AgentSection::Installed,
        supports_terminal: false,
    },
    CatalogDef {
        id: "grok-build",
        name: "Grok Build",
        version: "v1.0.110",
        description: "xAI's coding agent and CLI",
        author: "xAI",
        homepage_url: "https://x.ai",
        command: "grok",
        args: &["acp"],
        section: AgentSection::Installed,
        supports_terminal: false,
    },
    CatalogDef {
        id: "kilo",
        name: "Kilo",
        version: "v7.8.32",
        description: "The open source coding agent",
        author: "Kilo Code",
        homepage_url: "https://kilo.ai",
        command: "kilo",
        args: &["acp"],
        section: AgentSection::Installed,
        supports_terminal: false,
    },
    CatalogDef {
        id: "kimi-code",
        name: "Kimi Code",
        version: "v2.10.0",
        description: "Moonshot AI's next-gen coding agent",
        author: "Moonshot AI",
        homepage_url: "https://kimi.ai",
        command: "kimi",
        args: &["acp"],
        section: AgentSection::Installed,
        supports_terminal: false,
    },
    CatalogDef {
        id: "minimax-code",
        name: "MiniMax Code",
        version: "v0.8.8",
        description: "MiniMax Code is an AI coding agent with Agent Client Protocol",
        author: "MiniMax",
        homepage_url: "https://minimax.io",
        command: "minimax-code",
        args: &["acp"],
        section: AgentSection::Installed,
        supports_terminal: false,
    },
    CatalogDef {
        id: "mistral-vibe",
        name: "Mistral Vibe",
        version: "v3.2.1",
        description: "Mistral's open-source coding assistant",
        author: "Mistral AI",
        homepage_url: "https://mistral.ai",
        command: "vibe",
        args: &["acp"],
        section: AgentSection::Installed,
        supports_terminal: false,
    },
    CatalogDef {
        id: "opencode-legacy",
        name: "OpenCode (legacy ID)",
        version: "v2.5.1",
        description: "Compatibility entry for existing opencode-v2 installations",
        author: "OpenCode",
        homepage_url: "https://opencode.ai",
        command: "opencode",
        args: &["acp"],
        section: AgentSection::Installed,
        supports_terminal: false,
    },
    CatalogDef {
        id: "pi-acp",
        name: "pi ACP",
        version: "v0.0.36",
        description: "ACP adapter for pi coding agent",
        author: "pi",
        homepage_url: "https://github.com/pi-acp",
        command: "pi-acp",
        args: &[],
        section: AgentSection::Installed,
        supports_terminal: false,
    },
    CatalogDef {
        id: "qwen-code",
        name: "Qwen Code",
        version: "v0.29.8",
        description: "Alibaba's Qwen coding assistant",
        author: "Alibaba",
        homepage_url: "https://qwenlm.github.io",
        command: "qwen",
        args: &["--acp"],
        section: AgentSection::Installed,
        supports_terminal: false,
    },
    // --- Available (22) ---
    CatalogDef {
        id: "amp",
        name: "Amp",
        version: "v0.13.0",
        description: "ACP wrapper for Amp - the frontier coding agent",
        author: "tao12345666333",
        homepage_url: "https://github.com/tao12345666333",
        command: "amp-acp",
        args: &[],
        section: AgentSection::Available,
        supports_terminal: false,
    },
    CatalogDef {
        id: "auggie-cli",
        name: "Auggie CLI",
        version: "v0.37.0",
        description: "Augment Code's powerful software agent",
        author: "Augment Code",
        homepage_url: "https://augmentcode.com",
        command: "auggie",
        args: &["--acp"],
        section: AgentSection::Available,
        supports_terminal: false,
    },
    CatalogDef {
        id: "autohand-code",
        name: "Autohand Code",
        version: "v0.9.14",
        description: "Autohand Code CLI with native ACP support",
        author: "Autohand AI",
        homepage_url: "https://github.com/autohandai/code-cli",
        command: "autohand",
        args: &["acp"],
        section: AgentSection::Available,
        supports_terminal: false,
    },
    CatalogDef {
        id: "cortex-code",
        name: "Cortex Code",
        version: "v1.0.73",
        description: "Snowflake's Cortex Code coding agent",
        author: "Snowflake",
        homepage_url: "https://docs.snowflake.com/en/user-guide/cortex-code",
        command: "cortex",
        args: &["acp"],
        section: AgentSection::Available,
        supports_terminal: false,
    },
    CatalogDef {
        id: "corust-agent",
        name: "Corust Agent",
        version: "v0.6.0",
        description: "Co-building with a seasoned Rust partner",
        author: "Corust AI",
        homepage_url: "https://corust.ai",
        command: "corust",
        args: &["acp"],
        section: AgentSection::Available,
        supports_terminal: false,
    },
    CatalogDef {
        id: "crow-cli",
        name: "crow-cli",
        version: "v0.1.52",
        description: "Minimal ACP Native Coding Agent",
        author: "Thomas Wood",
        homepage_url: "https://crow-ai.dev",
        command: "crow-cli",
        args: &["acp"],
        section: AgentSection::Available,
        supports_terminal: false,
    },
    CatalogDef {
        id: "cursor",
        name: "Cursor",
        version: "v2026.12.04",
        description: "Cursor's coding agent",
        author: "Cursor",
        homepage_url: "https://cursor.com/docs/cli/acp",
        command: "cursor-agent",
        args: &["acp"],
        section: AgentSection::Available,
        supports_terminal: false,
    },
    CatalogDef {
        id: "devin",
        name: "Devin",
        version: "v3000.17.16",
        description: "Devin CLI coding agent by Cognition",
        author: "Cognition",
        homepage_url: "https://docs.devin.ai/cli",
        command: "devin",
        args: &["acp"],
        section: AgentSection::Available,
        supports_terminal: false,
    },
    CatalogDef {
        id: "dimcode",
        name: "DimCode",
        version: "v0.5.38",
        description: "A coding agent that puts leading models at your command",
        author: "ArcShips",
        homepage_url: "https://dimagent.cn",
        command: "dimcode",
        args: &["acp"],
        section: AgentSection::Available,
        supports_terminal: false,
    },
    CatalogDef {
        id: "dirac",
        name: "Dirac",
        version: "v0.6.5",
        description: "Reduces API costs by more than 50%, produces better patches",
        author: "Dirac Delta Labs",
        homepage_url: "https://dirac.run",
        command: "dirac",
        args: &["acp"],
        section: AgentSection::Available,
        supports_terminal: false,
    },
    CatalogDef {
        id: "gitlab-duo",
        name: "GitLab Duo",
        version: "v10.9.0",
        description: "Use the GitLab Duo CLI as a coding agent in your editor",
        author: "GitLab",
        homepage_url: "https://docs.gitlab.com/user/gitlab_duo_cli/use/",
        command: "gitlab-duo",
        args: &["acp"],
        section: AgentSection::Available,
        supports_terminal: false,
    },
    CatalogDef {
        id: "harn",
        name: "Harn",
        version: "v0.10.204",
        description: "Harn runs .harn agent pipelines as a native ACP coding agent",
        author: "Burin Labs",
        homepage_url: "https://harnlang.com",
        command: "harn",
        args: &["acp"],
        section: AgentSection::Available,
        supports_terminal: false,
    },
    CatalogDef {
        id: "kimchi",
        name: "Kimchi",
        version: "v1.51.0",
        description: "Coding agent powered by multi-model orchestration",
        author: "Kimchi",
        homepage_url: "https://kimchi.dev",
        command: "kimchi",
        args: &["acp"],
        section: AgentSection::Available,
        supports_terminal: false,
    },
    CatalogDef {
        id: "kimi-cli-legacy",
        name: "Kimi CLI (Legacy)",
        version: "v1.52.0",
        description: "Archived by Moonshot AI. Use Kimi Code instead",
        author: "Moonshot AI",
        homepage_url: "https://moonshotai.github.io/kimi-cli",
        command: "kimi-cli",
        args: &["acp"],
        section: AgentSection::Available,
        supports_terminal: false,
    },
    CatalogDef {
        id: "kiro-cli",
        name: "Kiro CLI",
        version: "v3.10.1",
        description: "The Kiro coding agent",
        author: "Amazon",
        homepage_url: "https://kiro.dev/docs/cli/acp",
        command: "kiro-cli",
        args: &["acp"],
        section: AgentSection::Available,
        supports_terminal: false,
    },
    CatalogDef {
        id: "muse-code",
        name: "Muse Code",
        version: "v1.4.28",
        description: "Meta's coding agent, built for Muse Spark",
        author: "Meta",
        homepage_url: "https://dev.meta.ai/docs/muse-code",
        command: "muse-code",
        args: &["acp"],
        section: AgentSection::Available,
        supports_terminal: false,
    },
    CatalogDef {
        id: "nova",
        name: "Nova",
        version: "v1.1.70",
        description: "Nova by Compass AI - a fully-fledged software engineer",
        author: "Compass AI",
        homepage_url: "https://compassap.ai/portfolio/nova.html",
        command: "nova-acp",
        args: &[],
        section: AgentSection::Available,
        supports_terminal: false,
    },
    CatalogDef {
        id: "poolside",
        name: "Poolside",
        version: "v1.0.16",
        description: "Poolside's coding agent",
        author: "Poolside",
        homepage_url: "https://poolside.ai",
        command: "poolside",
        args: &["acp"],
        section: AgentSection::Available,
        supports_terminal: false,
    },
    CatalogDef {
        id: "qoder-cli",
        name: "Qoder CLI",
        version: "v1.1.109",
        description: "AI coding assistant with agentic capabilities",
        author: "Qoder AI",
        homepage_url: "https://qoder.com",
        command: "qoder",
        args: &["acp"],
        section: AgentSection::Available,
        supports_terminal: false,
    },
    CatalogDef {
        id: "sigit-code",
        name: "siGit Code",
        version: "v1.7.11",
        description: "Local-first coding agent. Runs entirely on your machine",
        author: "smbCloud",
        homepage_url: "https://github.com/getsigit/sigit",
        command: "sigit",
        args: &["acp"],
        section: AgentSection::Available,
        supports_terminal: false,
    },
    CatalogDef {
        id: "stakpak",
        name: "Stakpak",
        version: "v0.3.88",
        description: "Open-source DevOps agent in Rust with enterprise guardrails",
        author: "Stakpak Team",
        homepage_url: "https://stakpak.dev",
        command: "stakpak",
        args: &["acp"],
        section: AgentSection::Available,
        supports_terminal: false,
    },
    CatalogDef {
        id: "vt-code",
        name: "VT Code",
        version: "v0.96.14",
        description: "An open-source coding agent with LLM-native code tools",
        author: "vinhnx",
        homepage_url: "https://github.com/vinhnx/VTCode",
        command: "vtcode",
        args: &["acp"],
        section: AgentSection::Available,
        supports_terminal: false,
    },
];

/// Checks whether a binary exists on the current `PATH`.
#[must_use]
pub fn is_command_on_path(cmd: &str) -> bool {
    let Some(path_var) = std::env::var_os("PATH") else {
        return false;
    };
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(cmd);
        if candidate.is_file() {
            return true;
        }
        #[cfg(windows)]
        for ext in ["exe", "cmd", "bat"] {
            let with_ext = dir.join(format!("{cmd}.{ext}"));
            if with_ext.is_file() {
                return true;
            }
        }
    }
    false
}

/// Most bytes accepted in an executable path or a single argument.
const MAX_COMMAND_BYTES: usize = 1024;
/// Most arguments accepted for one agent.
const MAX_ARGS: usize = 32;

/// Serialises every read-modify-write of the hub's files inside this process. Without it two
/// admin calls at once each read the old file, and the second write undoes the first.
static HUB_FILES: Mutex<()> = Mutex::new(());

fn hub_files() -> MutexGuard<'static, ()> {
    HUB_FILES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Writes `contents` to `path` so that readers see either the old file or the new one, never
/// a torn mix: the data goes to a temporary file next to it, is flushed, and then replaces
/// the target in one step. The permissions of an existing target are kept. Symlinks are
/// rejected rather than followed (invariant H2).
fn write_atomically(path: &Path, contents: &[u8]) -> std::io::Result<()> {
    use std::io::Write;

    static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);
    // Symlinks are rejected rather than followed (invariant H2): we never trust
    // symlink targets, even if they point inside the root.
    let safe_path = {
        let parent = path.parent().unwrap_or(Path::new("."));
        let name = Path::new(path.file_name().unwrap_or_default());
        match SafeFileResolver::new(parent).and_then(|r| r.resolve(name)) {
            Ok(p) => p,
            Err(SafeFileError::SymlinkRejected(_)) => {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::Other,
                    "symlink rejected: path is a symbolic link",
                ));
            }
            // File doesn't exist yet (new write) or other non-symlink issue:
            // proceed with the original path; it's not a symlink so it's safe.
            Err(_) => path.to_path_buf(),
        }
    };
    let path = safe_path.as_path();
    let dir = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(dir)?;
    let mut name = path
        .file_name()
        .map_or_else(|| OsString::from("hub"), OsString::from);
    name.push(format!(
        ".{}.{}.tmp",
        std::process::id(),
        NEXT_TEMP.fetch_add(1, Ordering::Relaxed)
    ));
    let temp = dir.join(name);

    let result = (|| {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)?;
        file.write_all(contents)?;
        file.sync_all()?;
        drop(file);
        if let Ok(existing) = fs::metadata(path) {
            let _ = fs::set_permissions(&temp, existing.permissions());
        }
        fs::rename(&temp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

/// Reads `path`: `Ok(None)` when it does not exist, an error naming the file when it cannot
/// be read.
fn read_optional(path: &Path) -> Result<Option<String>, HubError> {
    match fs::read_to_string(path) {
        Ok(raw) => Ok(Some(raw)),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(HubError::Config {
            path: path.display().to_string(),
            reason: err.to_string(),
        }),
    }
}

/// An `acp.json` with nothing in it: every agent disabled.
fn blank_config() -> AcpConfigFile {
    AcpConfigFile {
        version: default_version(),
        active_preset: default_preset_id(),
        agents: BTreeMap::new(),
    }
}

/// Loads `acp.json` from `state_dir`. A missing file is a first run and yields the defaults.
///
/// # Errors
///
/// Returns [`HubError::Config`] if the file exists but cannot be read, cannot be parsed, has
/// keys this version does not know, or holds an executable or arguments that are unsafe. It is
/// never replaced by the defaults, which enable four agents: a damaged file is not a first run.
pub fn load_acp_config(state_dir: &Path) -> Result<AcpConfigFile, HubError> {
    let path = state_dir.join("acp.json");
    let damaged = |reason: String| HubError::Config {
        path: path.display().to_string(),
        reason,
    };
    let Some(raw) = read_optional(&path)? else {
        return Ok(AcpConfigFile::default());
    };
    let cfg: AcpConfigFile = serde_json::from_str(&raw).map_err(|err| damaged(err.to_string()))?;
    check_overrides(&cfg).map_err(damaged)?;
    Ok(cfg)
}

/// Checks that `raw` is a plausible single executable path and returns it trimmed. The error
/// says what is wrong.
///
/// Rejected: empty or over-long values, shell metacharacters, control characters (a NUL would
/// cut the path short in C APIs), and a leading `-`, which a program in front of the command
/// could take for an option.
fn check_command(raw: &str) -> Result<&str, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("empty command".to_owned());
    }
    if trimmed.len() > MAX_COMMAND_BYTES {
        return Err(format!("longer than {MAX_COMMAND_BYTES} bytes"));
    }
    if trimmed.contains(['&', '|', ';', '`', '$', '>', '<'])
        || trimmed.chars().any(char::is_control)
    {
        return Err(format!(
            "unsafe shell metacharacters or control characters in command: {trimmed:?}"
        ));
    }
    if trimmed.starts_with('-') {
        return Err(format!("a command must not start with '-': {trimmed:?}"));
    }
    Ok(trimmed)
}

/// Checks the launch arguments of one agent.
fn check_args(args: &[String]) -> Result<(), String> {
    if args.len() > MAX_ARGS {
        return Err(format!("more than {MAX_ARGS} arguments"));
    }
    for arg in args {
        if arg.len() > MAX_COMMAND_BYTES {
            return Err(format!(
                "an argument is longer than {MAX_COMMAND_BYTES} bytes"
            ));
        }
        if arg.chars().any(char::is_control) {
            return Err(format!("control characters in argument {arg:?}"));
        }
    }
    Ok(())
}

/// Finds an executable or arguments in `cfg` that are not safe to hand to a launcher, and says
/// which agent and what is wrong. Applied to every configuration that is loaded or saved.
fn check_overrides(cfg: &AcpConfigFile) -> Result<(), String> {
    for (id, entry) in &cfg.agents {
        if let Some(command) = &entry.command {
            check_command(command).map_err(|reason| format!("agent {id:?}: {reason}"))?;
        }
        if let Some(args) = &entry.args {
            check_args(args).map_err(|reason| format!("agent {id:?}: {reason}"))?;
        }
    }
    Ok(())
}

fn save_acp_config_unlocked(state_dir: &Path, cfg: &AcpConfigFile) -> Result<(), HubError> {
    check_overrides(cfg).map_err(HubError::InvalidConfig)?;
    write_atomically(
        &state_dir.join("acp.json"),
        serde_json::to_string_pretty(cfg)?.as_bytes(),
    )?;
    Ok(())
}

/// Persists `acp.json` into `state_dir`, atomically.
///
/// # Errors
///
/// Returns [`HubError::InvalidConfig`] if an executable or argument override is unsafe (see
/// [`normalize_windows_command`] for the rules), or another [`HubError`] if writing fails.
pub fn save_acp_config(state_dir: &Path, cfg: &AcpConfigFile) -> Result<(), HubError> {
    let _files = hub_files();
    save_acp_config_unlocked(state_dir, cfg)
}

/// Replaces `acp.json` on behalf of a remote caller (`PUT /admin/acp-hub/config`).
///
/// The configuration must name only known agents and a known preset, and it may keep or drop
/// an agent's `command` / `args` override but not add or change one: what the hub launches is
/// decided on the host, in the file, not by whoever holds the admin token.
///
/// # Errors
///
/// Returns [`HubError::UnknownAgent`], [`HubError::UnknownPreset`] or
/// [`HubError::InvalidConfig`] for a configuration that is refused, or another [`HubError`]
/// if saving fails.
pub fn replace_acp_config(state_dir: &Path, cfg: &AcpConfigFile) -> Result<AcpHubState, HubError> {
    if cfg.version != default_version() {
        return Err(HubError::InvalidConfig(format!(
            "unsupported version {} (expected {})",
            cfg.version,
            default_version()
        )));
    }
    if !builtin_presets().iter().any(|p| p.id == cfg.active_preset) {
        return Err(HubError::UnknownPreset(cfg.active_preset.clone()));
    }
    if let Some(id) = cfg
        .agents
        .keys()
        .find(|id| !CATALOG.iter().any(|c| c.id == id.as_str()))
    {
        return Err(HubError::UnknownAgent(id.clone()));
    }

    {
        let _files = hub_files();
        // A damaged file has no overrides worth protecting: replacing it is how it gets
        // repaired.
        let stored = load_acp_config(state_dir).unwrap_or_else(|_| blank_config());
        for (id, entry) in &cfg.agents {
            let before = stored.agents.get(id);
            let command_changed = entry.command.is_some()
                && entry.command.as_ref() != before.and_then(|b| b.command.as_ref());
            let args_changed =
                entry.args.is_some() && entry.args.as_ref() != before.and_then(|b| b.args.as_ref());
            if command_changed || args_changed {
                return Err(HubError::InvalidConfig(format!(
                    "agent {id:?}: the executable and its arguments cannot be changed through \
                     the API; edit {} on the host",
                    state_dir.join("acp.json").display()
                )));
            }
        }
        save_acp_config_unlocked(state_dir, cfg)?;
    }
    Ok(load_hub_state(state_dir))
}

/// Loads the full ACP Hub state using the default state directory.
#[must_use]
pub fn load_hub_state_default() -> AcpHubState {
    load_hub_state(&default_state_dir())
}

/// Builds the full ACP Hub state by merging the built-in catalog, `PATH`
/// detection, and `acp.json` overrides.
#[must_use]
pub fn load_hub_state(state_dir: &Path) -> AcpHubState {
    let (cfg, config_error) = match load_acp_config(state_dir) {
        Ok(cfg) => (cfg, None),
        // Do not guess what the file meant: nothing is enabled until it is fixed.
        Err(err) => (blank_config(), Some(err.to_string())),
    };
    let acp_json_path = state_dir.join("acp.json").to_string_lossy().into_owned();

    let agents = CATALOG
        .iter()
        .map(|def| {
            let ov = cfg.agents.get(def.id);
            let command = ov
                .and_then(|o| o.command.clone())
                .unwrap_or_else(|| def.command.to_owned());
            let args = ov
                .and_then(|o| o.args.clone())
                .unwrap_or_else(|| def.args.iter().map(|s| (*s).to_owned()).collect());
            let detected = is_command_on_path(&command);
            let installed = ov.is_some_and(|o| o.installed)
                || def.section != AgentSection::Available
                || detected;
            let section = if def.section == AgentSection::Featured {
                AgentSection::Featured
            } else if installed {
                AgentSection::Installed
            } else {
                AgentSection::Available
            };
            let enabled = ov.is_some_and(|o| o.enabled);
            let active_mode = ov.map_or(AgentMode::Chat, |o| o.mode);

            AcpAgentEntry {
                id: def.id.to_owned(),
                name: def.name.to_owned(),
                version: def.version.to_owned(),
                description: def.description.to_owned(),
                author: def.author.to_owned(),
                homepage_url: def.homepage_url.to_owned(),
                command,
                args,
                section,
                supports_terminal: def.supports_terminal,
                installed,
                enabled,
                active_mode,
                detected_on_path: detected,
            }
        })
        .collect();

    AcpHubState {
        acp_json_path,
        active_preset: cfg.active_preset,
        presets: builtin_presets(),
        agents,
        config_error,
    }
}

fn require_known_agent(agent_id: &str) -> Result<(), HubError> {
    if CATALOG.iter().any(|c| c.id == agent_id) {
        Ok(())
    } else {
        Err(HubError::UnknownAgent(agent_id.to_owned()))
    }
}

/// Loads `acp.json`, applies `change` and saves it, with no other change to the file in between.
fn update_config(
    state_dir: &Path,
    change: impl FnOnce(&mut AcpConfigFile),
) -> Result<AcpHubState, HubError> {
    {
        let _files = hub_files();
        let mut cfg = load_acp_config(state_dir)?;
        change(&mut cfg);
        save_acp_config_unlocked(state_dir, &cfg)?;
    }
    Ok(load_hub_state(state_dir))
}

/// Toggles an agent's `enabled` state in `acp.json`.
///
/// # Errors
///
/// Returns [`HubError::UnknownAgent`] if `agent_id` is not in the catalog,
/// [`HubError::Config`] if `acp.json` is damaged, or an I/O / JSON error if saving fails.
pub fn toggle_agent(
    state_dir: &Path,
    agent_id: &str,
    enabled: bool,
) -> Result<AcpHubState, HubError> {
    require_known_agent(agent_id)?;
    update_config(state_dir, |cfg| {
        let entry = cfg.agents.entry(agent_id.to_owned()).or_default();
        entry.enabled = enabled;
        if enabled {
            entry.installed = true;
        }
    })
}

/// Switches an agent's active mode (`chat` or `terminal`) in `acp.json`.
///
/// # Errors
///
/// Returns [`HubError::UnknownAgent`] if `agent_id` is not in the catalog, or
/// [`HubError::Config`] if `acp.json` is damaged.
pub fn set_agent_mode(
    state_dir: &Path,
    agent_id: &str,
    mode: AgentMode,
) -> Result<AcpHubState, HubError> {
    require_known_agent(agent_id)?;
    update_config(state_dir, |cfg| {
        cfg.agents.entry(agent_id.to_owned()).or_default().mode = mode;
    })
}

/// Marks an available ACP agent as installed and enabled in `acp.json`.
///
/// # Errors
///
/// Returns [`HubError::UnknownAgent`] if `agent_id` is not in the catalog, or
/// [`HubError::Config`] if `acp.json` is damaged.
pub fn install_agent(state_dir: &Path, agent_id: &str) -> Result<AcpHubState, HubError> {
    require_known_agent(agent_id)?;
    update_config(state_dir, |cfg| {
        let entry = cfg.agents.entry(agent_id.to_owned()).or_default();
        entry.installed = true;
        entry.enabled = true;
    })
}

/// Applies a policy preset by id and updates `acp.json` + `acp-policy.json`.
///
/// # Errors
///
/// Returns [`HubError::UnknownPreset`] if `preset_id` does not exist, or [`HubError::Config`]
/// if `acp.json` or `acp-policy.json` is damaged (neither file is touched then).
pub fn apply_preset(state_dir: &Path, preset_id: &str) -> Result<AcpHubState, HubError> {
    let presets = builtin_presets();
    let Some(preset) = presets.into_iter().find(|p| p.id == preset_id) else {
        return Err(HubError::UnknownPreset(preset_id.to_owned()));
    };

    {
        let _files = hub_files();
        let mut cfg = load_acp_config(state_dir)?;
        let policy_path = state_dir.join("acp-policy.json");
        let mut policy = match read_optional(&policy_path)? {
            None => Policy::default(),
            Some(raw) => serde_json::from_str::<Policy>(&raw).map_err(|err| HubError::Config {
                path: policy_path.display().to_string(),
                reason: err.to_string(),
            })?,
        };
        policy.max_tool_calls_per_turn = preset.max_tool_calls_per_turn;
        policy.max_execute_per_turn = preset.max_execute_per_turn;
        cfg.active_preset = preset.id;

        // The policy is what is enforced and the preset name only labels it, so the policy goes
        // first: if the second write fails the label is stale, it never promises more than the
        // policy delivers.
        write_atomically(
            &policy_path,
            serde_json::to_string_pretty(&policy)?.as_bytes(),
        )?;
        save_acp_config_unlocked(state_dir, &cfg)?;
    }
    Ok(load_hub_state(state_dir))
}

/// Official ACP Registry CDN URL.
pub const OFFICIAL_ACP_REGISTRY_URL: &str =
    "https://cdn.agentclientprotocol.com/registry/v1/latest/registry.json";

/// Resolves legacy ACP registry IDs to their canonical agent ID.
#[must_use]
pub fn resolve_legacy_alias(id: &str) -> &str {
    match id {
        "opencode-v2" => "opencode",
        "kimi-cli" => "kimi-code",
        other => other,
    }
}

/// Defensively validates and normalizes upstream Windows executable paths
/// (e.g., `./dist-packagecursor-agent.cmd` or `./bindevin.exe`) and rejects
/// shell metacharacters.
///
/// The checks (see `acp.json` validation in [`save_acp_config`]) are shared with the
/// executables stored in `acp.json`. The rewriting of `./dist-package…` and `./bin…` is
/// specific to upstream registry entries and is deliberately not applied to those, where it
/// would turn a legitimate `./binary` into `./bin/ary`.
///
/// # Errors
///
/// Returns [`HubError::InvalidCommand`] if the command is empty, too long, starts with `-`,
/// or contains unsafe shell or control characters.
pub fn normalize_windows_command(raw: &str) -> Result<String, HubError> {
    let trimmed = check_command(raw).map_err(HubError::InvalidCommand)?;
    if let Some(rest) = trimmed.strip_prefix("./dist-package") {
        if !rest.starts_with('/') && !rest.starts_with('\\') {
            return Ok(format!("./dist-package/{rest}"));
        }
    }
    if let Some(rest) = trimmed.strip_prefix("./bin") {
        if !rest.starts_with('/') && !rest.starts_with('\\') && !rest.is_empty() {
            return Ok(format!("./bin/{rest}"));
        }
    }
    Ok(trimmed.to_owned())
}

/// Cached CDN registry payload persisted at `~/.nexus-zt/registry-cache.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CachedRegistry {
    /// Unix timestamp (seconds) when the registry was fetched.
    pub fetched_at_secs: u64,
    /// Optional pinned Node environment metadata from `environments.node`.
    #[serde(default)]
    pub node_version: Option<String>,
    /// Agent version overrides discovered from the live CDN `registry.json`.
    #[serde(default)]
    pub agent_versions: BTreeMap<String, String>,
}

/// Parses a live CDN `registry.json` document and persists it into `registry-cache.json`.
///
/// # Errors
///
/// Returns [`HubError`] if JSON parsing or file writing fails.
pub fn sync_registry_from_json(
    state_dir: &Path,
    raw_json: &str,
    now_secs: u64,
) -> Result<CachedRegistry, HubError> {
    let parsed: serde_json::Value = serde_json::from_str(raw_json)?;
    let node_version = parsed["environments"]["node"]["version"]
        .as_str()
        .map(str::to_owned);

    let mut agent_versions = BTreeMap::new();
    if let Some(arr) = parsed["agents"].as_array() {
        for item in arr {
            if let (Some(id), Some(ver)) = (item["id"].as_str(), item["version"].as_str()) {
                let canonical_id = resolve_legacy_alias(id).to_owned();
                agent_versions.insert(canonical_id, ver.to_owned());
            }
        }
    }

    let cache = CachedRegistry {
        fetched_at_secs: now_secs,
        node_version,
        agent_versions,
    };
    write_atomically(
        &state_dir.join("registry-cache.json"),
        serde_json::to_string_pretty(&cache)?.as_bytes(),
    )?;
    Ok(cache)
}

#[cfg(test)]
mod state_dir_tests {
    use super::*;

    fn os(value: &str) -> Option<OsString> {
        Some(OsString::from(value))
    }

    #[test]
    fn an_explicit_directory_wins_and_is_used_as_it_is() {
        assert_eq!(
            state_dir_from(os("/srv/acp"), os("/home/a"), os("/home/b")),
            Ok(PathBuf::from("/srv/acp"))
        );
    }

    #[test]
    fn the_home_directory_gets_a_dot_nexus_zt_below_it() {
        assert_eq!(
            state_dir_from(None, os("C:\\Users\\me"), os("/home/me")),
            Ok(PathBuf::from("C:\\Users\\me").join(".nexus-zt")),
            "USERPROFILE comes before HOME"
        );
        assert_eq!(
            state_dir_from(None, None, os("/home/me")),
            Ok(PathBuf::from("/home/me/.nexus-zt"))
        );
    }

    #[test]
    fn blank_values_count_as_unset() {
        assert_eq!(
            state_dir_from(os("  "), os(""), os("/home/me")),
            Ok(PathBuf::from("/home/me/.nexus-zt")),
            "a blank explicit directory and a blank USERPROFILE are skipped"
        );
        assert_eq!(
            state_dir_from(os(""), os(" "), os("\t")),
            Err(StateDirUnknown)
        );
    }

    #[test]
    fn nothing_to_go_on_is_an_error_not_the_working_directory() {
        assert_eq!(state_dir_from(None, None, None), Err(StateDirUnknown));
        let message = StateDirUnknown.to_string();
        assert!(message.contains("NEXUS_ACP_STATE_DIR"), "{message}");
    }
}

#[cfg(test)]
mod receipt_log_tests {
    use super::*;

    #[allow(clippy::unnecessary_wraps)] // the call sites pass it where an `Option` is expected
    fn os(value: &str) -> Option<OsString> {
        Some(value.into())
    }

    #[test]
    fn the_log_lives_in_the_state_directory_unless_told_otherwise() {
        assert_eq!(
            receipt_log_from(None, Path::new("/srv/acp")),
            PathBuf::from("/srv/acp").join("acp-receipts.jsonl")
        );
    }

    #[test]
    fn an_explicit_path_wins_and_is_used_as_it_is() {
        assert_eq!(
            receipt_log_from(os("/var/log/receipts.jsonl"), Path::new("/srv/acp")),
            PathBuf::from("/var/log/receipts.jsonl")
        );
        assert_eq!(
            receipt_log_from(os("receipts.jsonl"), Path::new("/srv/acp")),
            PathBuf::from("receipts.jsonl"),
            "a relative path stays relative to the working directory, as the operator wrote it"
        );
    }

    #[test]
    fn a_blank_value_counts_as_unset() {
        for blank in ["", " ", "\t\n"] {
            assert_eq!(
                receipt_log_from(os(blank), Path::new("/srv/acp")),
                PathBuf::from("/srv/acp").join("acp-receipts.jsonl"),
                "{blank:?}"
            );
        }
    }

    /// The one test in this crate that touches `NEXUS_ACP_RECEIPT_LOG`, so nothing else can see
    /// the value while it is set (`std::env` serialises its own readers and writers).
    #[test]
    fn the_variable_is_read_under_the_documented_name() {
        const NAME: &str = "NEXUS_ACP_RECEIPT_LOG";
        let before = std::env::var_os(NAME);
        std::env::set_var(NAME, "/tmp/elsewhere.jsonl");
        let when_set = receipt_log_path(Path::new("/srv/acp"));
        std::env::remove_var(NAME);
        let when_unset = receipt_log_path(Path::new("/srv/acp"));
        if let Some(value) = before {
            std::env::set_var(NAME, value);
        }
        assert_eq!(when_set, PathBuf::from("/tmp/elsewhere.jsonl"));
        assert_eq!(
            when_unset,
            PathBuf::from("/srv/acp").join("acp-receipts.jsonl")
        );
    }
}
