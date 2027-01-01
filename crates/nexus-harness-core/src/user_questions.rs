// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/user-questions.md`, MIT).
//!
//! Provider-neutral user-question validation (including `plan-review` and
//! `approval` intents), answer-batch verification, timeout bounds, and the
//! `userQuestions` session projection.

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::session::SessionLog;

/// Maximum blocking question timeout accepted by the host (`i32::MAX` ms).
pub const MAX_QUESTION_TIMEOUT_MS: u64 = 2_147_483_647;

/// One selectable answer offered to the user.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AskUserQuestionOption {
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Optional paired remember labels on an `approval` intent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApprovalRememberLabels {
    pub approve: String,
    pub reject: String,
}

/// Caller-declared presentation intent. Changes presentation only, never protocol encoding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum AskUserQuestionIntent {
    PlanReview {
        approve: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        call_id: Option<String>,
    },
    Approval {
        approve: String,
        reject: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        remember: Option<ApprovalRememberLabels>,
    },
}

/// One question in a user-questions batch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AskUserQuestionItem {
    pub id: String,
    pub question: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub header: Option<String>,
    #[serde(default)]
    pub options: Vec<AskUserQuestionOption>,
    #[serde(default)]
    pub multi_select: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intent: Option<AskUserQuestionIntent>,
}

/// Answer to one question id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AskUserQuestionAnswerItem {
    pub id: String,
    #[serde(default)]
    pub selected: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom: Option<String>,
}

/// Complete answer batch keyed by question id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AskUserQuestionAnswer {
    pub answers: Vec<AskUserQuestionAnswerItem>,
}

/// State of one unanswered timed `ask_user_question` call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UserQuestionState {
    Open,
    Continued,
}

/// One unanswered timed question reconstructed from the session log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingUserQuestion {
    pub call_id: String,
    pub questions: Vec<AskUserQuestionItem>,
    pub state: UserQuestionState,
}

/// One settled timed question and its recorded answer batch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettledUserQuestion {
    pub call_id: String,
    pub answers: Vec<AskUserQuestionAnswerItem>,
}

/// Both halves of one session's timed `userQuestions` state.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserQuestionProjectionView {
    pub active: Vec<PendingUserQuestion>,
    pub settled: Vec<SettledUserQuestion>,
}

/// Errors carrying the upstream `UserQuestionError` codes.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum UserQuestionError {
    #[error("EMPTY_QUESTIONS: at least one question is required")]
    EmptyQuestions,
    #[error("BAD_TIMEOUT: timeoutMs must be between 1 and {MAX_QUESTION_TIMEOUT_MS}")]
    BadTimeout,
    #[error("BAD_INTENT: {0}")]
    BadIntent(String),
    #[error("BAD_ANSWER: {0}")]
    BadAnswer(String),
    #[error("REPLY_QUEUED: a reply is already queued for call '{0}'")]
    ReplyQueued(String),
}

/// Validates a user-questions request batch, presentation intents, and timeout bounds.
pub fn validate_question_request(
    questions: &[AskUserQuestionItem],
    timeout_ms: Option<u64>,
    has_wait: bool,
) -> Result<(), UserQuestionError> {
    if questions.is_empty() {
        return Err(UserQuestionError::EmptyQuestions);
    }
    if let Some(ms) = timeout_ms {
        if ms == 0 || ms > MAX_QUESTION_TIMEOUT_MS {
            return Err(UserQuestionError::BadTimeout);
        }
    }
    let mut seen_ids = HashSet::new();
    for item in questions {
        if item.id.trim().is_empty() || !seen_ids.insert(item.id.as_str()) {
            return Err(UserQuestionError::BadIntent(
                "question ids must be non-empty and unique".into(),
            ));
        }
        let option_labels: HashSet<&str> = item.options.iter().map(|o| o.label.as_str()).collect();
        if let Some(intent) = &item.intent {
            match intent {
                AskUserQuestionIntent::PlanReview { approve, .. } => {
                    if item.detail.as_deref().is_none_or(|d| d.trim().is_empty()) {
                        return Err(UserQuestionError::BadIntent(
                            "plan-review requires non-empty detail".into(),
                        ));
                    }
                    if !option_labels.contains(approve.as_str()) {
                        return Err(UserQuestionError::BadIntent(
                            "plan-review approve label must match an offered option".into(),
                        ));
                    }
                }
                AskUserQuestionIntent::Approval {
                    approve,
                    reject,
                    remember,
                } => {
                    if questions.len() != 1 || item.multi_select || has_wait || timeout_ms.is_some()
                    {
                        return Err(UserQuestionError::BadIntent(
                            "approval intent requires one blocking single-select question without wait or timeout"
                                .into(),
                        ));
                    }
                    if item.detail.as_deref().is_none_or(|d| d.trim().is_empty()) {
                        return Err(UserQuestionError::BadIntent(
                            "approval intent requires non-empty detail".into(),
                        ));
                    }
                    let mut expected = HashSet::new();
                    if !expected.insert(approve.as_str()) || !expected.insert(reject.as_str()) {
                        return Err(UserQuestionError::BadIntent(
                            "approval approve and reject labels must be distinct".into(),
                        ));
                    }
                    if let Some(rem) = remember {
                        if !expected.insert(rem.approve.as_str())
                            || !expected.insert(rem.reject.as_str())
                        {
                            return Err(UserQuestionError::BadIntent(
                                "approval remember labels must be distinct from approve/reject"
                                    .into(),
                            ));
                        }
                    }
                    if expected != option_labels {
                        return Err(UserQuestionError::BadIntent(
                            "approval intent labels must cover exactly the offered options".into(),
                        ));
                    }
                }
            }
        }
    }
    Ok(())
}

/// Validates that `answer` names every question id in `questions` exactly once.
pub fn validate_answer_batch(
    questions: &[AskUserQuestionItem],
    answer: &AskUserQuestionAnswer,
) -> Result<(), UserQuestionError> {
    let expected: HashSet<&str> = questions.iter().map(|q| q.id.as_str()).collect();
    let mut seen = HashSet::new();
    for item in &answer.answers {
        if !expected.contains(item.id.as_str()) {
            return Err(UserQuestionError::BadAnswer(format!(
                "unknown question id '{}'",
                item.id
            )));
        }
        if !seen.insert(item.id.as_str()) {
            return Err(UserQuestionError::BadAnswer(format!(
                "duplicate answer for question id '{}'",
                item.id
            )));
        }
    }
    if seen.len() != expected.len() {
        return Err(UserQuestionError::BadAnswer(
            "answer batch must include every question id".into(),
        ));
    }
    Ok(())
}

/// Deterministically folds timed `user_question_*` events into `active` and `settled`.
#[must_use]
pub fn fold_user_questions(log: &SessionLog) -> UserQuestionProjectionView {
    let mut order: Vec<String> = Vec::new();
    let mut active_map: BTreeMap<String, PendingUserQuestion> = BTreeMap::new();
    let mut settled: Vec<SettledUserQuestion> = Vec::new();

    for ev in log.events() {
        if let Some(open) = ev.payload.get("user_question_open") {
            let call_id = open.get("call_id").and_then(|v| v.as_str()).unwrap_or("");
            if !call_id.is_empty() && !active_map.contains_key(call_id) {
                let questions = open
                    .get("questions")
                    .and_then(|v| serde_json::from_value::<Vec<AskUserQuestionItem>>(v.clone()).ok())
                    .unwrap_or_default();
                order.push(call_id.to_owned());
                active_map.insert(
                    call_id.to_owned(),
                    PendingUserQuestion {
                        call_id: call_id.to_owned(),
                        questions,
                        state: UserQuestionState::Open,
                    },
                );
            }
        }
        if let Some(cid) = ev
            .payload
            .get("user_question_pending")
            .and_then(|v| v.get("call_id"))
            .and_then(|v| v.as_str())
        {
            if let Some(q) = active_map.get_mut(cid) {
                q.state = UserQuestionState::Continued;
            }
        }
        if let Some(done) = ev.payload.get("user_question_settled") {
            if let Some(cid) = done.get("call_id").and_then(|v| v.as_str()) {
                if active_map.remove(cid).is_some() {
                    let answers = done
                        .get("answers")
                        .and_then(|v| {
                            serde_json::from_value::<Vec<AskUserQuestionAnswerItem>>(v.clone()).ok()
                        })
                        .unwrap_or_default();
                    settled.push(SettledUserQuestion {
                        call_id: cid.to_owned(),
                        answers,
                    });
                }
            }
        }
    }

    let active = order
        .into_iter()
        .filter_map(|id| active_map.remove(&id))
        .collect();
    UserQuestionProjectionView { active, settled }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::SessionEventKind;
    use serde_json::json;
    use uuid::Uuid;

    #[test]
    fn validates_approval_and_plan_review_intents() {
        let approval_item = AskUserQuestionItem {
            id: "q1".into(),
            question: "Allow write?".into(),
            detail: Some("Writes config.toml".into()),
            header: None,
            options: vec![
                AskUserQuestionOption {
                    label: "Approve".into(),
                    description: None,
                },
                AskUserQuestionOption {
                    label: "Reject".into(),
                    description: None,
                },
            ],
            multi_select: false,
            intent: Some(AskUserQuestionIntent::Approval {
                approve: "Approve".into(),
                reject: "Reject".into(),
                remember: None,
            }),
        };
        assert!(validate_question_request(std::slice::from_ref(&approval_item), None, false).is_ok());
        assert!(matches!(
            validate_question_request(&[approval_item], Some(5000), false),
            Err(UserQuestionError::BadIntent(_))
        ));
    }

    #[test]
    fn validates_answer_batch_and_folds_timed_projection() {
        let mut log = SessionLog::new(Uuid::nil());
        let q = AskUserQuestionItem {
            id: "q1".into(),
            question: "Ship?".into(),
            detail: None,
            header: None,
            options: vec![AskUserQuestionOption {
                label: "Yes".into(),
                description: None,
            }],
            multi_select: false,
            intent: None,
        };
        assert!(validate_answer_batch(
            std::slice::from_ref(&q),
            &AskUserQuestionAnswer { answers: vec![] }
        )
        .is_err());

        log.append(
            0,
            0,
            "u1",
            SessionEventKind::SystemMessage,
            1,
            json!({ "user_question_open": { "call_id": "call-1", "questions": [q] } }),
        );
        log.append(
            0,
            1,
            "u2",
            SessionEventKind::SystemMessage,
            2,
            json!({ "user_question_pending": { "call_id": "call-1" } }),
        );
        let mid = fold_user_questions(&log);
        assert_eq!(mid.active.len(), 1);
        assert_eq!(mid.active[0].state, UserQuestionState::Continued);

        log.append(
            0,
            2,
            "u3",
            SessionEventKind::SystemMessage,
            3,
            json!({
                "user_question_settled": {
                    "call_id": "call-1",
                    "answers": [{ "id": "q1", "selected": ["Yes"] }]
                }
            }),
        );
        let end = fold_user_questions(&log);
        assert!(end.active.is_empty());
        assert_eq!(end.settled.len(), 1);
        assert_eq!(end.settled[0].call_id, "call-1");
    }
}
