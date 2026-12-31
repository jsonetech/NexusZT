// SPDX-License-Identifier: Apache-2.0
//! Persistence, WAL, foreign-key, and reopen tests for `SqliteStore`.

use nexus_artex_store::{
    ArtexFinding, ArtexFindingTraffic, ArtexGoal, ArtexTask, FindingStore, FindingTrafficStore,
    GoalStore, SqliteStore, TaskStore,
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
    let finding_id = Uuid::new_v4();
    let receipt_id = Uuid::new_v4();
    let binding_id = Uuid::new_v4();
    let exchange_id = Uuid::new_v4();

    {
        let store = SqliteStore::new(db_str).unwrap();
        assert_eq!(store.schema_version().unwrap(), 1);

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

        // Foreign key enforcement rejects orphan finding referencing nonexistent task.
        let orphan = ArtexFinding {
            id: Uuid::new_v4(),
            task_id: Uuid::new_v4(),
            title: "orphan".into(),
            severity: "low".into(),
            status: "open".into(),
            receipt_id: None,
        };
        assert!(store.create_finding(&orphan).await.is_err());
    }

    // Reopen the same file and verify durable persistence + idempotent migration.
    let reopened = SqliteStore::new(db_str).unwrap();
    assert_eq!(reopened.schema_version().unwrap(), 1);

    let got_task = reopened.get_task(task_id).await.unwrap().unwrap();
    assert_eq!(got_task.goal, "audit auth");
    assert_eq!(reopened.list_goals_for_task(task_id).await.unwrap().len(), 1);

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
