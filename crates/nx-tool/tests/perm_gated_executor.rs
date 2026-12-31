// SPDX-License-Identifier: Apache-2.0
//! Fail-closed tests for `PermGatedToolExecutor` (`nx-tool` + `nx-perm` → `nx-agent-core`).

use std::collections::BTreeMap;
use std::sync::Arc;

use nx_agent_core::{AgentError, ToolCall, ToolExecutor};
use nx_perm::{Action, DefaultPolicy, ModeEvaluator, Rule};
use nx_tool::{PermGatedToolExecutor, ReadTool, Registry};

#[tokio::test]
async fn perm_gated_executor_denies_by_default() {
    let mut reg = Registry::new();
    reg.register(Arc::new(ReadTool)).unwrap();

    let mut eval = ModeEvaluator::new();
    eval.set_default_policy(DefaultPolicy::Deny);

    let executor = PermGatedToolExecutor::new(Arc::new(reg), Arc::new(eval));
    let call = ToolCall {
        id: "c1".into(),
        name: "Read".into(),
        arguments: serde_json::json!({ "file_path": "Cargo.toml" }),
    };

    let err = executor.execute(&call).await.unwrap_err();
    assert!(matches!(err, AgentError::InterceptDenied(_)));
}

#[tokio::test]
async fn perm_gated_executor_enforces_deny_priority_and_unknown_tool() {
    let mut reg = Registry::new();
    reg.register(Arc::new(ReadTool)).unwrap();

    let mut eval = ModeEvaluator::new();
    eval.set_default_policy(DefaultPolicy::Deny);
    eval.add_rule(Rule::new(
        "allow-read",
        10,
        Action::Allow,
        "tool:Read",
        BTreeMap::new(),
        "allow reads",
    ));
    eval.add_rule(Rule::new(
        "deny-read",
        1,
        Action::Deny,
        "tool:Read",
        BTreeMap::new(),
        "deny overrides allow",
    ));

    let executor = PermGatedToolExecutor::new(Arc::new(reg), Arc::new(eval));
    let call = ToolCall {
        id: "c2".into(),
        name: "Read".into(),
        arguments: serde_json::json!({ "file_path": "Cargo.toml" }),
    };
    let err = executor.execute(&call).await.unwrap_err();
    assert!(matches!(err, AgentError::InterceptDenied(_)));

    // Unknown tool with Allow policy still fails closed with UnknownTool.
    let mut allow_eval = ModeEvaluator::new();
    allow_eval.set_default_policy(DefaultPolicy::Allow);
    let allow_exec = PermGatedToolExecutor::new(Arc::new(Registry::new()), Arc::new(allow_eval));
    let err2 = allow_exec.execute(&call).await.unwrap_err();
    assert!(matches!(err2, AgentError::UnknownTool(_)));
}
