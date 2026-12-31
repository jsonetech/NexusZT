// SPDX-License-Identifier: Apache-2.0

//! Clean-room API facade for NexusZT ARTEX task management.

#![forbid(unsafe_code)]

use std::sync::Arc;

use nexus_artex_store::{ArtexTask, StoreError, TaskStore};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("validation error: {0}")]
    Validation(String),
    #[error("store error: {0}")]
    Store(#[from] StoreError),
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateTaskRequest {
    pub goal: String,
    pub scope: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct TaskResponse {
    pub id: Uuid,
    pub goal: String,
    pub scope: String,
    pub status: String,
}

impl From<ArtexTask> for TaskResponse {
    fn from(t: ArtexTask) -> Self {
        Self {
            id: t.id,
            goal: t.goal,
            scope: t.scope,
            status: t.status,
        }
    }
}

pub struct ArtexApiService {
    store: Arc<dyn TaskStore>,
}

impl ArtexApiService {
    pub fn new(store: Arc<dyn TaskStore>) -> Self {
        Self { store }
    }

    pub async fn create_task(&self, req: CreateTaskRequest) -> Result<TaskResponse, ApiError> {
        if req.goal.trim().is_empty() || req.scope.trim().is_empty() {
            return Err(ApiError::Validation(
                "goal and scope must be non-empty".into(),
            ));
        }
        let task = ArtexTask {
            id: Uuid::new_v4(),
            goal: req.goal,
            scope: req.scope,
            created_at: 0,
            updated_at: 0,
            status: "open".into(),
        };
        self.store.create_task(&task).await?;
        Ok(TaskResponse::from(task))
    }

    pub async fn list_tasks(&self) -> Result<Vec<TaskResponse>, ApiError> {
        Ok(self
            .store
            .list_tasks()
            .await?
            .into_iter()
            .map(TaskResponse::from)
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_artex_store::SqliteStore;

    #[tokio::test]
    async fn api_service_creates_and_lists_tasks_on_sqlite() {
        let store = Arc::new(SqliteStore::in_memory().unwrap());
        let api = ArtexApiService::new(store);
        assert!(api
            .create_task(CreateTaskRequest {
                goal: "  ".into(),
                scope: "example.com".into()
            })
            .await
            .is_err());
        let created = api
            .create_task(CreateTaskRequest {
                goal: "audit api".into(),
                scope: "example.com".into(),
            })
            .await
            .unwrap();
        let all = api.list_tasks().await.unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].id, created.id);
    }
}
