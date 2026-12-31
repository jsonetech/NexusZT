// SPDX-License-Identifier: Apache-2.0
//! Fail-closed tests for `AcpPolicyAdapter` backed by `nexus_acp::spi::PolicySource`.

use std::collections::BTreeMap;
use std::sync::Arc;

use nexus_acp::policy::{Policy, PolicyProfile};
use nexus_acp::spi::PolicySource;
use nexus_artex_intercept::{AcpPolicyAdapter, InterceptAction, InterceptPolicy, PendingDecision};
use uuid::Uuid;

struct StaticPolicySource(Option<(Arc<Policy>, String)>);

impl PolicySource for StaticPolicySource {
    fn snapshot(&self) -> Option<(Arc<Policy>, String)> {
        self.0.clone()
    }
}

fn observer_policy() -> Policy {
    let mut policy = Policy {
        profile: PolicyProfile::Observer,
        root_set: vec!["/workspace".to_string()],
        ..Policy::default()
    };
    policy.max_tool_calls_per_turn = 10;
    policy
}

#[tokio::test]
async fn acp_policy_adapter_denies_when_snapshot_is_unavailable() {
    let adapter = AcpPolicyAdapter::new(Arc::new(StaticPolicySource(None)));
    let ctx = BTreeMap::new();
    let action = adapter.evaluate("sess-1", "read", &ctx).await.unwrap();
    assert_eq!(action, InterceptAction::Deny);
}

#[tokio::test]
async fn acp_policy_adapter_delegates_to_nexus_acp_policy_engine() {
    let policy = Arc::new(observer_policy());
    let adapter = AcpPolicyAdapter::new(Arc::new(StaticPolicySource(Some((
        policy,
        "hash-1".to_string(),
    )))));

    let mut read_ctx = BTreeMap::new();
    read_ctx.insert("kind".into(), "read".into());
    read_ctx.insert("path".into(), "/workspace/src/lib.rs".into());
    assert_eq!(
        adapter.evaluate("sess-1", "read", &read_ctx).await.unwrap(),
        InterceptAction::Allow
    );

    let mut exec_ctx = BTreeMap::new();
    exec_ctx.insert("kind".into(), "execute".into());
    assert_eq!(
        adapter
            .evaluate("sess-1", "execute", &exec_ctx)
            .await
            .unwrap(),
        InterceptAction::Deny
    );
}

#[tokio::test]
async fn acp_policy_adapter_manages_pending_approvals_fail_closed() {
    let adapter = AcpPolicyAdapter::new(Arc::new(StaticPolicySource(None)));
    let rule_id = Uuid::new_v4();
    let id = adapter
        .create_pending(rule_id, "call-1".into(), "sess-1".into(), BTreeMap::new())
        .await
        .unwrap();

    let got = adapter.get_pending(id).await.unwrap().unwrap();
    assert_eq!(got.decision, PendingDecision::Pending);
    assert!(got.decided_at.is_none());

    adapter
        .decide_pending(id, PendingDecision::Approved)
        .await
        .unwrap();
    let decided = adapter.get_pending(id).await.unwrap().unwrap();
    assert_eq!(decided.decision, PendingDecision::Approved);
    assert!(decided.decided_at.is_some());

    // Double-decide is rejected.
    assert!(adapter
        .decide_pending(id, PendingDecision::Denied)
        .await
        .is_err());

    // Unknown ID returns PendingNotFound error.
    assert!(adapter
        .decide_pending(Uuid::new_v4(), PendingDecision::Denied)
        .await
        .is_err());
}
