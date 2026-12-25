//! Read-only MCP verifier server for NexusZT.
//!
//! Serves `nexus-acp` verification as MCP tools over stdio or Streamable HTTP.
//! Every tool is read-only: it takes JSON arguments, returns a structured JSON
//! verdict, and never touches keys, files, or network state.
//!
//! Run the binary with no arguments for stdio, or `--http [--bind ADDR]` for
//! Streamable HTTP at `/mcp` (see `README.md`).

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod verify;

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{ServerCapabilities, ServerConfig};
use rmcp::schemars;
use rmcp::transport::streamable_http_server::{
    session::local::LocalSessionManager, StreamableHttpServerConfig, StreamableHttpService,
};
use rmcp::{tool, tool_handler, tool_router, ErrorData, Json, ServerHandler, ServiceExt};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use verify::{
    AttestationVerdict, CheckpointVerdict, CorrelationCheckVerdict, CorrelationEventNode,
    ProofVerdict,
};

/// Read-only NexusZT verifier MCP server.
#[derive(Debug, Clone)]
pub struct NexusMcp {
    tool_router: ToolRouter<Self>,
}

impl NexusMcp {
    /// Builds the server with every verification tool routed.
    #[must_use]
    pub fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
        }
    }
}

impl Default for NexusMcp {
    fn default() -> Self {
        Self::new()
    }
}

/// Arguments of the `verify_attestation` tool.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VerifyAttestationRequest {
    /// Signed receipt envelope (`SignedReceipt` JSON), as an object or a JSON string.
    pub attestation: Value,
    /// When set, the receipt's `prevHash` must equal this value.
    #[serde(default)]
    pub expected_prev_hash: Option<String>,
}

/// Arguments of the `verify_inclusion` tool.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VerifyInclusionRequest {
    /// Hex SHA-256 of the leaf.
    pub leaf: String,
    /// Zero-based leaf index.
    pub sequence: u64,
    /// Leaf count of the tree at the checkpoint.
    pub tree_size: u64,
    /// RFC 9162 inclusion path as hex SHA-256 hashes.
    pub proof: Vec<String>,
    /// Hex SHA-256 checkpoint root.
    pub root: String,
}

/// Arguments of the `verify_consistency` tool.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VerifyConsistencyRequest {
    /// Leaf count of the older tree.
    pub old_size: u64,
    /// Hex SHA-256 root of the older tree.
    pub old_root: String,
    /// Leaf count of the newer tree.
    pub new_size: u64,
    /// Hex SHA-256 root of the newer tree.
    pub new_root: String,
    /// RFC 9162 consistency path as hex SHA-256 hashes.
    pub proof: Vec<String>,
}

/// Arguments of the `verify_checkpoint` tool.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VerifyCheckpointRequest {
    /// `CheckpointV2` JSON (`tree_size`, `root` as 32 bytes, `signatures`).
    pub checkpoint: Value,
    /// `VerifyPolicy` JSON (`version`, `trusted_algs`, `min_signatures`).
    pub policy: Value,
    /// How the host acts on the verdict.
    pub mode: VerifyModeArg,
}

/// Arguments of the `get_evidence_correlation_check` tool.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EvidenceCorrelationCheckRequest {
    /// Array of correlated protocol event nodes to check for DAG integrity.
    pub events: Vec<CorrelationEventNode>,
}

/// Mode requested by the `verify_checkpoint` tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum VerifyModeArg {
    /// Shadow canary: accept, and report what enforce would decide.
    Observe,
    /// Apply the decision.
    Enforce,
}

impl From<VerifyModeArg> for nexus_acp::verify_policy::VerifyMode {
    fn from(mode: VerifyModeArg) -> Self {
        match mode {
            VerifyModeArg::Observe => Self::Observe,
            VerifyModeArg::Enforce => Self::Enforce,
        }
    }
}

fn invalid_params(message: String) -> ErrorData {
    ErrorData::invalid_params(message, None)
}

fn decode_proof(proof: &[String]) -> Result<Vec<[u8; 32]>, ErrorData> {
    proof
        .iter()
        .enumerate()
        .map(|(index, hash)| {
            verify::decode_hash32(&format!("proof[{index}]"), hash).map_err(invalid_params)
        })
        .collect()
}

#[tool_router]
impl NexusMcp {
    /// Verifies a signed ACP receipt exactly like `nexus_acp::verify_receipt_strict`.
    #[tool(
        name = "verify_attestation",
        description = "Verify a signed NexusZT ACP receipt (SignedReceipt JSON) with strict canonical checks; optional expectedPrevHash checks the chain link. Returns valid, code, error, kid and payloadSha256. Read-only."
    )]
    pub fn verify_attestation(
        &self,
        Parameters(request): Parameters<VerifyAttestationRequest>,
    ) -> Json<AttestationVerdict> {
        Json(verify::verify_attestation(
            &request.attestation,
            request.expected_prev_hash.as_deref(),
        ))
    }

    /// Verifies an RFC 9162 Merkle inclusion proof.
    #[tool(
        name = "verify_inclusion",
        description = "Verify an RFC 9162 Merkle inclusion proof: leaf (hex SHA-256), sequence, treeSize, proof (hex hashes) and root (hex). Returns {valid}. Read-only."
    )]
    pub fn verify_inclusion(
        &self,
        Parameters(request): Parameters<VerifyInclusionRequest>,
    ) -> Result<Json<ProofVerdict>, ErrorData> {
        let leaf = verify::decode_hash32("leaf", &request.leaf).map_err(invalid_params)?;
        let root = verify::decode_hash32("root", &request.root).map_err(invalid_params)?;
        let proof = decode_proof(&request.proof)?;
        Ok(Json(verify::verify_inclusion_proof(
            &leaf,
            request.sequence,
            request.tree_size,
            &proof,
            &root,
        )))
    }

    /// Verifies an RFC 9162 Merkle consistency proof.
    #[tool(
        name = "verify_consistency",
        description = "Verify an RFC 9162 Merkle consistency proof: oldSize/oldRoot, newSize/newRoot and proof (hex hashes). Returns {valid}. Read-only."
    )]
    pub fn verify_consistency(
        &self,
        Parameters(request): Parameters<VerifyConsistencyRequest>,
    ) -> Result<Json<ProofVerdict>, ErrorData> {
        let old_root =
            verify::decode_hash32("oldRoot", &request.old_root).map_err(invalid_params)?;
        let new_root =
            verify::decode_hash32("newRoot", &request.new_root).map_err(invalid_params)?;
        let proof = decode_proof(&request.proof)?;
        Ok(Json(verify::verify_consistency_proof(
            request.old_size,
            &old_root,
            request.new_size,
            &new_root,
            &proof,
        )))
    }

    /// Verifies a CheckpointV2 under a crypto-agility policy.
    #[tool(
        name = "verify_checkpoint",
        description = "Verify a CheckpointV2 JSON under a VerifyPolicy JSON in observe or enforce mode. Returns the decision, the ruleId and, in observe mode, the shadow verdict enforce would have produced. Read-only."
    )]
    pub fn verify_checkpoint(
        &self,
        Parameters(request): Parameters<VerifyCheckpointRequest>,
    ) -> Result<Json<CheckpointVerdict>, ErrorData> {
        verify::verify_checkpoint(&request.checkpoint, &request.policy, request.mode.into())
            .map(Json)
            .map_err(invalid_params)
    }
    /// Checks causal DAG integrity across correlated MCP/A2A/AG-UI event nodes.
    #[tool(
        name = "get_evidence_correlation_check",
        description = "Check causal DAG integrity across correlated protocol event nodes (receiptId, correlationId, parentEventId): detects duplicates, mixed correlations, dangling parents, and cycles. Read-only."
    )]
    pub fn get_evidence_correlation_check(
        &self,
        Parameters(request): Parameters<EvidenceCorrelationCheckRequest>,
    ) -> Json<CorrelationCheckVerdict> {
        Json(verify::check_evidence_correlation(&request.events))
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for NexusMcp {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build()).with_instructions(
            "Read-only NexusZT verification tools: signed ACP receipts, Merkle inclusion and consistency proofs, and crypto-agility checkpoints. No tool writes data or reads secrets.",
        )
    }
}

/// Serves the verifier over stdio until the peer disconnects.
///
/// # Errors
///
/// Returns an error when the service cannot start or its task fails.
pub async fn serve_stdio() -> Result<(), Box<dyn std::error::Error>> {
    let service = NexusMcp::new().serve(rmcp::transport::stdio()).await?;
    service.waiting().await?;
    Ok(())
}

/// Builds the Streamable HTTP transport service (mount it at `/mcp`).
#[must_use]
pub fn streamable_http_service() -> StreamableHttpService<NexusMcp, LocalSessionManager> {
    StreamableHttpService::new(
        || Ok(NexusMcp::new()),
        LocalSessionManager::default().into(),
        StreamableHttpServerConfig::default(),
    )
}
