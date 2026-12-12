//! Self-hosted durable backend backed by `agentscope-durable` and SQLite.
//!
//! The v5 roadmap pseudo-code calls `DurableRuntime::acquire_lease`,
//! `lease.fencing_token()`, and `runtime.commit(token, &result)`. None of those
//! exist on the real `agentscope-durable` 0.3.0 `DurableRuntime`, which is a
//! harness-neutral turn state machine rather than a step executor. The real
//! lease/fencing ledger is the dyn-compatible [`ExecutionStore`] trait
//! (`admit -> begin(lease) -> renew -> finish`), and the SQLite companion crate
//! supplies [`SqliteStore`] as the [`RecordStore`] underneath it.
//!
//! This backend wires that real ledger:
//!
//! 1. **Admit** the step into the ledger, idempotent by execution id. The
//!    execution id is derived from the step name *and* its payload: replaying
//!    the same `(name, payload)` returns the committed result, while the same
//!    name with a different payload is a distinct step.
//! 2. **Begin** the record, which takes the write lease; the returned record's
//!    `lease_until` is the fencing token. A record already `Settled` short-
//!    circuits and replays its committed result without re-running the step.
//! 3. **Run** the step body while holding the lease.
//! 4. **Finish** by committing the result, or **mark unknown** if the step
//!    errored (an unknown effect is never retried automatically).
//!
//! There is no Lambda / AWS code path: this is the self-hosted profile only.

use std::path::Path;
use std::sync::Arc;

use agentscope_durable::execution_store::{Admission, ExecutionStore, RecordStoreExecutionStore};
use agentscope_durable::store::RecordStore;
use agentscope_durable::{
    now_millis, DispatchRecord, DispatchState, ExecutionRequest, ExecutionResult, SessionKey,
    ThreadKey, ToolCall, DEFAULT_PUBLICATION_LEASE_MILLIS,
};
use agentscope_durable_sqlite::SqliteStore;
use async_trait::async_trait;
use nexus_core::config::{DurableBackendConfig, DurableConfig};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::backend::{DurableBackend, StepFn};
use crate::error::{DurableBackendError, DurableResult};

/// Namespace used for every session this backend creates.
const SESSION_NAMESPACE: &str = "nexus-zt";
/// Session id this backend drives all durable steps through.
const SESSION_ID: &str = "gateway";
/// Executor name recorded on each tool call; the self-hosted runtime is "local".
const EXECUTOR: &str = "local";

/// A durable backend that persists step records in a SQLite database through the
/// `agentscope-durable` execution ledger.
pub struct AgentscopeDurableBackend {
    ledger: Arc<dyn ExecutionStore>,
    session: SessionKey,
    lease_millis: i64,
}

impl AgentscopeDurableBackend {
    /// Open (or create) the SQLite database at `db_path` and wire the ledger.
    ///
    /// Missing parent directories are created, so the default
    /// `~/.nexus-zt/v5/durable.db` works on a machine that has never run the
    /// gateway.
    pub fn open(db_path: impl AsRef<Path>) -> DurableResult<Self> {
        let db_path = db_path.as_ref();
        if let Some(parent) = db_path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|source| DurableBackendError::Io {
                    path: parent.to_path_buf(),
                    source,
                })?;
            }
        }
        let store: Arc<dyn RecordStore> = Arc::new(SqliteStore::open(db_path)?);
        Self::with_store(store)
    }

    /// Build a backend over an in-memory SQLite store.
    ///
    /// Useful for tests and single-process local runs that need no file on disk.
    pub fn in_memory() -> DurableResult<Self> {
        let store: Arc<dyn RecordStore> = Arc::new(SqliteStore::in_memory()?);
        Self::with_store(store)
    }

    /// Build a backend from the v5 [`DurableConfig`].
    ///
    /// Only the self-hosted variant exists in this profile; matching on the enum
    /// keeps this call honest if a variant is ever added.
    pub fn from_config(config: &DurableConfig) -> DurableResult<Self> {
        match &config.backend {
            DurableBackendConfig::SelfHosted { db_path } => Self::open(db_path),
        }
    }

    fn with_store(store: Arc<dyn RecordStore>) -> DurableResult<Self> {
        let ledger: Arc<dyn ExecutionStore> = Arc::new(RecordStoreExecutionStore::new(store));
        let session = SessionKey::new(SESSION_NAMESPACE, SESSION_ID)?;
        Ok(Self {
            ledger,
            session,
            lease_millis: DEFAULT_PUBLICATION_LEASE_MILLIS,
        })
    }

    /// Deterministic, bounded identity for a step: the SHA-256 of the step name
    /// **and** its payload.
    ///
    /// The identity must cover the payload. Keyed on the name alone, every step
    /// that shares a name (the gateway uses one name for all chat completions)
    /// would map to a single ledger record, and once that record settled every
    /// later step would be answered with the first step's committed result.
    ///
    /// The name and the serialized payload are length-prefixed, so
    /// `("a", "bc")` and `("ab", "c")` cannot collide. Serialization is
    /// deterministic for equal values.
    fn digest(name: &str, payload: &Value) -> String {
        let payload_json = payload.to_string();
        let mut hasher = Sha256::new();
        hasher.update((name.len() as u64).to_le_bytes());
        hasher.update(name.as_bytes());
        hasher.update((payload_json.len() as u64).to_le_bytes());
        hasher.update(payload_json.as_bytes());
        let hash = hasher.finalize();
        let mut hex = String::with_capacity(hash.len() * 2);
        for byte in hash {
            hex.push_str(&format!("{byte:02x}"));
        }
        hex
    }

    fn request_for(&self, name: &str, payload: Value) -> DurableResult<ExecutionRequest> {
        let digest = Self::digest(name, &payload);
        let short = &digest[..32];
        let thread = ThreadKey::new(self.session.clone(), short)?;
        let turn_id = format!("turn-{short}");
        let call = ToolCall::new(short, EXECUTOR, name, payload)?;
        let execution_id = call.execution_id(&turn_id);
        Ok(ExecutionRequest::new(execution_id, thread, turn_id, call)?)
    }

    fn committed_result(record: &DispatchRecord) -> DurableResult<Option<Value>> {
        if record.state == DispatchState::Settled {
            let result = record
                .result
                .as_ref()
                .map(|result| result.result.clone())
                .ok_or_else(|| DurableBackendError::MissingResult {
                    name: record.request.call.name.clone(),
                })?;
            return Ok(Some(result));
        }
        Ok(None)
    }
}

#[async_trait]
impl DurableBackend for AgentscopeDurableBackend {
    async fn run_step(&self, name: &str, payload: Value, step: StepFn) -> DurableResult<Value> {
        let request = self.request_for(name, payload)?;
        let execution_id = request.execution_id.clone();

        // 1. Admit (idempotent by execution id).
        let admissions: Vec<Admission> = self.ledger.admit(&[request])?;
        let admission =
            admissions
                .into_iter()
                .next()
                .ok_or_else(|| DurableBackendError::NotAdmitted {
                    name: name.to_owned(),
                })?;

        // 2. Begin: claim the record and take the write lease (fencing token).
        let record = self
            .ledger
            .begin(&execution_id, self.lease_millis)?
            .ok_or_else(|| DurableBackendError::NotAdmitted {
                name: name.to_owned(),
            })?;

        // A committed record replays its result without re-running the step.
        if let Some(result) = Self::committed_result(&record)? {
            return Ok(result);
        }

        // The lease is the fencing token; without it we must not write.
        let now = now_millis();
        if !record.is_leased(now) {
            return Err(DurableBackendError::MissingLease {
                name: name.to_owned(),
            });
        }

        // 3. Run the step body while holding the lease.
        let payload = admission.record.request.call.arguments.clone();
        match step(payload).await {
            // 4a. Commit the terminal result.
            Ok(result) => {
                self.ledger
                    .finish(&execution_id, &ExecutionResult::succeeded(result.clone()))?;
                Ok(result)
            }
            // 4b. The effect may or may not have happened; never auto-retry it.
            Err(error) => {
                let message = error.to_string();
                self.ledger.mark_unknown(&execution_id, &message)?;
                Err(error)
            }
        }
    }
}
