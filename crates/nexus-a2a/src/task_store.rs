//! Tenant-isolated A2A [`TaskStore`] bound immutably to one tenant id.
//!
//! `a2a-server-lf 0.6.1` documents in `rest.rs` that its default
//! `InMemoryTaskStore` does not isolate tenants because `TaskStore::get` and
//! `list` take no tenant argument. By binding each `TenantTaskStore` instance
//! to a single validated `tenant_id` (managed by [`crate::TenantA2aRegistry`]),
//! cross-tenant reads, updates, and cancellations are structurally impossible.

use std::collections::HashMap;
use std::sync::Arc;

use a2a::{A2AError, ListTasksRequest, ListTasksResponse, Task, TaskId, TaskState};
use a2a_server::pagination::resolve_page_size;
use a2a_server::task_store::{TaskStore, TaskVersion};
use async_trait::async_trait;
use tokio::sync::RwLock;

/// Optional persistent backing store keyed by `(tenant_id, task_id)`.
#[async_trait]
pub trait TaskBackingStore: Send + Sync + 'static {
    async fn save_task(
        &self,
        tenant_id: &str,
        task: &Task,
        version: TaskVersion,
    ) -> Result<(), A2AError>;

    async fn load_task(&self, tenant_id: &str, task_id: &str) -> Result<Option<Task>, A2AError>;
}

struct Entry {
    task: Task,
    version: TaskVersion,
}

/// Strictly single-tenant A2A task store.
pub struct TenantTaskStore {
    tenant_id: String,
    tasks: RwLock<HashMap<TaskId, Entry>>,
    backing: Option<Arc<dyn TaskBackingStore>>,
}

impl TenantTaskStore {
    /// Creates a new store isolated to `tenant_id`.
    ///
    /// # Panics
    ///
    /// Panics if `tenant_id` is empty or whitespace-only (programming error at
    /// registry boundary; callers should validate first).
    #[must_use]
    pub fn new(tenant_id: impl Into<String>) -> Self {
        let tenant_id = tenant_id.into();
        assert!(!tenant_id.trim().is_empty(), "tenant_id must not be empty");
        Self {
            tenant_id,
            tasks: RwLock::new(HashMap::new()),
            backing: None,
        }
    }

    /// Attaches an optional persistent backing store (e.g., Postgres in HA mode).
    #[must_use]
    pub fn with_backing(mut self, backing: Arc<dyn TaskBackingStore>) -> Self {
        self.backing = Some(backing);
        self
    }

    /// Returns the immutable tenant id bound to this store.
    #[must_use]
    pub fn tenant_id(&self) -> &str {
        &self.tenant_id
    }
}

#[async_trait]
impl TaskStore for TenantTaskStore {
    async fn create(&self, task: Task) -> Result<TaskVersion, A2AError> {
        let mut guard = self.tasks.write().await;
        if guard.contains_key(&task.id) {
            return Err(A2AError::invalid_request(format!(
                "task '{}' already exists",
                task.id
            )));
        }
        let cloned = task.clone();
        guard.insert(task.id.clone(), Entry { task, version: 1 });
        drop(guard);
        if let Some(backing) = &self.backing {
            backing.save_task(&self.tenant_id, &cloned, 1).await?;
        }
        Ok(1)
    }

    async fn update(&self, task: Task) -> Result<TaskVersion, A2AError> {
        let mut guard = self.tasks.write().await;
        let entry = guard
            .get_mut(&task.id)
            .ok_or_else(|| A2AError::task_not_found(&task.id))?;
        if entry.task.status.state.is_terminal() && entry.task.status.state != task.status.state {
            return Err(A2AError::invalid_request(format!(
                "task '{}' is terminal ({:?}) and cannot transition to {:?}",
                task.id, entry.task.status.state, task.status.state
            )));
        }
        entry.version += 1;
        entry.task = task.clone();
        let version = entry.version;
        drop(guard);
        if let Some(backing) = &self.backing {
            backing.save_task(&self.tenant_id, &task, version).await?;
        }
        Ok(version)
    }

    async fn get(&self, task_id: &str) -> Result<Option<Task>, A2AError> {
        if let Some(entry) = self.tasks.read().await.get(task_id) {
            return Ok(Some(entry.task.clone()));
        }
        if let Some(backing) = &self.backing {
            return backing.load_task(&self.tenant_id, task_id).await;
        }
        Ok(None)
    }

    async fn list(&self, req: &ListTasksRequest) -> Result<ListTasksResponse, A2AError> {
        let guard = self.tasks.read().await;
        let mut items: Vec<Task> = guard
            .values()
            .map(|e| &e.task)
            .filter(|t| {
                req.context_id
                    .as_deref()
                    .is_none_or(|cid| t.context_id == cid)
                    && req.status.as_ref().is_none_or(|st| &t.status.state == st)
                    && req.status_timestamp_after.as_ref().is_none_or(|after| {
                        t.status.timestamp.as_ref().is_some_and(|ts| ts > after)
                    })
            })
            .cloned()
            .collect();
        drop(guard);
        items.sort_by(|a, b| a.id.cmp(&b.id));
        let total_size = items.len() as i32;
        let page_size = resolve_page_size(req.page_size);
        let offset: usize = req
            .page_token
            .as_deref()
            .and_then(|t| t.parse::<usize>().ok())
            .unwrap_or(0);
        let page: Vec<Task> = items.into_iter().skip(offset).take(page_size).collect();
        let next_offset = offset + page.len();
        let next_page_token = if next_offset < total_size as usize {
            next_offset.to_string()
        } else {
            String::new()
        };
        Ok(ListTasksResponse {
            tasks: page,
            next_page_token,
            page_size: page_size as i32,
            total_size,
        })
    }

    async fn begin_cancel(&self, task_id: &str) -> Result<Task, A2AError> {
        let mut guard = self.tasks.write().await;
        let entry = guard
            .get_mut(task_id)
            .ok_or_else(|| A2AError::task_not_found(task_id))?;
        if entry.task.status.state.is_terminal() {
            return Err(A2AError::task_not_cancelable(task_id));
        }
        entry.task.status.state = TaskState::Canceled;
        entry.version += 1;
        let updated = entry.task.clone();
        let version = entry.version;
        drop(guard);
        if let Some(backing) = &self.backing {
            backing
                .save_task(&self.tenant_id, &updated, version)
                .await?;
        }
        Ok(updated)
    }
}
