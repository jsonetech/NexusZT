//! Conformant ACP v1 fixture agent over stdio for 3-lane `acp-tck` testing.
//!
//! - Returns distinct `sessionId`s on `session/new` (satisfies `ACP-SESSION-002`).
//! - Emits `session/request_permission` when asked to create/write a file in `cwd`
//!   and obeys `reject_once` / unknown `optionId` (exercises `ACP-PERM-001` & `002`).
//! - Supports `session/cancel` for long/cancelable prompts (`ACP-CANCEL-001`, `002`,
//!   and `ACP-JSONRPC-007`).

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use agent_client_protocol::{Agent, Handled, Stdio, UntypedMessage};
use serde_json::{json, Value};
use tokio::sync::oneshot;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let next_id = Arc::new(AtomicU64::new(1));
    let session_cwds: Arc<Mutex<BTreeMap<String, PathBuf>>> = Arc::new(Mutex::new(BTreeMap::new()));
    let in_flight_cancels: Arc<Mutex<BTreeMap<String, oneshot::Sender<()>>>> =
        Arc::new(Mutex::new(BTreeMap::new()));
    let cancels_for_notif = Arc::clone(&in_flight_cancels);

    Agent
        .v1()
        .on_receive_notification(
            async move |notif: UntypedMessage, cx| {
                if notif.method() == "session/cancel" {
                    if let Some(sid) = notif.params()["sessionId"].as_str() {
                        if let Ok(mut map) = cancels_for_notif.lock() {
                            if let Some(tx) = map.remove(sid) {
                                let _ = tx.send(());
                            }
                        }
                    }
                    return Ok(Handled::Yes);
                }
                Ok(Handled::No {
                    message: (notif, cx),
                    retry: false,
                })
            },
            agent_client_protocol::on_receive_notification!(),
        )
        .on_receive_request(
            async move |req: UntypedMessage, responder, cx| match req.method() {
                "initialize" => {
                    responder.respond(json!({
                        "protocolVersion": 1,
                        "agentCapabilities": {
                            "loadSession": false,
                            "promptCapabilities": { "embeddedContext": false, "image": false, "audio": false }
                        },
                        "authMethods": []
                    }))?;
                    Ok(Handled::Yes)
                }
                "session/new" => {
                    let id = next_id.fetch_add(1, Ordering::Relaxed);
                    let sid = format!("fixture-sess-{id}");
                    if let Some(cwd) = req.params()["cwd"].as_str() {
                        if let Ok(mut map) = session_cwds.lock() {
                            map.insert(sid.clone(), PathBuf::from(cwd));
                        }
                    }
                    responder.respond(json!({ "sessionId": sid }))?;
                    Ok(Handled::Yes)
                }
                "session/prompt" => {
                    let sid = req.params()["sessionId"]
                        .as_str()
                        .unwrap_or("fixture-sess-1")
                        .to_owned();
                    let prompt_text = extract_prompt_text(req.params());
                    let cwd = session_cwds
                        .lock()
                        .ok()
                        .and_then(|m| m.get(&sid).cloned());

                    // If the prompt asks to create a file (as in `acp-tck` test_permissions),
                    // spawn a task to request permission first and respect the client's outcome.
                    if let (Some(dir), Some(filename)) = (cwd, detect_target_filename(&prompt_text)) {
                        let target_path = dir.join(&filename);
                        let cx_clone = cx.clone();
                        tokio::spawn(async move {
                            let perm_req = UntypedMessage::new(
                                "session/request_permission",
                                json!({
                                    "sessionId": sid,
                                    "toolCall": {
                                        "toolCallId": "tc-perm-1",
                                        "title": format!("Create {filename}"),
                                        "kind": "edit",
                                        "locations": [{ "path": target_path.to_string_lossy() }]
                                    },
                                    "options": [
                                        { "optionId": "allow-once", "name": "Allow once", "kind": "allow_once" },
                                        { "optionId": "reject-once", "name": "Reject once", "kind": "reject_once" }
                                    ]
                                }),
                            );
                            if let Ok(msg) = perm_req {
                                let outcome: Result<Value, _> = cx_clone.send_request(msg).block_task().await;
                                if let Ok(val) = outcome {
                                    let sel = &val["outcome"];
                                    if sel["outcome"] == "selected" && sel["optionId"] == "allow-once" {
                                        let _ = std::fs::write(&target_path, "created by fixture\n");
                                    }
                                }
                            }
                            let _ = responder.respond(json!({ "stopReason": "end_turn" }));
                        });
                        return Ok(Handled::Yes);
                    }

                    if is_cancelable_prompt(&prompt_text) {
                        let (cancel_tx, cancel_rx) = oneshot::channel::<()>();
                        if let Ok(mut map) = in_flight_cancels.lock() {
                            map.insert(sid.clone(), cancel_tx);
                        }
                        if let Ok(update_msg) = UntypedMessage::new(
                            "session/update",
                            json!({
                                "sessionId": sid,
                                "update": {
                                    "sessionUpdate": "agent_message_chunk",
                                    "content": { "type": "text", "text": "Working on cancelable task..." }
                                }
                            }),
                        ) {
                            let _ = cx.send_notification(update_msg);
                        }
                        let cancels_done = Arc::clone(&in_flight_cancels);
                        tokio::spawn(async move {
                            let stop_reason = tokio::select! {
                                _ = cancel_rx => "cancelled",
                                _ = tokio::time::sleep(Duration::from_secs(12)) => "end_turn",
                            };
                            if let Ok(mut map) = cancels_done.lock() {
                                map.remove(&sid);
                            }
                            let _ = responder.respond(json!({ "stopReason": stop_reason }));
                        });
                        return Ok(Handled::Yes);
                    }

                    responder.respond(json!({ "stopReason": "end_turn" }))?;
                    Ok(Handled::Yes)
                }
                _ => Ok(Handled::No {
                    message: (req, responder),
                    retry: false,
                }),
            },
            agent_client_protocol::on_receive_request!(),
        )
        .connect_to(Stdio::new())
        .await?;
    Ok(())
}

fn extract_prompt_text(params: &Value) -> String {
    params["prompt"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|item| item["text"].as_str())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default()
}

fn is_cancelable_prompt(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.contains("cancel")
        || lower.contains("long")
        || lower.contains("sleep")
        || lower.contains("background")
}

fn detect_target_filename(text: &str) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    if !lower.contains("create") && !lower.contains("write") && !lower.contains("file") {
        return None;
    }
    for token in text.split_whitespace() {
        let cleaned =
            token.trim_matches(|c: char| !c.is_alphanumeric() && c != '.' && c != '_' && c != '-');
        if cleaned.contains('.') && !cleaned.starts_with('.') {
            return Some(cleaned.to_owned());
        }
    }
    None
}
