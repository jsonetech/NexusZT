//! A2A v1 [`AgentExecutor`] routing skills to the NexusZT Evidence Plane.
//!
//! Every instance is bound immutably to one authenticated `tenant_id`. The
//! executor communicates with the gateway through [`EvidenceBridge`], keeping
//! `nexus-a2a` decoupled from gateway storage internals and preserving the
//! workspace dependency graph.

use std::sync::Arc;

use a2a::{
    new_artifact_id, A2AError, Artifact, Message, Part, PartContent, Role, StreamResponse,
    TaskArtifactUpdateEvent, TaskState, TaskStatus, TaskStatusUpdateEvent,
};
use a2a_server::executor::{AgentExecutor, ExecutorContext};
use async_trait::async_trait;
use futures::stream::{self, BoxStream, StreamExt};
use serde_json::{json, Value};

use crate::{map_task_state_to_event, A2aTaskEvent};

/// Decoupled port implemented by `nexus-gateway` (or test fakes) to connect
/// A2A skill calls to verification, correlation, event sealing, and oversight.
#[async_trait]
pub trait EvidenceBridge: Send + Sync + 'static {
    /// Verifies a signed v1.2 receipt JSON document for `tenant_id`.
    async fn verify_receipt(&self, tenant_id: &str, receipt_json: &Value) -> Result<Value, String>;

    /// Returns the correlated evidence timeline for `correlation_id`.
    async fn trace_correlation(
        &self,
        tenant_id: &str,
        correlation_id: &str,
    ) -> Result<Value, String>;

    /// Seals one A2A lifecycle event as `ReceiptKind::ProtocolEvent` and
    /// returns the sealed `receipt_id`.
    async fn record_protocol_event(
        &self,
        tenant_id: &str,
        event: &A2aTaskEvent,
        detail: Option<&Value>,
    ) -> Result<String, String>;

    /// Opens a durable human-oversight interrupt (anti-anchoring queue) when
    /// an A2A task enters `TASK_STATE_INPUT_REQUIRED`.
    async fn open_oversight_interrupt(
        &self,
        tenant_id: &str,
        event: &A2aTaskEvent,
        reason: &str,
    ) -> Result<String, String>;
}

/// Parsed skill invocation from an incoming A2A `Message`.
#[derive(Debug)]
enum SkillCommand {
    VerifyAttestation {
        receipt: Value,
    },
    TraceCorrelation {
        correlation_id: String,
    },
    SubmitEvidenceEvent {
        requires_review: bool,
        reason: String,
        detail: Value,
    },
}

fn parse_skill_command(message: Option<&Message>) -> Result<SkillCommand, String> {
    let msg = message.ok_or_else(|| "missing A2A request message".to_owned())?;
    let payload: Value = msg
        .parts
        .iter()
        .find_map(|p| match &p.content {
            PartContent::Data(v) => Some(v.clone()),
            PartContent::Text(s) => serde_json::from_str::<Value>(s).ok(),
            _ => None,
        })
        .ok_or_else(|| "message must carry a JSON data part or JSON text part".to_owned())?;

    let skill = payload
        .get("skill")
        .and_then(Value::as_str)
        .unwrap_or("submit_evidence_event");
    match skill {
        "verify_attestation" => {
            let receipt = payload
                .get("receipt")
                .or_else(|| payload.get("attestation"))
                .cloned()
                .ok_or_else(|| "verify_attestation requires a 'receipt' object".to_owned())?;
            Ok(SkillCommand::VerifyAttestation { receipt })
        }
        "trace_correlation" => {
            let correlation_id = payload
                .get("correlationId")
                .or_else(|| payload.get("correlation_id"))
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "trace_correlation requires a non-empty 'correlationId'".to_owned())?
                .to_owned();
            Ok(SkillCommand::TraceCorrelation { correlation_id })
        }
        "submit_evidence_event" => {
            let requires_review = payload
                .get("requiresReview")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let reason = payload
                .get("reason")
                .and_then(Value::as_str)
                .unwrap_or("A2A task requires human oversight review")
                .to_owned();
            Ok(SkillCommand::SubmitEvidenceEvent {
                requires_review,
                reason,
                detail: payload,
            })
        }
        other => Err(format!("unknown skill '{other}'")),
    }
}

fn status_event(
    task_id: &str,
    context_id: &str,
    state: TaskState,
    text: Option<String>,
) -> StreamResponse {
    StreamResponse::StatusUpdate(TaskStatusUpdateEvent {
        task_id: task_id.to_owned(),
        context_id: context_id.to_owned(),
        status: TaskStatus {
            state,
            message: text.map(|t| Message::new(Role::Agent, vec![Part::text(t)])),
            timestamp: None,
        },
        metadata: None,
    })
}

fn artifact_event(task_id: &str, context_id: &str, name: &str, data: Value) -> StreamResponse {
    StreamResponse::ArtifactUpdate(TaskArtifactUpdateEvent {
        task_id: task_id.to_owned(),
        context_id: context_id.to_owned(),
        artifact: Artifact {
            artifact_id: new_artifact_id(),
            name: Some(name.to_owned()),
            description: None,
            parts: vec![Part::data(data)],
            metadata: None,
            extensions: None,
        },
        append: None,
        last_chunk: Some(true),
        metadata: None,
    })
}

/// Tenant-bound A2A executor backed by an [`EvidenceBridge`].
pub struct NexusA2aExecutor {
    tenant_id: String,
    bridge: Arc<dyn EvidenceBridge>,
}

impl NexusA2aExecutor {
    /// Creates an executor strictly isolated to `tenant_id`.
    #[must_use]
    pub fn new(tenant_id: impl Into<String>, bridge: Arc<dyn EvidenceBridge>) -> Self {
        Self {
            tenant_id: tenant_id.into(),
            bridge,
        }
    }
}

#[async_trait]
impl AgentExecutor for NexusA2aExecutor {
    fn execute(
        &self,
        ctx: ExecutorContext,
    ) -> BoxStream<'static, Result<StreamResponse, A2AError>> {
        let tenant_id = self.tenant_id.clone();
        let bridge = self.bridge.clone();
        Box::pin(stream::once(async move {
            let cmd =
                parse_skill_command(ctx.message.as_ref()).map_err(A2AError::invalid_params)?;
            let ev_working =
                map_task_state_to_event(&ctx.task_id, &ctx.context_id, &TaskState::Working);
            let _ = bridge
                .record_protocol_event(&tenant_id, &ev_working, None)
                .await;

            match cmd {
                SkillCommand::VerifyAttestation { receipt } => {
                    match bridge.verify_receipt(&tenant_id, &receipt).await {
                        Ok(verdict) => {
                            let ev_done = map_task_state_to_event(
                                &ctx.task_id,
                                &ctx.context_id,
                                &TaskState::Completed,
                            );
                            let receipt_id = bridge
                                .record_protocol_event(&tenant_id, &ev_done, Some(&verdict))
                                .await
                                .ok();
                            Ok(vec![
                                status_event(
                                    &ctx.task_id,
                                    &ctx.context_id,
                                    TaskState::Working,
                                    None,
                                ),
                                artifact_event(
                                    &ctx.task_id,
                                    &ctx.context_id,
                                    "verify_attestation",
                                    json!({ "verdict": verdict, "eventReceiptId": receipt_id }),
                                ),
                                status_event(
                                    &ctx.task_id,
                                    &ctx.context_id,
                                    TaskState::Completed,
                                    Some("attestation verification complete".to_owned()),
                                ),
                            ])
                        }
                        Err(err) => {
                            let ev_fail = map_task_state_to_event(
                                &ctx.task_id,
                                &ctx.context_id,
                                &TaskState::Failed,
                            );
                            let _ = bridge
                                .record_protocol_event(
                                    &tenant_id,
                                    &ev_fail,
                                    Some(&json!({ "error": err })),
                                )
                                .await;
                            Ok(vec![status_event(
                                &ctx.task_id,
                                &ctx.context_id,
                                TaskState::Failed,
                                Some(err),
                            )])
                        }
                    }
                }
                SkillCommand::TraceCorrelation { correlation_id } => {
                    match bridge.trace_correlation(&tenant_id, &correlation_id).await {
                        Ok(timeline) => {
                            let ev_done = map_task_state_to_event(
                                &ctx.task_id,
                                &ctx.context_id,
                                &TaskState::Completed,
                            );
                            let receipt_id = bridge
                                .record_protocol_event(
                                    &tenant_id,
                                    &ev_done,
                                    Some(&json!({ "correlationId": correlation_id })),
                                )
                                .await
                                .ok();
                            Ok(vec![
                                status_event(
                                    &ctx.task_id,
                                    &ctx.context_id,
                                    TaskState::Working,
                                    None,
                                ),
                                artifact_event(
                                    &ctx.task_id,
                                    &ctx.context_id,
                                    "trace_correlation",
                                    json!({ "timeline": timeline, "eventReceiptId": receipt_id }),
                                ),
                                status_event(
                                    &ctx.task_id,
                                    &ctx.context_id,
                                    TaskState::Completed,
                                    Some("correlation trace complete".to_owned()),
                                ),
                            ])
                        }
                        Err(err) => Ok(vec![status_event(
                            &ctx.task_id,
                            &ctx.context_id,
                            TaskState::Failed,
                            Some(err),
                        )]),
                    }
                }
                SkillCommand::SubmitEvidenceEvent {
                    requires_review,
                    reason,
                    detail,
                } => {
                    if requires_review {
                        let ev_input = map_task_state_to_event(
                            &ctx.task_id,
                            &ctx.context_id,
                            &TaskState::InputRequired,
                        );
                        let receipt_id = bridge
                            .record_protocol_event(&tenant_id, &ev_input, Some(&detail))
                            .await
                            .ok();
                        let interrupt_id = bridge
                            .open_oversight_interrupt(&tenant_id, &ev_input, &reason)
                            .await
                            .map_err(A2AError::internal)?;
                        Ok(vec![
                            artifact_event(
                                &ctx.task_id,
                                &ctx.context_id,
                                "oversight_interrupt",
                                json!({
                                    "interruptId": interrupt_id,
                                    "eventReceiptId": receipt_id,
                                    "requiresHumanOversight": true,
                                }),
                            ),
                            status_event(
                                &ctx.task_id,
                                &ctx.context_id,
                                TaskState::InputRequired,
                                Some(format!("queued for human oversight ({interrupt_id})")),
                            ),
                        ])
                    } else {
                        let ev_done = map_task_state_to_event(
                            &ctx.task_id,
                            &ctx.context_id,
                            &TaskState::Completed,
                        );
                        let receipt_id = bridge
                            .record_protocol_event(&tenant_id, &ev_done, Some(&detail))
                            .await
                            .map_err(A2AError::internal)?;
                        Ok(vec![
                            artifact_event(
                                &ctx.task_id,
                                &ctx.context_id,
                                "protocol_event",
                                json!({ "receiptId": receipt_id }),
                            ),
                            status_event(
                                &ctx.task_id,
                                &ctx.context_id,
                                TaskState::Completed,
                                Some(format!("sealed protocol event {receipt_id}")),
                            ),
                        ])
                    }
                }
            }
        }))
        .flat_map(|res| match res {
            Ok(events) => stream::iter(events.into_iter().map(Ok)).boxed(),
            Err(err) => stream::once(async move { Err(err) }).boxed(),
        })
        .boxed()
    }

    fn cancel(&self, ctx: ExecutorContext) -> BoxStream<'static, Result<StreamResponse, A2AError>> {
        let tenant_id = self.tenant_id.clone();
        let bridge = self.bridge.clone();
        Box::pin(stream::once(async move {
            let ev = map_task_state_to_event(&ctx.task_id, &ctx.context_id, &TaskState::Canceled);
            let _ = bridge.record_protocol_event(&tenant_id, &ev, None).await;
            Ok(status_event(
                &ctx.task_id,
                &ctx.context_id,
                TaskState::Canceled,
                Some("task canceled".to_owned()),
            ))
        }))
    }
}
