// SPDX-License-Identifier: Apache-2.0
//! Phase I — Invariant I6 adversarial test for `nexus-artex-finding`.
//!
//! Proves that `bind_for_task` and `bind_better_for_task` strictly reject
//! cross-task exchange bindings (task A finding bound to task B traffic).

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

use nexus_artex_finding::{
    FindingError, FindingManager, FindingResult, FindingSeverity, FindingStorePort,
    NoopFindingAnchor,
};
use nexus_artex_store::{ArtexFinding, ArtexFindingTraffic};
use nexus_artex_traffic::{CaptureContext, MemoryTrafficStore, RecordingProxy};
use uuid::Uuid;

#[derive(Default)]
struct InMemoryFindingStore {
    findings: Mutex<BTreeMap<Uuid, ArtexFinding>>,
    bindings: Mutex<BTreeMap<Uuid, ArtexFindingTraffic>>,
}

impl FindingStorePort for InMemoryFindingStore {
    fn create_finding<'a>(
        &'a self,
        finding: &'a ArtexFinding,
    ) -> Pin<Box<dyn Future<Output = FindingResult<Uuid>> + Send + 'a>> {
        let f = finding.clone();
        self.findings.lock().unwrap().insert(f.id, f.clone());
        Box::pin(async move { Ok(f.id) })
    }

    fn get_finding<'a>(
        &'a self,
        id: Uuid,
    ) -> Pin<Box<dyn Future<Output = FindingResult<Option<ArtexFinding>>> + Send + 'a>> {
        let got = self.findings.lock().unwrap().get(&id).cloned();
        Box::pin(async move { Ok(got) })
    }

    fn list_findings_for_task<'a>(
        &'a self,
        task_id: Uuid,
    ) -> Pin<Box<dyn Future<Output = FindingResult<Vec<ArtexFinding>>> + Send + 'a>> {
        let list: Vec<ArtexFinding> = self
            .findings
            .lock()
            .unwrap()
            .values()
            .filter(|f| f.task_id == task_id)
            .cloned()
            .collect();
        Box::pin(async move { Ok(list) })
    }

    fn update_finding<'a>(
        &'a self,
        finding: &'a ArtexFinding,
    ) -> Pin<Box<dyn Future<Output = FindingResult<()>> + Send + 'a>> {
        let f = finding.clone();
        self.findings.lock().unwrap().insert(f.id, f);
        Box::pin(async move { Ok(()) })
    }

    fn bind_traffic<'a>(
        &'a self,
        binding: &'a ArtexFindingTraffic,
    ) -> Pin<Box<dyn Future<Output = FindingResult<Uuid>> + Send + 'a>> {
        let b = binding.clone();
        self.bindings.lock().unwrap().insert(b.id, b.clone());
        Box::pin(async move { Ok(b.id) })
    }

    fn list_traffic_for_finding<'a>(
        &'a self,
        finding_id: Uuid,
    ) -> Pin<Box<dyn Future<Output = FindingResult<Vec<ArtexFindingTraffic>>> + Send + 'a>> {
        let list: Vec<ArtexFindingTraffic> = self
            .bindings
            .lock()
            .unwrap()
            .values()
            .filter(|b| b.finding_id == finding_id)
            .cloned()
            .collect();
        Box::pin(async move { Ok(list) })
    }
}

#[tokio::test]
async fn i6_rejects_cross_task_traffic_binding() {
    let fstore = Arc::new(InMemoryFindingStore::default());
    let traffic_store = Arc::new(MemoryTrafficStore::new());
    let proxy = RecordingProxy::new(traffic_store.clone(), CaptureContext::new(None, None));
    let anchor = Arc::new(NoopFindingAnchor);
    let mgr = FindingManager::new(fstore, traffic_store, anchor);

    let task_a = Uuid::new_v4();
    let task_b = Uuid::new_v4();

    let finding_a = mgr
        .record_finding(task_a, "SQLi".into(), "desc".into(), FindingSeverity::High)
        .await
        .unwrap();

    let ex_a = proxy
        .record_exchange(task_a, "req-a".into(), "res-a".into())
        .await
        .unwrap();
    let ex_b = proxy
        .record_exchange(task_b, "req-b".into(), "res-b".into())
        .await
        .unwrap();

    // Same-task binding succeeds.
    assert!(mgr.bind_for_task(finding_a, ex_a.id).await.is_ok());

    // Cross-task binding MUST fail closed.
    let err = mgr.bind_for_task(finding_a, ex_b.id).await.unwrap_err();
    assert!(matches!(err, FindingError::InvalidFinding(_)));

    let err2 = mgr
        .bind_better_for_task(finding_a, ex_b.id)
        .await
        .unwrap_err();
    assert!(matches!(err2, FindingError::InvalidFinding(_)));
}
