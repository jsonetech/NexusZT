// SPDX-License-Identifier: Apache-2.0

//! NexusZT ARTEX graph layer.
//!
//! Exploration DAG, asset graphs (AD/cloud/code), digest compaction
//! (lossless folding of cold intents/facts), and Merkle-log anchoring.
//!
//! # Design constraints (mirroring `nexus-acp` discipline)
//!
//! - `forbid(unsafe_code)` — no FFI, no unsafe blocks.
//! - Fail-closed: any graph/anchor failure yields an error, never silent
//!   degradation.
//! - Digest compaction is lossless: member ids are preserved so original
//!   nodes can be restored.
//! - Anchor trait decouples the graph from the concrete Merkle log
//!   implementation; higher layers wire `nexus-acp` Anchor SPI.
//! - Clean-room concept-level design: no ARTEX Go source copied.

#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, RwLock};

use nexus_artex_core::{EdgeRel, FactSubtype, NodeKind};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;
use tracing::{debug, instrument};
use uuid::Uuid;

// ===========================================================================
// Anchor port (implemented by nexus-acp / higher layers)
// ===========================================================================

/// Anchor port: anchors a graph root hash into an external tamper-evident
/// log (e.g. nexus-acp Merkle log). Implementations live in higher layers.
///
/// Fail-closed: any anchor failure yields `GraphError::AnchorFailure`.
///
/// The method returns a boxed future so the trait is `dyn`-compatible and can
/// be stored as `&(dyn GraphAnchor + Send + Sync)`.
pub trait GraphAnchor: Send + Sync {
    fn anchor<'a>(
        &'a self,
        boundary_id: &'a str,
        hash: &'a [u8],
    ) -> Pin<Box<dyn Future<Output = GraphResult<String>> + Send + 'a>>;

    fn verify<'a>(
        &'a self,
        anchor_ref: &'a str,
    ) -> Pin<Box<dyn Future<Output = GraphResult<bool>> + Send + 'a>>;
}

/// No-op anchor for tests.
pub struct NoopAnchor;

/// Merkle-log-backed [`GraphAnchor`] adapter delegating to [`nexus_acp::spi::Anchor`].
pub struct SpiGraphAnchor {
    anchor: std::sync::Arc<dyn nexus_acp::spi::Anchor>,
    state: std::sync::Mutex<SpiGraphAnchorState>,
}

#[derive(Default)]
struct SpiGraphAnchorState {
    leaves: Vec<[u8; 32]>,
    receipts: BTreeMap<String, nexus_acp::spi::AnchorReceipt>,
}

impl SpiGraphAnchor {
    /// Wrap an ACP [`Anchor`](nexus_acp::spi::Anchor) SPI implementation.
    pub fn new(anchor: std::sync::Arc<dyn nexus_acp::spi::Anchor>) -> Self {
        Self {
            anchor,
            state: std::sync::Mutex::new(SpiGraphAnchorState::default()),
        }
    }

    /// Number of anchored graph roots recorded by this adapter.
    pub fn tree_size(&self) -> u64 {
        self.state.lock().unwrap().leaves.len() as u64
    }
}

impl GraphAnchor for SpiGraphAnchor {
    fn anchor<'a>(
        &'a self,
        boundary_id: &'a str,
        hash: &'a [u8],
    ) -> Pin<Box<dyn Future<Output = GraphResult<String>> + Send + 'a>> {
        let boundary_id = boundary_id.to_owned();
        let hash = hash.to_vec();
        Box::pin(async move {
            if boundary_id.trim().is_empty() {
                return Err(GraphError::AnchorFailure(
                    "boundary_id must be non-empty".into(),
                ));
            }
            let mut leaf_input = Vec::with_capacity(boundary_id.len() + 1 + hash.len());
            leaf_input.extend_from_slice(boundary_id.as_bytes());
            leaf_input.push(0x00);
            leaf_input.extend_from_slice(&hash);
            let leaf = nexus_acp::merkle::leaf_hash_bytes(&leaf_input);

            let (checkpoint, next_leaves) = {
                let state = self.state.lock().unwrap();
                let mut leaves = state.leaves.clone();
                leaves.push(leaf);
                let root = nexus_acp::merkle::merkle_root(&leaves);
                (
                    nexus_acp::spi::Checkpoint {
                        tree_size: leaves.len() as u64,
                        root,
                    },
                    leaves,
                )
            };

            let receipt = self
                .anchor
                .publish(&checkpoint)
                .map_err(|e| GraphError::AnchorFailure(e.to_string()))?;
            let anchor_ref = format!(
                "merkle:{}:{}:{}",
                checkpoint.tree_size,
                nexus_acp::receipt::encode_hex(&checkpoint.root),
                boundary_id
            );
            let mut state = self.state.lock().unwrap();
            state.leaves = next_leaves;
            state.receipts.insert(anchor_ref.clone(), receipt);
            Ok(anchor_ref)
        })
    }

    fn verify<'a>(
        &'a self,
        anchor_ref: &'a str,
    ) -> Pin<Box<dyn Future<Output = GraphResult<bool>> + Send + 'a>> {
        let anchor_ref = anchor_ref.to_owned();
        Box::pin(async move {
            let state = self.state.lock().unwrap();
            Ok(state.receipts.contains_key(&anchor_ref))
        })
    }
}

impl GraphAnchor for NoopAnchor {
    fn anchor<'a>(
        &'a self,
        _boundary_id: &'a str,
        _hash: &'a [u8],
    ) -> Pin<Box<dyn Future<Output = GraphResult<String>> + Send + 'a>> {
        Box::pin(async move { Ok("noop-anchor".into()) })
    }

    fn verify<'a>(
        &'a self,
        _anchor_ref: &'a str,
    ) -> Pin<Box<dyn Future<Output = GraphResult<bool>> + Send + 'a>> {
        Box::pin(async move { Ok(true) })
    }
}

// ===========================================================================
// Graph errors
// ===========================================================================

#[derive(Debug, Error)]
pub enum GraphError {
    #[error("node not found: {0}")]
    NodeNotFound(Uuid),
    #[error("edge not found: {0}")]
    EdgeNotFound(Uuid),
    #[error("duplicate node: {0}")]
    DuplicateNode(Uuid),
    #[error("duplicate edge: {0}")]
    DuplicateEdge(Uuid),
    #[error("cycle detected: adding {0} -> {1} would create a cycle")]
    CycleDetected(Uuid, Uuid),
    #[error("anchor failure: {0}")]
    AnchorFailure(String),
    #[error("graph failure: {0}")]
    GraphFailure(String),
}

pub type GraphResult<T> = Result<T, GraphError>;

// ===========================================================================
// Digest node
// ===========================================================================

/// A digest node: a lossless fold of multiple cold intents/facts into one.
/// Member ids are preserved so original nodes can be restored.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DigestNode {
    pub id: Uuid,
    pub member_ids: Vec<Uuid>,
    pub cover_hash: String,
    pub created_at: u64,
}

impl DigestNode {
    pub fn new(id: Uuid, member_ids: Vec<Uuid>, cover_hash: String, created_at: u64) -> Self {
        Self {
            id,
            member_ids,
            cover_hash,
            created_at,
        }
    }
}

// ===========================================================================
// Exploration graph
// ===========================================================================

/// The exploration DAG: nodes (goal/intent/fact/finding/hint/digest) and
/// edges (spawns/derived_from/yields/proves/covers).
///
/// All operations are fail-closed: invalid combinations yield errors.
#[derive(Debug, Default)]
pub struct ExplorationGraph {
    nodes: RwLock<BTreeMap<Uuid, nexus_artex_core::ExplorationNode>>,
    edges: RwLock<BTreeMap<Uuid, nexus_artex_core::ExplorationEdge>>,
    /// Adjacency: source -> set of target ids.
    out_edges: RwLock<HashMap<Uuid, HashSet<Uuid>>>,
    /// Reverse adjacency: target -> set of source ids.
    in_edges: RwLock<HashMap<Uuid, HashSet<Uuid>>>,
    /// Digest nodes created by compaction.
    digests: RwLock<BTreeMap<Uuid, DigestNode>>,
}

impl ExplorationGraph {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a node to the graph. Fail-closed: duplicate node id is an error.
    pub fn add_node(&self, node: nexus_artex_core::ExplorationNode) -> GraphResult<Uuid> {
        let id = node.id;
        {
            let mut nodes = self.nodes.write().unwrap();
            if nodes.contains_key(&id) {
                return Err(GraphError::DuplicateNode(id));
            }
            nodes.insert(id, node);
        }
        debug!(node_id = ?id, "exploration graph node added");
        Ok(id)
    }

    /// Get a node by id.
    pub fn get_node(&self, id: Uuid) -> GraphResult<nexus_artex_core::ExplorationNode> {
        self.nodes
            .read()
            .unwrap()
            .get(&id)
            .cloned()
            .ok_or_else(|| GraphError::NodeNotFound(id))
    }

    /// Add an edge to the graph. Fail-closed: duplicate edge id or cycle is an error.
    pub fn add_edge(&self, edge: nexus_artex_core::ExplorationEdge) -> GraphResult<Uuid> {
        let id = edge.id;
        let source = edge.source_id;
        let target = edge.target_id;

        {
            let mut edges = self.edges.write().unwrap();
            if edges.contains_key(&id) {
                return Err(GraphError::DuplicateEdge(id));
            }

            // Cycle detection: adding source -> target would create a cycle
            // if target can already reach source.
            if self.would_create_cycle(source, target)? {
                return Err(GraphError::CycleDetected(source, target));
            }

            edges.insert(id, edge);
        }

        {
            let mut out = self.out_edges.write().unwrap();
            out.entry(source).or_default().insert(target);
        }
        {
            let mut inn = self.in_edges.write().unwrap();
            inn.entry(target).or_default().insert(source);
        }

        debug!(
            edge_id = ?id,
            source = ?source,
            target = ?target,
            "exploration graph edge added"
        );
        Ok(id)
    }

    /// Get an edge by id.
    pub fn get_edge(&self, id: Uuid) -> GraphResult<nexus_artex_core::ExplorationEdge> {
        self.edges
            .read()
            .unwrap()
            .get(&id)
            .cloned()
            .ok_or_else(|| GraphError::EdgeNotFound(id))
    }

    /// Get direct successors of a node (targets of outgoing edges).
    pub fn successors(&self, node_id: Uuid) -> GraphResult<Vec<Uuid>> {
        self.nodes.read().unwrap().get(&node_id).ok_or_else(|| {
            GraphError::NodeNotFound(node_id)
        })?;
        Ok(self
            .out_edges
            .read()
            .unwrap()
            .get(&node_id)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .collect())
    }

    /// Get direct predecessors of a node (sources of incoming edges).
    pub fn predecessors(&self, node_id: Uuid) -> GraphResult<Vec<Uuid>> {
        self.nodes.read().unwrap().get(&node_id).ok_or_else(|| {
            GraphError::NodeNotFound(node_id)
        })?;
        Ok(self
            .in_edges
            .read()
            .unwrap()
            .get(&node_id)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .collect())
    }

    /// Frontier: nodes with no outgoing edges (leaf intents/facts ready for
    /// worker pickup or digest folding).
    pub fn frontier(&self) -> Vec<nexus_artex_core::ExplorationNode> {
        let out = self.out_edges.read().unwrap();
        let nodes = self.nodes.read().unwrap();
        nodes
            .iter()
            .filter(|(id, _)| out.get(id).map_or(true, |t| t.is_empty()))
            .map(|(_, n)| n.clone())
            .collect()
    }

    /// Number of nodes.
    pub fn node_count(&self) -> usize {
        self.nodes.read().unwrap().len()
    }

    /// Number of edges.
    pub fn edge_count(&self) -> usize {
        self.edges.read().unwrap().len()
    }

    /// Check whether adding source -> target would create a cycle.
    fn would_create_cycle(&self, source: Uuid, target: Uuid) -> GraphResult<bool> {
        // BFS from target following outgoing edges; if we reach source, cycle.
        if source == target {
            return Ok(true);
        }
        let mut visited = HashSet::new();
        let mut stack = vec![target];
        while let Some(current) = stack.pop() {
            if current == source {
                return Ok(true);
            }
            if visited.insert(current) {
                if let Some(targets) = self.out_edges.read().unwrap().get(&current) {
                    stack.extend(targets.iter().copied());
                }
            }
        }
        Ok(false)
    }

    /// Create a digest node folding `members` into one. Lossless: members are
    /// preserved in `member_ids`. Edges from members are repointed to the
    /// digest (covers relationship).
    pub async fn compact(
        &self,
        scope: &str,
        members: Vec<Uuid>,
        payload_hashes: &[String],
    ) -> GraphResult<DigestNode> {
        if members.is_empty() {
            return Err(GraphError::GraphFailure("empty members for compaction".into()));
        }

        // Verify all members exist.
        let nodes = self.nodes.read().unwrap();
        for m in &members {
            if !nodes.contains_key(m) {
                return Err(GraphError::NodeNotFound(*m));
            }
        }

        let id = Uuid::new_v4();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| GraphError::GraphFailure(format!("time: {e}")))?
            .as_secs();

        // Compute cover hash from member payload hashes.
        let cover_hash = compute_cover_hash(payload_hashes);

        let digest = DigestNode::new(id, members.clone(), cover_hash, now);
        self.digests.write().unwrap().insert(id, digest.clone());

        // Repoint edges: members' outgoing edges now point to the digest
        // (covers relationship). Members become "covered" by the digest.
        {
            let mut edges = self.edges.write().unwrap();
            let mut out_edges = self.out_edges.write().unwrap();
            let mut in_edges = self.in_edges.write().unwrap();

            for m in &members {
                // Remove edges from member to others.
                if let Some(targets) = out_edges.remove(m) {
                    for t in &targets {
                        if let Some(sources) = in_edges.get_mut(t) {
                            sources.remove(m);
                        }
                    }
                }
                // Remove edges to member from others.
                if let Some(sources) = in_edges.remove(m) {
                    for s in &sources {
                        if let Some(targets) = out_edges.get_mut(s) {
                            targets.remove(m);
                        }
                    }
                }
                // Add edge digest -> member (covers).
                let cover_edge_id = Uuid::new_v4();
                let cover_edge = nexus_artex_core::ExplorationEdge::new(
                    cover_edge_id,
                    EdgeRel::Covers,
                    id,
                    *m,
                );
                edges.insert(cover_edge_id, cover_edge);
                out_edges.entry(id).or_default().insert(*m);
                in_edges.entry(*m).or_default().insert(id);
            }
        }

        debug!(
            scope,
            digest_id = ?id,
            member_count = members.len(),
            "exploration graph compaction created digest"
        );

        Ok(digest)
    }

    /// Get all digest nodes.
    pub fn digests(&self) -> Vec<DigestNode> {
        self.digests.read().unwrap().values().cloned().collect()
    }

    /// Anchor the graph root hash into the external Merkle log.
    pub async fn anchor_root(
        &self,
        anchor: &(dyn GraphAnchor + Send + Sync),
        boundary_id: &str,
    ) -> GraphResult<String> {
        let root_hash = self.compute_root_hash();
        let anchor_ref = anchor.anchor(boundary_id, &root_hash).await?;
        debug!(boundary_id, anchor_ref, "exploration graph root anchored");
        Ok(anchor_ref)
    }

    /// Compute the root hash of the entire graph (hash of all node hashes +
    /// edge hashes, sorted by id for determinism).
    pub fn compute_root_hash(&self) -> Vec<u8> {
        let mut hasher = Sha256::new();

        let nodes = self.nodes.read().unwrap();
        let edges = self.edges.read().unwrap();

        // Hash nodes sorted by id.
        let mut node_ids: Vec<Uuid> = nodes.keys().copied().collect();
        node_ids.sort();
        for id in node_ids {
            hasher.update(id.as_bytes());
            if let Some(n) = nodes.get(&id) {
                hasher.update(serde_json::to_string(&n.kind).unwrap_or_default().as_bytes());
            }
        }

        // Hash edges sorted by id.
        let mut edge_ids: Vec<Uuid> = edges.keys().copied().collect();
        edge_ids.sort();
        for id in edge_ids {
            hasher.update(id.as_bytes());
            if let Some(e) = edges.get(&id) {
                hasher.update(serde_json::to_string(&e.rel).unwrap_or_default().as_bytes());
            }
        }

        hasher.finalize().to_vec()
    }
}

/// Compute a cover hash from member payload hashes (concatenated, SHA-256).
fn compute_cover_hash(payload_hashes: &[String]) -> String {
    let mut hasher = Sha256::new();
    for h in payload_hashes {
        hasher.update(h.as_bytes());
    }
    const CHARS: &[u8; 16] = b"0123456789abcdef";
    let result = hasher.finalize();
    let mut out = String::with_capacity(result.len() * 2);
    for &b in &result {
        out.push(CHARS[(b >> 4) as usize] as char);
        out.push(CHARS[(b & 0x0f) as usize] as char);
    }
    out
}

// ===========================================================================
// Asset graph (AD/cloud/code control graph)
// ===========================================================================

/// A node in an asset graph (e.g. AD user/group, cloud resource, code module).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetNode {
    pub id: Uuid,
    pub kind: String, // e.g. "ad_user", "ad_group", "cloud_instance", "code_module"
    pub name: String,
    pub attributes: serde_json::Value,
}

/// An edge in an asset graph (control relationship).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetEdge {
    pub id: Uuid,
    pub rel: String, // e.g. "member_of", "controls", "delegates", "trusts"
    pub source_id: Uuid,
    pub target_id: Uuid,
}

/// Asset graph: who controls what (AD control graph, cloud resource graph).
#[derive(Debug, Default)]
pub struct AssetGraph {
    nodes: RwLock<BTreeMap<Uuid, AssetNode>>,
    edges: RwLock<BTreeMap<Uuid, AssetEdge>>,
}

impl AssetGraph {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_node(&self, node: AssetNode) -> GraphResult<Uuid> {
        let id = node.id;
        {
            let mut nodes = self.nodes.write().unwrap();
            if nodes.contains_key(&id) {
                return Err(GraphError::DuplicateNode(id));
            }
            nodes.insert(id, node);
        }
        debug!(asset_id = ?id, "asset graph node added");
        Ok(id)
    }

    pub fn add_edge(&self, edge: AssetEdge) -> GraphResult<Uuid> {
        let id = edge.id;
        {
            let mut edges = self.edges.write().unwrap();
            if edges.contains_key(&id) {
                return Err(GraphError::DuplicateEdge(id));
            }
            edges.insert(id, edge);
        }
        Ok(id)
    }

    pub fn get_node(&self, id: Uuid) -> GraphResult<AssetNode> {
        self.nodes
            .read()
            .unwrap()
            .get(&id)
            .cloned()
            .ok_or_else(|| GraphError::NodeNotFound(id))
    }

    pub fn find_control_path(
        &self,
        source: Uuid,
        target: Uuid,
    ) -> GraphResult<Vec<Uuid>> {
        // BFS from source following outgoing edges to find target.
        if source == target {
            return Ok(vec![source]);
        }
        let mut visited = HashSet::new();
        let mut parent: HashMap<Uuid, Uuid> = HashMap::new();
        let mut queue: VecDeque<Uuid> = VecDeque::new();
        queue.push_back(source);
        visited.insert(source);

        while let Some(current) = queue.pop_front() {
            if current == target {
                // Reconstruct path.
                let mut path = vec![current];
                let mut node = current;
                while let Some(p) = parent.get(&node) {
                    path.push(*p);
                    node = *p;
                }
                path.reverse();
                return Ok(path);
            }
            let edges = self.edges.read().unwrap();
            for (_, e) in edges.iter() {
                if e.source_id == current && !visited.contains(&e.target_id) {
                    visited.insert(e.target_id);
                    parent.insert(e.target_id, current);
                    queue.push_back(e.target_id);
                }
            }
        }

        Err(GraphError::GraphFailure(format!(
            "no control path from {source} to {target}"
        )))
    }

    pub fn node_count(&self) -> usize {
        self.nodes.read().unwrap().len()
    }

    pub fn edge_count(&self) -> usize {
        self.edges.read().unwrap().len()
    }
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_artex_core::ExplorationNode;

    #[tokio::test]
    async fn add_node_and_get() {
        let graph = ExplorationGraph::new();
        let node = ExplorationNode::new(
            Uuid::new_v4(),
            NodeKind::Goal,
            "active".into(),
            serde_json::json!({"text": "test goal"}),
        );
        let id = graph.add_node(node).unwrap();
        let got = graph.get_node(id).unwrap();
        assert_eq!(got.kind, NodeKind::Goal);
    }

    #[tokio::test]
    async fn duplicate_node_errors() {
        let graph = ExplorationGraph::new();
        let id = Uuid::new_v4();
        let node = ExplorationNode::new(id, NodeKind::Fact, "active".into(), serde_json::json!({}));
        graph.add_node(node).unwrap();
        let node2 = ExplorationNode::new(id, NodeKind::Intent, "active".into(), serde_json::json!({}));
        let err = graph.add_node(node2).unwrap_err();
        assert!(matches!(err, GraphError::DuplicateNode(_)));
    }

    #[tokio::test]
    async fn add_edge_and_traverse() {
        let graph = ExplorationGraph::new();
        let n1 = Uuid::new_v4();
        let n2 = Uuid::new_v4();
        graph
            .add_node(ExplorationNode::new(n1, NodeKind::Intent, "active".into(), serde_json::json!({})))
            .unwrap();
        graph
            .add_node(ExplorationNode::new(n2, NodeKind::Fact, "active".into(), serde_json::json!({})))
            .unwrap();
        graph
            .add_edge(nexus_artex_core::ExplorationEdge::new(
                Uuid::new_v4(),
                EdgeRel::Spawns,
                n1,
                n2,
            ))
            .unwrap();

        let succ = graph.successors(n1).unwrap();
        assert_eq!(succ, vec![n2]);
        let pred = graph.predecessors(n2).unwrap();
        assert_eq!(pred, vec![n1]);
    }

    #[tokio::test]
    async fn cycle_detection() {
        let graph = ExplorationGraph::new();
        let n1 = Uuid::new_v4();
        let n2 = Uuid::new_v4();
        graph
            .add_node(ExplorationNode::new(n1, NodeKind::Intent, "active".into(), serde_json::json!({})))
            .unwrap();
        graph
            .add_node(ExplorationNode::new(n2, NodeKind::Fact, "active".into(), serde_json::json!({})))
            .unwrap();
        graph
            .add_edge(nexus_artex_core::ExplorationEdge::new(
                Uuid::new_v4(),
                EdgeRel::Spawns,
                n1,
                n2,
            ))
            .unwrap();
        // Adding n2 -> n1 would create a cycle.
        let err = graph
            .add_edge(nexus_artex_core::ExplorationEdge::new(
                Uuid::new_v4(),
                EdgeRel::DerivedFrom,
                n2,
                n1,
            ))
            .unwrap_err();
        assert!(matches!(err, GraphError::CycleDetected(_, _)));
    }

    #[tokio::test]
    async fn frontier() {
        let graph = ExplorationGraph::new();
        let n1 = Uuid::new_v4();
        let n2 = Uuid::new_v4();
        graph
            .add_node(ExplorationNode::new(n1, NodeKind::Intent, "active".into(), serde_json::json!({})))
            .unwrap();
        graph
            .add_node(ExplorationNode::new(n2, NodeKind::Fact, "active".into(), serde_json::json!({})))
            .unwrap();
        graph
            .add_edge(nexus_artex_core::ExplorationEdge::new(
                Uuid::new_v4(),
                EdgeRel::Spawns,
                n1,
                n2,
            ))
            .unwrap();
        let frontier = graph.frontier();
        assert_eq!(frontier.len(), 1);
        assert_eq!(frontier[0].id, n2);
    }

    #[tokio::test]
    async fn compaction_creates_digest() {
        let graph = ExplorationGraph::new();
        let n1 = Uuid::new_v4();
        let n2 = Uuid::new_v4();
        graph
            .add_node(ExplorationNode::new(n1, NodeKind::Fact, "active".into(), serde_json::json!({})))
            .unwrap();
        graph
            .add_node(ExplorationNode::new(n2, NodeKind::Fact, "active".into(), serde_json::json!({})))
            .unwrap();
        let hashes = vec!["hash1".to_string(), "hash2".to_string()];
        let digest = graph
            .compact("scope1", vec![n1, n2], &hashes)
            .await
            .unwrap();
        assert_eq!(digest.member_ids, vec![n1, n2]);
        assert!(!digest.cover_hash.is_empty());
        let digests = graph.digests();
        assert_eq!(digests.len(), 1);
    }

    #[tokio::test]
    async fn anchor_root_returns_ref() {
        let graph = ExplorationGraph::new();
        let anchor = NoopAnchor;
        let ref_ = graph.anchor_root(&anchor, "boundary-1").await.unwrap();
        assert!(!ref_.is_empty());
    }

    #[tokio::test]
    async fn spi_graph_anchor_anchors_and_verifies_merkle_root() {
        struct MemAnchor;
        impl nexus_acp::spi::Anchor for MemAnchor {
            fn publish(
                &self,
                cp: &nexus_acp::spi::Checkpoint,
            ) -> Result<nexus_acp::spi::AnchorReceipt, nexus_acp::spi::AnchorError> {
                Ok(nexus_acp::spi::AnchorReceipt {
                    checkpoint: cp.clone(),
                    token: vec![0x42],
                })
            }
        }

        let mut graph = ExplorationGraph::new();
        graph
            .add_node(ExplorationNode::new(
                Uuid::new_v4(),
                NodeKind::Goal,
                "active".into(),
                serde_json::json!({}),
            ))
            .unwrap();
        let spi = SpiGraphAnchor::new(std::sync::Arc::new(MemAnchor));
        let anchor_ref = graph.anchor_root(&spi, "task-1").await.unwrap();
        assert!(anchor_ref.starts_with("merkle:1:"));
        assert_eq!(spi.tree_size(), 1);
        assert!(spi.verify(&anchor_ref).await.unwrap());
        assert!(!spi.verify("merkle:99:missing").await.unwrap());
    }

    #[tokio::test]
    async fn asset_graph_control_path() {
        let graph = AssetGraph::new();
        let u1 = Uuid::new_v4();
        let g1 = Uuid::new_v4();
        graph.add_node(AssetNode {
            id: u1,
            kind: "ad_user".into(),
            name: "alice".into(),
            attributes: serde_json::json!({}),
        }).unwrap();
        graph.add_node(AssetNode {
            id: g1,
            kind: "ad_group".into(),
            name: "admins".into(),
            attributes: serde_json::json!({}),
        }).unwrap();
        graph.add_edge(AssetEdge {
            id: Uuid::new_v4(),
            rel: "member_of".into(),
            source_id: u1,
            target_id: g1,
        }).unwrap();
        let path = graph.find_control_path(u1, g1).unwrap();
        assert_eq!(path, vec![u1, g1]);
    }

    #[test]
    fn root_hash_deterministic() {
        let graph1 = ExplorationGraph::new();
        let graph2 = ExplorationGraph::new();
        let h1 = graph1.compute_root_hash();
        let h2 = graph2.compute_root_hash();
        assert_eq!(h1, h2);
    }

    #[test]
    fn root_hash_changes_with_node() {
        let mut graph1 = ExplorationGraph::new();
        let graph2 = ExplorationGraph::new();
        let id = Uuid::new_v4();
        graph1.add_node(ExplorationNode::new(id, NodeKind::Goal, "active".into(), serde_json::json!({}))).unwrap();
        let h1 = graph1.compute_root_hash();
        let h2 = graph2.compute_root_hash();
        assert_ne!(h1, h2);
    }
}
