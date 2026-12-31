// SPDX-License-Identifier: Apache-2.0
//! Persistence, WAL, foreign-key, and reopen tests for `SqliteStore`.

use nexus_artex_core::{CapabilityPayload, CapabilityStatus, EdgeRel, FactSubtype, NodeKind};
use nexus_artex_store::{
    ArtexAsset, ArtexBudget, ArtexBudgetCharge, ArtexCapability, ArtexEdge, ArtexExchange,
    ArtexExploration, ArtexFact, ArtexFinding, ArtexFindingTraffic, ArtexGoal, ArtexIntent,
    ArtexInterceptPending, ArtexInterceptRule, ArtexLesson, ArtexNode, ArtexReceiptAnchor,
    ArtexSession, ArtexTask, ArtexUser, AssetStore, BudgetStore, CapabilityStore, EdgeStore,
    ExchangeStore, ExplorationStore, FactStore, FindingStore, FindingTrafficStore, GoalStore,
    IntentStore, InterceptPendingStore, InterceptRuleStore, LessonStore, NodeStore,
    ReceiptAnchorStore, SessionStore, SqliteStore, TaskStore, UserStore,
};
use tempfile::TempDir;
use uuid::Uuid;

#[tokio::test]
async fn sqlite_store_persists_across_reopen_and_enforces_fks() {
    let tmp = TempDir::new().unwrap();
    let db_path = tmp.path().join("artex.sqlite3");
    let db_str = db_path.to_str().unwrap();

    let task_id = Uuid::new_v4();
    let goal_id = Uuid::new_v4();
    let exp_id = Uuid::new_v4();
    let node_id = Uuid::new_v4();
    let target_node_id = Uuid::new_v4();
    let edge_id = Uuid::new_v4();
    let intent_id = Uuid::new_v4();
    let fact_id = Uuid::new_v4();
    let asset_id = Uuid::new_v4();
    let cap_id = Uuid::new_v4();
    let rule_id = Uuid::new_v4();
    let pending_id = Uuid::new_v4();
    let budget_id = Uuid::new_v4();
    let charge_id = Uuid::new_v4();
    let lesson_id = Uuid::new_v4();
    let anchor_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();
    let session_id = Uuid::new_v4();
    let finding_id = Uuid::new_v4();
    let receipt_id = Uuid::new_v4();
    let binding_id = Uuid::new_v4();
    let exchange_id = Uuid::new_v4();

    {
        let store = SqliteStore::new(db_str).unwrap();
        assert_eq!(store.schema_version().unwrap(), 3);

        let task = ArtexTask {
            id: task_id,
            goal: "audit auth".into(),
            scope: "example.com".into(),
            created_at: 100,
            updated_at: 100,
            status: "open".into(),
        };
        store.create_task(&task).await.unwrap();

        let goal = ArtexGoal {
            id: goal_id,
            task_id,
            text: "check jwt".into(),
            vuln_class: Some("auth".into()),
        };
        store.create_goal(&goal).await.unwrap();

        let exp = ArtexExploration {
            id: exp_id,
            task_id,
            root_node_id: Some(node_id),
        };
        store.create_exploration(&exp).await.unwrap();

        let node = ArtexNode {
            id: node_id,
            exploration_id: exp_id,
            kind: NodeKind::Goal,
            state: "active".into(),
            payload: serde_json::json!({"note": "root"}),
            fact_subtype: Some(FactSubtype::Hypothesis),
        };
        store.create_node(&node).await.unwrap();

        let edge = ArtexEdge {
            id: edge_id,
            exploration_id: exp_id,
            rel: EdgeRel::Spawns,
            source_id: node_id,
            target_id: target_node_id,
            payload: serde_json::json!({"weight": 1}),
        };
        store.create_edge(&edge).await.unwrap();

        let intent = ArtexIntent {
            id: intent_id,
            exploration_id: exp_id,
            goal_text: "probe login endpoint".into(),
            status: "open".into(),
        };
        store.create_intent(&intent).await.unwrap();

        let fact = ArtexFact {
            id: fact_id,
            exploration_id: exp_id,
            intent_id: Some(intent_id),
            subtype: Some(FactSubtype::Hypothesis),
            payload: serde_json::json!({"status": 200}),
        };
        store.create_fact(&fact).await.unwrap();

        let asset = ArtexAsset {
            id: asset_id,
            task_id,
            kind: "host".into(),
            value: "api.example.com".into(),
        };
        store.create_asset(&asset).await.unwrap();

        let exchange = ArtexExchange {
            id: exchange_id,
            task_id,
            request_hash: "req-abc".into(),
            response_hash: "resp-xyz".into(),
            timestamp: 1234,
        };
        store.create_exchange(&exchange).await.unwrap();

        let cap = ArtexCapability {
            id: cap_id,
            task_id,
            payload: CapabilityPayload {
                verb: "read_enrolment".into(),
                object: "ca".into(),
                holder: "alice".into(),
                status: CapabilityStatus::Held,
                evidence: "fact:1".into(),
                verified: true,
                ..CapabilityPayload::default()
            },
        };
        store.create_capability(&cap).await.unwrap();

        let rule = ArtexInterceptRule {
            id: rule_id,
            task_id,
            priority: 10,
            action: "ask".into(),
            subject: "tool:Bash".into(),
            context: serde_json::json!({"env": "prod"}),
        };
        store.create_rule(&rule).await.unwrap();

        let pending = ArtexInterceptPending {
            id: pending_id,
            rule_id,
            call_id: "call-1".into(),
            decision: None,
        };
        store.create_pending(&pending).await.unwrap();
        store
            .decide_pending(pending_id, "approved".into())
            .await
            .unwrap();
        assert!(store
            .decide_pending(Uuid::new_v4(), "denied".into())
            .await
            .is_err());

        let budget = ArtexBudget {
            id: budget_id,
            task_id,
            tokens: 100_000,
            turns: 50,
            cost_micros: 5_000_000,
        };
        store.create_budget(&budget).await.unwrap();
        store
            .charge_budget(&ArtexBudgetCharge {
                id: charge_id,
                budget_id,
                tokens: 1_200,
                turns: 1,
                cost_micros: 50_000,
                charged_at: 2000,
            })
            .await
            .unwrap();

        store
            .create_lesson(&ArtexLesson {
                id: lesson_id,
                task_id,
                title: "always validate aud".into(),
                content: "jwt aud check prevents cross-service replay".into(),
            })
            .await
            .unwrap();

        store
            .create_anchor(&ArtexReceiptAnchor {
                id: anchor_id,
                task_id,
                receipt_hash: "abc123".into(),
                anchor_ref: "acp-anchor:1:deadbeef".into(),
            })
            .await
            .unwrap();

        store
            .create_user(&ArtexUser {
                id: user_id,
                name: "operator".into(),
                email: Some("op@example.com".into()),
            })
            .await
            .unwrap();

        store
            .create_session(&ArtexSession {
                id: session_id,
                user_id,
                task_id: Some(task_id),
                created_at: 3000,
            })
            .await
            .unwrap();

        let finding = ArtexFinding {
            id: finding_id,
            task_id,
            title: "weak secret".into(),
            severity: "high".into(),
            status: "open".into(),
            receipt_id: Some(receipt_id),
        };
        store.create_finding(&finding).await.unwrap();

        let binding = ArtexFindingTraffic {
            id: binding_id,
            finding_id,
            exchange_id,
        };
        store.create_finding_traffic(&binding).await.unwrap();

        // Foreign key enforcement rejects orphan rows referencing nonexistent task / exploration.
        let orphan = ArtexFinding {
            id: Uuid::new_v4(),
            task_id: Uuid::new_v4(),
            title: "orphan".into(),
            severity: "low".into(),
            status: "open".into(),
            receipt_id: None,
        };
        assert!(store.create_finding(&orphan).await.is_err());

        let orphan_node = ArtexNode {
            id: Uuid::new_v4(),
            exploration_id: Uuid::new_v4(),
            kind: NodeKind::Goal,
            state: "open".into(),
            payload: serde_json::json!({}),
            fact_subtype: None,
        };
        assert!(store.create_node(&orphan_node).await.is_err());
    }

    // Reopen the same file and verify durable persistence + idempotent migration.
    let reopened = SqliteStore::new(db_str).unwrap();
    assert_eq!(reopened.schema_version().unwrap(), 3);

    let got_task = reopened.get_task(task_id).await.unwrap().unwrap();
    assert_eq!(got_task.goal, "audit auth");
    assert_eq!(
        reopened.list_goals_for_task(task_id).await.unwrap().len(),
        1
    );

    let got_exp = reopened.get_exploration(exp_id).await.unwrap().unwrap();
    assert_eq!(got_exp.root_node_id, Some(node_id));

    let got_node = reopened.get_node(node_id).await.unwrap().unwrap();
    assert_eq!(got_node.state, "active");
    assert_eq!(
        reopened
            .list_nodes_for_exploration(exp_id)
            .await
            .unwrap()
            .len(),
        1
    );

    let got_edge = reopened.get_edge(edge_id).await.unwrap().unwrap();
    assert_eq!(got_edge.target_id, target_node_id);
    assert_eq!(
        reopened
            .list_edges_for_exploration(exp_id)
            .await
            .unwrap()
            .len(),
        1
    );

    let got_intent = reopened.get_intent(intent_id).await.unwrap().unwrap();
    assert_eq!(got_intent.goal_text, "probe login endpoint");
    assert_eq!(
        reopened
            .list_intents_for_exploration(exp_id)
            .await
            .unwrap()
            .len(),
        1
    );

    let got_fact = reopened.get_fact(fact_id).await.unwrap().unwrap();
    assert_eq!(got_fact.intent_id, Some(intent_id));
    assert_eq!(
        reopened
            .list_facts_for_exploration(exp_id)
            .await
            .unwrap()
            .len(),
        1
    );

    let assets = reopened.list_assets_for_task(task_id).await.unwrap();
    assert_eq!(assets.len(), 1);
    assert_eq!(assets[0].value, "api.example.com");

    let got_ex = reopened.get_exchange(exchange_id).await.unwrap().unwrap();
    assert_eq!(got_ex.request_hash, "req-abc");
    assert_eq!(got_ex.timestamp, 1234);

    let caps = reopened.list_capabilities_for_task(task_id).await.unwrap();
    assert_eq!(caps.len(), 1);
    assert_eq!(caps[0].payload.verb, "read_enrolment");
    assert!(caps[0].payload.verified);

    let rules = reopened.list_rules_for_task(task_id).await.unwrap();
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].subject, "tool:Bash");

    let got_pending = reopened.get_pending(pending_id).await.unwrap().unwrap();
    assert_eq!(got_pending.decision.as_deref(), Some("approved"));

    let got_budget = reopened.get_budget(budget_id).await.unwrap().unwrap();
    assert_eq!(got_budget.tokens, 100_000);

    let lessons = reopened.list_lessons_for_task(task_id).await.unwrap();
    assert_eq!(lessons.len(), 1);

    let got_anchor = reopened
        .get_anchor_for_task(task_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(got_anchor.anchor_ref, "acp-anchor:1:deadbeef");

    let got_user = reopened.get_user(user_id).await.unwrap().unwrap();
    assert_eq!(got_user.name, "operator");

    let got_session = reopened.get_session(session_id).await.unwrap().unwrap();
    assert_eq!(got_session.user_id, user_id);

    let got_finding = reopened.get_finding(finding_id).await.unwrap().unwrap();
    assert_eq!(got_finding.receipt_id, Some(receipt_id));
    assert_eq!(
        reopened
            .list_traffic_for_finding(finding_id)
            .await
            .unwrap()
            .len(),
        1
    );
}
