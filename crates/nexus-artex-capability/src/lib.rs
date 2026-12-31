// SPDX-License-Identifier: Apache-2.0

//! NexusZT ARTEX capability layer.
//!
//! Capability ledger (held/required/closed) linked to ACP Capability nodes.
//!
//! # Design constraints (mirroring `nexus-acp` discipline)
//!
//! - `forbid(unsafe_code)` — no FFI, no unsafe blocks.
//! - Fail-closed: any capability store failure yields an error, never silent
//!   degradation.
//! - Held capabilities without proving references are unverified and cannot
//!   satisfy a goal.
//! - Clean-room concept-level design: no ARTEX Go source copied.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use nexus_artex_core::{CapabilityPayload, CapabilityStatus};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use tracing::{debug, instrument};
use uuid::Uuid;

// ===========================================================================
// Capability record
// ===========================================================================

/// A capability recorded in the capability ledger.
///
/// A capability is a power the actor has obtained over the target, not a
/// permission granted to this agent. Scope, constraints and the intercept gate
/// remain the agent's permission model.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapabilityRecord {
    pub id: Uuid,
    pub task_id: Uuid,
    pub payload: CapabilityPayload,
    pub created_at: u64,
    pub updated_at: u64,
}

impl CapabilityRecord {
    pub fn new(
        id: Uuid,
        task_id: Uuid,
        payload: CapabilityPayload,
    ) -> Self {
        let now = now_seconds();
        Self {
            id,
            task_id,
            payload,
            created_at: now,
            updated_at: now,
        }
    }

    /// Returns true if this capability can satisfy an open goal
    /// (held + verified + at least one proving reference).
    pub fn satisfies_goal(&self) -> bool {
        self.payload.satisfies_goal()
    }
}

// ===========================================================================
// Capability errors
// ===========================================================================

#[derive(Debug, Error)]
pub enum CapabilityError {
    #[error("not found: {0}")]
    NotFound(String),
    #[error("already exists: {0}")]
    AlreadyExists(String),
    #[error("store failure: {0}")]
    StoreFailure(String),
    #[error("invalid capability: {0}")]
    InvalidCapability(String),
}

pub type CapabilityResult<T> = Result<T, CapabilityError>;

// ===========================================================================
// Capability store
// ===========================================================================

/// Append-only capability store.
#[async_trait::async_trait]
pub trait CapabilityStore: Send + Sync {
    async fn create_capability(&self, capability: &CapabilityRecord) -> CapabilityResult<Uuid>;
    async fn get_capability(&self, id: Uuid) -> CapabilityResult<Option<CapabilityRecord>>;
    async fn list_capabilities_for_task(
        &self,
        task_id: Uuid,
    ) -> CapabilityResult<Vec<CapabilityRecord>>;
    async fn update_capability(&self, capability: &CapabilityRecord) -> CapabilityResult<()>;
    async fn list_capabilities_by_status(
        &self,
        task_id: Uuid,
        status: CapabilityStatus,
    ) -> CapabilityResult<Vec<CapabilityRecord>>;
}

/// In-memory capability store for tests/dev.
#[derive(Debug, Default)]
pub struct MemoryCapabilityStore {
    capabilities: Mutex<BTreeMap<Uuid, CapabilityRecord>>,
}

impl MemoryCapabilityStore {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait::async_trait]
impl CapabilityStore for MemoryCapabilityStore {
    async fn create_capability(&self, capability: &CapabilityRecord) -> CapabilityResult<Uuid> {
        let id = capability.id;
        self.capabilities.lock().unwrap().insert(id, capability.clone());
        Ok(id)
    }
    async fn get_capability(&self, id: Uuid) -> CapabilityResult<Option<CapabilityRecord>> {
        Ok(self.capabilities.lock().unwrap().get(&id).cloned())
    }
    async fn list_capabilities_for_task(
        &self,
        task_id: Uuid,
    ) -> CapabilityResult<Vec<CapabilityRecord>> {
        Ok(self
            .capabilities
            .lock()
            .unwrap()
            .values()
            .filter(|c| c.task_id == task_id)
            .cloned()
            .collect())
    }
    async fn update_capability(&self, capability: &CapabilityRecord) -> CapabilityResult<()> {
        self.capabilities.lock().unwrap().insert(capability.id, capability.clone());
        Ok(())
    }
    async fn list_capabilities_by_status(
        &self,
        task_id: Uuid,
        status: CapabilityStatus,
    ) -> CapabilityResult<Vec<CapabilityRecord>> {
        Ok(self
            .capabilities
            .lock()
            .unwrap()
            .values()
            .filter(|c| c.task_id == task_id && c.payload.status == status)
            .cloned()
            .collect())
    }
}

// ===========================================================================
// Capability manager
// ===========================================================================

/// Manages capabilities: create, update status, verify against proving refs.
///
/// Fail-closed: a held capability without proving references is unverified
/// and cannot satisfy a goal.
pub struct CapabilityManager {
    store: Arc<dyn CapabilityStore>,
}

impl CapabilityManager {
    pub fn new(store: Arc<dyn CapabilityStore>) -> Self {
        Self { store }
    }

    /// Create a new capability record.
    pub async fn create_capability(
        &self,
        task_id: Uuid,
        payload: CapabilityPayload,
    ) -> CapabilityResult<Uuid> {
        let capability = CapabilityRecord::new(Uuid::new_v4(), task_id, payload);
        self.store.create_capability(&capability).await
    }

    /// Get a capability by id.
    pub async fn get_capability(&self, id: Uuid) -> CapabilityResult<Option<CapabilityRecord>> {
        self.store.get_capability(id).await
    }

    /// List all capabilities for a task.
    pub async fn list_capabilities_for_task(
        &self,
        task_id: Uuid,
    ) -> CapabilityResult<Vec<CapabilityRecord>> {
        self.store.list_capabilities_for_task(task_id).await
    }

    /// List capabilities by status for a task.
    pub async fn list_capabilities_by_status(
        &self,
        task_id: Uuid,
        status: CapabilityStatus,
    ) -> CapabilityResult<Vec<CapabilityRecord>> {
        self.store.list_capabilities_by_status(task_id, status).await
    }

    /// Update the status of a capability.
    pub async fn update_status(
        &self,
        id: Uuid,
        status: CapabilityStatus,
        close_reason: Option<String>,
    ) -> CapabilityResult<()> {
        let mut capability = self.store.get_capability(id).await?.ok_or_else(|| {
            CapabilityError::NotFound(id.to_string())
        })?;
        capability.payload.status = status;
        if let Some(reason) = close_reason {
            capability.payload.close_reason = reason;
        }
        capability.updated_at = now_seconds();
        self.store.update_capability(&capability).await
    }

    /// Mark a capability as verified with proving references.
    pub async fn verify_capability(
        &self,
        id: Uuid,
        proving_ids: Vec<Uuid>,
        traffic_refs: Vec<String>,
        confidence: String,
    ) -> CapabilityResult<()> {
        let mut capability = self.store.get_capability(id).await?.ok_or_else(|| {
            CapabilityError::NotFound(id.to_string())
        })?;
        capability.payload.verified = true;
        capability.payload.proving_ids = proving_ids;
        capability.payload.traffic_refs = traffic_refs;
        capability.payload.confidence = confidence;
        capability.updated_at = now_seconds();
        self.store.update_capability(&capability).await
    }

    /// Returns true if the capability satisfies an open goal
    /// (held + verified + proving refs).
    pub async fn satisfies_goal(&self, id: Uuid) -> CapabilityResult<bool> {
        let capability = self.store.get_capability(id).await?.ok_or_else(|| {
            CapabilityError::NotFound(id.to_string())
        })?;
        Ok(capability.satisfies_goal())
    }

    /// Returns true if any capability for the task satisfies an open goal.
    pub async fn task_satisfies_goal(&self, task_id: Uuid) -> CapabilityResult<bool> {
        let capabilities = self.store.list_capabilities_for_task(task_id).await?;
        Ok(capabilities.iter().any(|c| c.satisfies_goal()))
    }

    /// Returns the number of capabilities for a task.
    pub async fn count_capabilities_for_task(&self, task_id: Uuid) -> CapabilityResult<usize> {
        Ok(self.store.list_capabilities_for_task(task_id).await?.len())
    }

    /// Returns the number of held capabilities for a task.
    pub async fn count_held_capabilities_for_task(
        &self,
        task_id: Uuid,
    ) -> CapabilityResult<usize> {
        Ok(self
            .store
            .list_capabilities_by_status(task_id, CapabilityStatus::Held)
            .await?
            .len())
    }
}

/// Current time in seconds since Unix epoch.
fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn create_and_get_capability() {
        let store: Arc<MemoryCapabilityStore> = Arc::new(MemoryCapabilityStore::new());
        let mgr = CapabilityManager::new(store.clone());

        let task_id = Uuid::new_v4();
        let payload = CapabilityPayload {
            status: CapabilityStatus::Held,
            holder: "alice".into(),
            verb: "read_enrolment".into(),
            object: "cert-123".into(),
            precondition: "".into(),
            evidence: "cert shown".into(),
            confidence: "high".into(),
            verified: true,
            close_reason: "".into(),
            proving_ids: vec![Uuid::new_v4()],
            traffic_refs: vec!["exchange-1".into()],
        };

        let id = mgr.create_capability(task_id, payload.clone()).await.unwrap();
        let cap = mgr.get_capability(id).await.unwrap().unwrap();
        assert_eq!(cap.payload.verb, "read_enrolment");
        assert!(cap.satisfies_goal());
    }

    #[tokio::test]
    async fn capability_without_proving_does_not_satisfy() {
        let store: Arc<MemoryCapabilityStore> = Arc::new(MemoryCapabilityStore::new());
        let mgr = CapabilityManager::new(store.clone());

        let task_id = Uuid::new_v4();
        let payload = CapabilityPayload {
            status: CapabilityStatus::Held,
            holder: "alice".into(),
            verb: "read_enrolment".into(),
            object: "cert-123".into(),
            precondition: "".into(),
            evidence: "".into(),
            confidence: "low".into(),
            verified: false,
            close_reason: "".into(),
            proving_ids: vec![],
            traffic_refs: vec![],
        };

        let id = mgr.create_capability(task_id, payload.clone()).await.unwrap();
        assert!(!mgr.satisfies_goal(id).await.unwrap());
    }

    #[tokio::test]
    async fn update_status_to_closed() {
        let store: Arc<MemoryCapabilityStore> = Arc::new(MemoryCapabilityStore::new());
        let mgr = CapabilityManager::new(store.clone());

        let task_id = Uuid::new_v4();
        let payload = CapabilityPayload {
            status: CapabilityStatus::Required,
            holder: "alice".into(),
            verb: "retire_cert".into(),
            object: "cert-456".into(),
            precondition: "".into(),
            evidence: "".into(),
            confidence: "".into(),
            verified: false,
            close_reason: "".into(),
            proving_ids: vec![],
            traffic_refs: vec![],
        };

        let id = mgr.create_capability(task_id, payload.clone()).await.unwrap();
        mgr.update_status(id, CapabilityStatus::Closed, Some("proven unreachable".into()))
            .await
            .unwrap();

        let cap = mgr.get_capability(id).await.unwrap().unwrap();
        assert_eq!(cap.payload.status, CapabilityStatus::Closed);
        assert_eq!(cap.payload.close_reason, "proven unreachable");
    }

    #[tokio::test]
    async fn list_by_status() {
        let store: Arc<MemoryCapabilityStore> = Arc::new(MemoryCapabilityStore::new());
        let mgr = CapabilityManager::new(store.clone());

        let task_id = Uuid::new_v4();
        let payload1 = CapabilityPayload {
            status: CapabilityStatus::Held,
            holder: "alice".into(),
            verb: "v1".into(),
            object: "o1".into(),
            precondition: "".into(),
            evidence: "".into(),
            confidence: "".into(),
            verified: false,
            close_reason: "".into(),
            proving_ids: vec![],
            traffic_refs: vec![],
        };
        let payload2 = CapabilityPayload {
            status: CapabilityStatus::Required,
            holder: "bob".into(),
            verb: "v2".into(),
            object: "o2".into(),
            precondition: "".into(),
            evidence: "".into(),
            confidence: "".into(),
            verified: false,
            close_reason: "".into(),
            proving_ids: vec![],
            traffic_refs: vec![],
        };

        mgr.create_capability(task_id, payload1).await.unwrap();
        mgr.create_capability(task_id, payload2).await.unwrap();

        let held = mgr
            .list_capabilities_by_status(task_id, CapabilityStatus::Held)
            .await
            .unwrap();
        assert_eq!(held.len(), 1);

        let required = mgr
            .list_capabilities_by_status(task_id, CapabilityStatus::Required)
            .await
            .unwrap();
        assert_eq!(required.len(), 1);
    }

    #[tokio::test]
    async fn task_satisfies_goal_with_held_verified() {
        let store: Arc<MemoryCapabilityStore> = Arc::new(MemoryCapabilityStore::new());
        let mgr = CapabilityManager::new(store.clone());

        let task_id = Uuid::new_v4();
        let payload = CapabilityPayload {
            status: CapabilityStatus::Held,
            holder: "alice".into(),
            verb: "v".into(),
            object: "o".into(),
            precondition: "".into(),
            evidence: "e".into(),
            confidence: "high".into(),
            verified: true,
            close_reason: "".into(),
            proving_ids: vec![Uuid::new_v4()],
            traffic_refs: vec!["t1".into()],
        };

        mgr.create_capability(task_id, payload).await.unwrap();
        assert!(mgr.task_satisfies_goal(task_id).await.unwrap());
    }

    #[tokio::test]
    async fn capability_not_found() {
        let store: Arc<MemoryCapabilityStore> = Arc::new(MemoryCapabilityStore::new());
        let mgr = CapabilityManager::new(store.clone());

        let cap = mgr.get_capability(Uuid::new_v4()).await.unwrap();
        assert!(cap.is_none());
    }
}
