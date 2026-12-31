// SPDX-License-Identifier: Apache-2.0

//! Clean-room API facade for NexusZT ARTEX task, goal, finding, traffic,
//! asset, capability, intercept-rule, lesson, and anchor management.

#![forbid(unsafe_code)]

use std::sync::Arc;

use nexus_artex_core::CapabilityPayload;
use nexus_artex_store::{
    ArtexAsset, ArtexCapability, ArtexExchange, ArtexFinding, ArtexFindingTraffic, ArtexGoal,
    ArtexInterceptRule, ArtexLesson, ArtexReceiptAnchor, ArtexTask, AssetStore, CapabilityStore,
    ExchangeStore, FindingStore, FindingTrafficStore, GoalStore, InterceptRuleStore, LessonStore,
    ReceiptAnchorStore, SqliteStore, StoreError, TaskStore,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("validation error: {0}")]
    Validation(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("store error: {0}")]
    Store(#[from] StoreError),
}

// --- Tasks ---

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

// --- Goals ---

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateGoalRequest {
    pub text: String,
    #[serde(default)]
    pub vuln_class: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct GoalResponse {
    pub id: Uuid,
    pub task_id: Uuid,
    pub text: String,
    pub vuln_class: Option<String>,
}

impl From<ArtexGoal> for GoalResponse {
    fn from(g: ArtexGoal) -> Self {
        Self {
            id: g.id,
            task_id: g.task_id,
            text: g.text,
            vuln_class: g.vuln_class,
        }
    }
}

// --- Findings ---

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateFindingRequest {
    pub title: String,
    pub severity: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct FindingResponse {
    pub id: Uuid,
    pub task_id: Uuid,
    pub title: String,
    pub severity: String,
    pub status: String,
    pub receipt_id: Option<Uuid>,
}

impl From<ArtexFinding> for FindingResponse {
    fn from(f: ArtexFinding) -> Self {
        Self {
            id: f.id,
            task_id: f.task_id,
            title: f.title,
            severity: f.severity,
            status: f.status,
            receipt_id: f.receipt_id,
        }
    }
}

// --- Traffic Exchanges ---

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateExchangeRequest {
    pub request_hash: String,
    pub response_hash: String,
    #[serde(default)]
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ExchangeResponse {
    pub id: Uuid,
    pub task_id: Uuid,
    pub request_hash: String,
    pub response_hash: String,
    pub timestamp: u64,
}

impl From<ArtexExchange> for ExchangeResponse {
    fn from(e: ArtexExchange) -> Self {
        Self {
            id: e.id,
            task_id: e.task_id,
            request_hash: e.request_hash,
            response_hash: e.response_hash,
            timestamp: e.timestamp,
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct FindingTrafficResponse {
    pub id: Uuid,
    pub finding_id: Uuid,
    pub exchange_id: Uuid,
}

impl From<ArtexFindingTraffic> for FindingTrafficResponse {
    fn from(ft: ArtexFindingTraffic) -> Self {
        Self {
            id: ft.id,
            finding_id: ft.finding_id,
            exchange_id: ft.exchange_id,
        }
    }
}

// --- Assets ---

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateAssetRequest {
    pub kind: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct AssetResponse {
    pub id: Uuid,
    pub task_id: Uuid,
    pub kind: String,
    pub value: String,
}

impl From<ArtexAsset> for AssetResponse {
    fn from(a: ArtexAsset) -> Self {
        Self {
            id: a.id,
            task_id: a.task_id,
            kind: a.kind,
            value: a.value,
        }
    }
}

// --- Capabilities ---

#[derive(Debug, Clone, Serialize)]
pub struct CapabilityResponse {
    pub id: Uuid,
    pub task_id: Uuid,
    pub payload: CapabilityPayload,
}

impl From<ArtexCapability> for CapabilityResponse {
    fn from(c: ArtexCapability) -> Self {
        Self {
            id: c.id,
            task_id: c.task_id,
            payload: c.payload,
        }
    }
}

// --- Intercept Rules ---

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateInterceptRuleRequest {
    pub priority: u64,
    pub action: String,
    pub subject: String,
    #[serde(default)]
    pub context: serde_json::Value,
}

#[derive(Debug, Clone, Serialize)]
pub struct InterceptRuleResponse {
    pub id: Uuid,
    pub task_id: Uuid,
    pub priority: u64,
    pub action: String,
    pub subject: String,
    pub context: serde_json::Value,
}

impl From<ArtexInterceptRule> for InterceptRuleResponse {
    fn from(r: ArtexInterceptRule) -> Self {
        Self {
            id: r.id,
            task_id: r.task_id,
            priority: r.priority,
            action: r.action,
            subject: r.subject,
            context: r.context,
        }
    }
}

// --- Lessons ---

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateLessonRequest {
    pub title: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct LessonResponse {
    pub id: Uuid,
    pub task_id: Uuid,
    pub title: String,
    pub content: String,
}

impl From<ArtexLesson> for LessonResponse {
    fn from(l: ArtexLesson) -> Self {
        Self {
            id: l.id,
            task_id: l.task_id,
            title: l.title,
            content: l.content,
        }
    }
}

// --- Anchors ---

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct AnchorResponse {
    pub id: Uuid,
    pub task_id: Uuid,
    pub receipt_hash: String,
    pub anchor_ref: String,
}

impl From<ArtexReceiptAnchor> for AnchorResponse {
    fn from(a: ArtexReceiptAnchor) -> Self {
        Self {
            id: a.id,
            task_id: a.task_id,
            receipt_hash: a.receipt_hash,
            anchor_ref: a.anchor_ref,
        }
    }
}

// --- Service ---

pub struct ArtexApiService {
    store: Arc<dyn TaskStore>,
    full: Option<Arc<SqliteStore>>,
}

impl ArtexApiService {
    pub fn new(store: Arc<dyn TaskStore>) -> Self {
        Self { store, full: None }
    }

    pub fn with_sqlite(store: Arc<SqliteStore>) -> Self {
        let task_store: Arc<dyn TaskStore> = store.clone();
        Self {
            store: task_store,
            full: Some(store),
        }
    }

    fn full_store(&self) -> Result<&SqliteStore, ApiError> {
        self.full
            .as_deref()
            .ok_or_else(|| ApiError::Validation("full sqlite store not configured".into()))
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

    pub async fn create_goal(
        &self,
        task_id: Uuid,
        req: CreateGoalRequest,
    ) -> Result<GoalResponse, ApiError> {
        if req.text.trim().is_empty() {
            return Err(ApiError::Validation("goal text must be non-empty".into()));
        }
        let goal = ArtexGoal {
            id: Uuid::new_v4(),
            task_id,
            text: req.text,
            vuln_class: req.vuln_class,
        };
        self.full_store()?.create_goal(&goal).await?;
        Ok(GoalResponse::from(goal))
    }

    pub async fn list_goals(&self, task_id: Uuid) -> Result<Vec<GoalResponse>, ApiError> {
        Ok(self
            .full_store()?
            .list_goals_for_task(task_id)
            .await?
            .into_iter()
            .map(GoalResponse::from)
            .collect())
    }

    pub async fn create_finding(
        &self,
        task_id: Uuid,
        req: CreateFindingRequest,
    ) -> Result<FindingResponse, ApiError> {
        if req.title.trim().is_empty() || req.severity.trim().is_empty() {
            return Err(ApiError::Validation(
                "title and severity must be non-empty".into(),
            ));
        }
        let finding = ArtexFinding {
            id: Uuid::new_v4(),
            task_id,
            title: req.title,
            severity: req.severity,
            status: "open".into(),
            receipt_id: None,
        };
        self.full_store()?.create_finding(&finding).await?;
        Ok(FindingResponse::from(finding))
    }

    pub async fn list_findings(&self, task_id: Uuid) -> Result<Vec<FindingResponse>, ApiError> {
        Ok(self
            .full_store()?
            .list_findings_for_task(task_id)
            .await?
            .into_iter()
            .map(FindingResponse::from)
            .collect())
    }

    pub async fn create_exchange(
        &self,
        task_id: Uuid,
        req: CreateExchangeRequest,
    ) -> Result<ExchangeResponse, ApiError> {
        if req.request_hash.trim().is_empty() || req.response_hash.trim().is_empty() {
            return Err(ApiError::Validation(
                "request_hash and response_hash must be non-empty".into(),
            ));
        }
        let ex = ArtexExchange {
            id: Uuid::new_v4(),
            task_id,
            request_hash: req.request_hash,
            response_hash: req.response_hash,
            timestamp: req.timestamp,
        };
        self.full_store()?.create_exchange(&ex).await?;
        Ok(ExchangeResponse::from(ex))
    }

    pub async fn get_exchange(&self, exchange_id: Uuid) -> Result<ExchangeResponse, ApiError> {
        self.full_store()?
            .get_exchange(exchange_id)
            .await?
            .map(ExchangeResponse::from)
            .ok_or_else(|| ApiError::NotFound(format!("exchange {exchange_id}")))
    }

    pub async fn list_finding_traffic(
        &self,
        finding_id: Uuid,
    ) -> Result<Vec<FindingTrafficResponse>, ApiError> {
        Ok(self
            .full_store()?
            .list_traffic_for_finding(finding_id)
            .await?
            .into_iter()
            .map(FindingTrafficResponse::from)
            .collect())
    }

    pub async fn create_asset(
        &self,
        task_id: Uuid,
        req: CreateAssetRequest,
    ) -> Result<AssetResponse, ApiError> {
        if req.kind.trim().is_empty() || req.value.trim().is_empty() {
            return Err(ApiError::Validation(
                "kind and value must be non-empty".into(),
            ));
        }
        let asset = ArtexAsset {
            id: Uuid::new_v4(),
            task_id,
            kind: req.kind,
            value: req.value,
        };
        self.full_store()?.create_asset(&asset).await?;
        Ok(AssetResponse::from(asset))
    }

    pub async fn list_assets(&self, task_id: Uuid) -> Result<Vec<AssetResponse>, ApiError> {
        Ok(self
            .full_store()?
            .list_assets_for_task(task_id)
            .await?
            .into_iter()
            .map(AssetResponse::from)
            .collect())
    }

    pub async fn list_capabilities(
        &self,
        task_id: Uuid,
    ) -> Result<Vec<CapabilityResponse>, ApiError> {
        Ok(self
            .full_store()?
            .list_capabilities_for_task(task_id)
            .await?
            .into_iter()
            .map(CapabilityResponse::from)
            .collect())
    }

    pub async fn create_intercept_rule(
        &self,
        task_id: Uuid,
        req: CreateInterceptRuleRequest,
    ) -> Result<InterceptRuleResponse, ApiError> {
        let action = req.action.trim().to_ascii_lowercase();
        if !matches!(action.as_str(), "allow" | "deny" | "ask") {
            return Err(ApiError::Validation(
                "action must be allow, deny, or ask".into(),
            ));
        }
        if req.subject.trim().is_empty() {
            return Err(ApiError::Validation("subject must be non-empty".into()));
        }
        let rule = ArtexInterceptRule {
            id: Uuid::new_v4(),
            task_id,
            priority: req.priority,
            action,
            subject: req.subject,
            context: req.context,
        };
        self.full_store()?.create_rule(&rule).await?;
        Ok(InterceptRuleResponse::from(rule))
    }

    pub async fn list_intercept_rules(
        &self,
        task_id: Uuid,
    ) -> Result<Vec<InterceptRuleResponse>, ApiError> {
        Ok(self
            .full_store()?
            .list_rules_for_task(task_id)
            .await?
            .into_iter()
            .map(InterceptRuleResponse::from)
            .collect())
    }

    pub async fn create_lesson(
        &self,
        task_id: Uuid,
        req: CreateLessonRequest,
    ) -> Result<LessonResponse, ApiError> {
        if req.title.trim().is_empty() || req.content.trim().is_empty() {
            return Err(ApiError::Validation(
                "title and content must be non-empty".into(),
            ));
        }
        let lesson = ArtexLesson {
            id: Uuid::new_v4(),
            task_id,
            title: req.title,
            content: req.content,
        };
        self.full_store()?.create_lesson(&lesson).await?;
        Ok(LessonResponse::from(lesson))
    }

    pub async fn list_lessons(&self, task_id: Uuid) -> Result<Vec<LessonResponse>, ApiError> {
        Ok(self
            .full_store()?
            .list_lessons_for_task(task_id)
            .await?
            .into_iter()
            .map(LessonResponse::from)
            .collect())
    }

    pub async fn get_anchor(&self, task_id: Uuid) -> Result<Option<AnchorResponse>, ApiError> {
        Ok(self
            .full_store()?
            .get_anchor_for_task(task_id)
            .await?
            .map(AnchorResponse::from))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn api_service_creates_and_lists_tasks_on_sqlite() {
        let store = Arc::new(SqliteStore::in_memory().unwrap());
        let api = ArtexApiService::with_sqlite(store);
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

    #[tokio::test]
    async fn api_service_manages_goals_findings_rules_assets_and_lessons() {
        let store = Arc::new(SqliteStore::in_memory().unwrap());
        let api = ArtexApiService::with_sqlite(store);
        let task = api
            .create_task(CreateTaskRequest {
                goal: "pentest".into(),
                scope: "api.local".into(),
            })
            .await
            .unwrap();

        let goal = api
            .create_goal(
                task.id,
                CreateGoalRequest {
                    text: "Find SSRF".into(),
                    vuln_class: Some("ssrf".into()),
                },
            )
            .await
            .unwrap();
        assert_eq!(api.list_goals(task.id).await.unwrap(), vec![goal]);

        let finding = api
            .create_finding(
                task.id,
                CreateFindingRequest {
                    title: "Open redirect".into(),
                    severity: "medium".into(),
                },
            )
            .await
            .unwrap();
        assert_eq!(api.list_findings(task.id).await.unwrap(), vec![finding]);

        let ex = api
            .create_exchange(
                task.id,
                CreateExchangeRequest {
                    request_hash: "req-1".into(),
                    response_hash: "res-1".into(),
                    timestamp: 10,
                },
            )
            .await
            .unwrap();
        assert_eq!(api.get_exchange(ex.id).await.unwrap(), ex);

        let asset = api
            .create_asset(
                task.id,
                CreateAssetRequest {
                    kind: "host".into(),
                    value: "10.0.0.1".into(),
                },
            )
            .await
            .unwrap();
        assert_eq!(api.list_assets(task.id).await.unwrap(), vec![asset]);

        assert!(api
            .create_intercept_rule(
                task.id,
                CreateInterceptRuleRequest {
                    priority: 1,
                    action: "invalid".into(),
                    subject: "tool:Bash".into(),
                    context: serde_json::json!({}),
                },
            )
            .await
            .is_err());
        let rule = api
            .create_intercept_rule(
                task.id,
                CreateInterceptRuleRequest {
                    priority: 10,
                    action: "DENY".into(),
                    subject: "tool:Bash".into(),
                    context: serde_json::json!({}),
                },
            )
            .await
            .unwrap();
        assert_eq!(rule.action, "deny");
        assert_eq!(api.list_intercept_rules(task.id).await.unwrap().len(), 1);

        let lesson = api
            .create_lesson(
                task.id,
                CreateLessonRequest {
                    title: "Always verify".into(),
                    content: "Fail closed on missing auth".into(),
                },
            )
            .await
            .unwrap();
        assert_eq!(api.list_lessons(task.id).await.unwrap(), vec![lesson]);
        assert!(api.get_anchor(task.id).await.unwrap().is_none());
    }
}
