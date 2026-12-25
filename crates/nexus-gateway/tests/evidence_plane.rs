use std::collections::BTreeMap;

use nexus_acp::receipt::{compliance_verify, evidence_plane_default_map, ReceiptKind};
use nexus_gateway::evidence::{
    evaluate_within_envelope, sqlite_store::evidence_store_path, validate_decision_context,
    validate_system_record, AiSystemRecord, Art6_3Assessment, ChangeEnvelopePayload,
    ChangeEnvelopeRecord, DecisionContext, EvidenceRetentionPolicy, EvidenceStore,
    ExemptionCondition, IndexedProtocolEvent, OperatorRole, OversightItem, OversightState,
    ProtocolKind, RetentionClass, RiskTier, SqliteEvidenceStore, StackComponent, SystemFilter,
    TestReportPayload, TestReportRecord,
};
use tempfile::TempDir;

fn sample_system(id: &str, version: &str, tier: RiskTier) -> AiSystemRecord {
    AiSystemRecord {
        system_id: id.to_owned(),
        version: version.to_owned(),
        name: "Credit Scoring Stack".to_owned(),
        intended_purpose: "Assess consumer creditworthiness".to_owned(),
        role: OperatorRole::Provider,
        risk_tier: tier,
        assessment_6_3: Some(Art6_3Assessment {
            annex_iii_point: Some("5(b)".to_owned()),
            performs_profiling: true,
            exemption: ExemptionCondition::None,
            material_influence_note: "Outputs credit recommendation".to_owned(),
            design_controls: vec!["human_override".to_owned()],
            reeval_triggers: vec!["feature_change".to_owned()],
            assessed_by: "compliance-lead".to_owned(),
            assessed_at_unix: 1_766_680_000,
        }),
        components: vec![
            StackComponent {
                component_id: "mcp-scoring".to_owned(),
                protocol: ProtocolKind::Mcp,
                vendor: "internal".to_owned(),
                version: "1.2.0".to_owned(),
                endpoint_digest: "ab".repeat(32),
                agent_card_jws_sha256: None,
                contract_ref: None,
            },
            StackComponent {
                component_id: "a2a-fraud".to_owned(),
                protocol: ProtocolKind::A2a,
                vendor: "partner-x".to_owned(),
                version: "2.0.0".to_owned(),
                endpoint_digest: "cd".repeat(32),
                agent_card_jws_sha256: Some("ef".repeat(32)),
                contract_ref: Some("art25-ref-1".to_owned()),
            },
        ],
        data_flows: vec![],
        affected_persons: vec!["credit_applicants".to_owned()],
        retention_class: RetentionClass::TenYears,
        blocked_deploy: false,
        receipt_id: Some("11".repeat(32)),
        updated_at_unix: 1_766_680_000,
    }
}

#[test]
fn art_6_3_profiling_excludes_exemption() {
    let mut sys = sample_system("sys-1", "1.0.0", RiskTier::HighRiskAnnexIII);
    sys.assessment_6_3.as_mut().unwrap().exemption = ExemptionCondition::NarrowProceduralTask6_3a;
    assert!(validate_system_record(&sys).is_err());

    sys.assessment_6_3.as_mut().unwrap().performs_profiling = false;
    assert!(validate_system_record(&sys).is_ok());
}

#[test]
fn decision_context_enforces_basis_point_bounds() {
    let ok_ctx = DecisionContext {
        available_tool_count: 12,
        available_tools_sha256: "aa".repeat(32),
        selected_tool: Some("score".to_owned()),
        model_id: Some("m1".to_owned()),
        model_version: Some("v2".to_owned()),
        prompt_sha256: None,
        constraint_ids: vec!["C1".to_owned()],
        confidence_bps: Some(9_500),
    };
    assert!(validate_decision_context(&ok_ctx).is_ok());
    let mut bad_ctx = ok_ctx;
    bad_ctx.confidence_bps = Some(10_001);
    assert!(validate_decision_context(&bad_ctx).is_err());
}

#[test]
fn sqlite_store_covers_inventory_correlation_oversight_annex4_and_retention() {
    let dir = TempDir::new().unwrap();
    let store = SqliteEvidenceStore::open(evidence_store_path(dir.path())).unwrap();

    // Inventory versioning + prohibited block
    let v1 = sample_system("credit-agent", "1.0.0", RiskTier::HighRiskAnnexIII);
    store.upsert_system(&v1).unwrap();
    let mut v2 = sample_system("credit-agent", "1.1.0", RiskTier::Prohibited);
    v2.updated_at_unix = 1_766_680_100;
    store.upsert_system(&v2).unwrap();
    assert_eq!(store.list_system_versions("credit-agent").unwrap().len(), 2);
    let latest = store.get_system("credit-agent").unwrap().unwrap();
    assert_eq!(latest.version, "1.1.0");
    assert_eq!(
        store
            .list_systems(&SystemFilter {
                risk_tier: Some(RiskTier::Prohibited),
                role: None
            })
            .unwrap()
            .len(),
        1
    );

    // Correlation across MCP + A2A + AG-UI
    for (idx, (proto, ev_type)) in [
        ("ag_ui", "agui.run_started"),
        ("mcp", "mcp.tool_call"),
        ("a2a", "a2a.task_completed"),
    ]
    .iter()
    .enumerate()
    {
        store
            .index_protocol_event(&IndexedProtocolEvent {
                receipt_id: format!("{idx:064x}"),
                system_id: "credit-agent".to_owned(),
                system_version: "1.0.0".to_owned(),
                correlation_id: "corr-42".to_owned(),
                trace_id: Some("trace-xyz".to_owned()),
                parent_event_id: None,
                protocol: (*proto).to_owned(),
                event_type: (*ev_type).to_owned(),
                outcome: "ok".to_owned(),
                seq: idx as u64,
                occurred_at_unix: 1_766_680_000 + idx as u64,
            })
            .unwrap();
    }
    let timeline = store.query_by_correlation("corr-42").unwrap();
    assert_eq!(timeline.len(), 3);
    assert_eq!(timeline[0].protocol, "ag_ui");
    assert_eq!(timeline[2].protocol, "a2a");

    // Art. 14 oversight queue + expiration + metrics
    let item = OversightItem {
        interrupt_id: "int-1".to_owned(),
        thread_id: "thread-a".to_owned(),
        system_id: "credit-agent".to_owned(),
        correlation_id: "corr-42".to_owned(),
        trigger_receipt_id: None,
        requires_dual_control: false,
        state: OversightState::Pending,
        tool_kind: "execute".to_owned(),
        target_rel: "credit/decision".to_owned(),
        params_hash_hex: "00".repeat(32),
        dissent: None,
        policy_verdict: "ask".to_owned(),
        rule_id: "P0.human_review".to_owned(),
        agent_rationale: Some("borderline score".to_owned()),
        reviewer_note: None,
        first_reviewer: None,
        second_reviewer: None,
        decision_kind: None,
        justification: None,
        expires_at_unix: 1_766_680_500,
        created_at_unix: 1_766_680_000,
        decided_at_unix: None,
        receipt_id: None,
    };
    store.enqueue_oversight(&item).unwrap();
    assert_eq!(store.count_open_oversight_in_thread("thread-a").unwrap(), 1);
    let mut resolved = item.clone();
    resolved.state = OversightState::Resolved;
    resolved.decision_kind = Some("reject".to_owned());
    resolved.justification = Some("missing income proof".to_owned());
    resolved.decided_at_unix = Some(1_766_680_120);
    store.update_oversight(&resolved).unwrap();
    assert_eq!(store.count_open_oversight_in_thread("thread-a").unwrap(), 0);

    // Annex IV 2(f) & 2(g) drift check
    let env = ChangeEnvelopePayload {
        system_id: "credit-agent".to_owned(),
        system_version: "1.0.0".to_owned(),
        envelope_id: "env-monthly".to_owned(),
        change_type: "scheduled_retraining".to_owned(),
        trigger_rule: "every_30d".to_owned(),
        baseline_metric_bps: 9_000,
        allowed_metric_delta_bps: 200,
        rollback_threshold_bps: 500,
        allowed_mutations: vec!["weights_only".to_owned()],
        effective_from_unix: 1_766_680_000,
        approved_by: "ml-lead".to_owned(),
        supersedes_receipt_id: None,
    };
    assert!(evaluate_within_envelope(
        &env,
        &BTreeMap::from([("f1".to_owned(), 9_150)])
    ));
    assert!(!evaluate_within_envelope(
        &env,
        &BTreeMap::from([("f1".to_owned(), 8_500)])
    ));
    store
        .record_change_envelope(&ChangeEnvelopeRecord {
            receipt_id: "22".repeat(32),
            payload: env,
            created_at_unix: 1_766_680_000,
        })
        .unwrap();
    store
        .record_test_report(&TestReportRecord {
            receipt_id: "33".repeat(32),
            payload: TestReportPayload {
                system_id: "credit-agent".to_owned(),
                system_version: "1.0.0".to_owned(),
                envelope_id: Some("env-monthly".to_owned()),
                suite_id: "reg-suite-v1".to_owned(),
                dataset_sha256: "44".repeat(32),
                dataset_datasheet_sha256: None,
                metrics_bps: BTreeMap::from([("f1".to_owned(), 8_500)]),
                bias_check_passed: true,
                robustness_check_passed: true,
                within_envelope: Some(false),
                responsible_person: "qa-lead".to_owned(),
                executed_at_unix: 1_766_680_200,
                artifact_sha256: "55".repeat(32),
            },
        })
        .unwrap();

    // Forward-only retention policy ratchet
    let ten_yr = EvidenceRetentionPolicy {
        system_id: "credit-agent".to_owned(),
        retention_class: RetentionClass::TenYears,
        min_retain_until_unix: 2_000_000_000,
        worm_bucket_uri: Some("s3://worm-bucket/credit-agent".to_owned()),
        updated_at_unix: 1_766_680_000,
    };
    store.record_retention_policy(&ten_yr).unwrap();
    let shorter_class = EvidenceRetentionPolicy {
        retention_class: RetentionClass::SixMonths,
        ..ten_yr.clone()
    };
    assert!(store.record_retention_policy(&shorter_class).is_err());
    let shorter_ts = EvidenceRetentionPolicy {
        min_retain_until_unix: 1_900_000_000,
        ..ten_yr.clone()
    };
    assert!(store.record_retention_policy(&shorter_ts).is_err());
    let extended = EvidenceRetentionPolicy {
        min_retain_until_unix: 2_100_000_000,
        ..ten_yr
    };
    assert!(store.record_retention_policy(&extended).is_ok());

    // Metrics snapshot
    let metrics = store.metrics_snapshot(1_766_680_300).unwrap();
    assert_eq!(metrics.systems_total, 1);
    assert_eq!(metrics.systems_blocked_prohibited, 1);
    assert_eq!(metrics.protocol_events_total, 3);
    assert_eq!(metrics.resolved_interrupts, 1);
    assert_eq!(metrics.overridden_interrupts, 1);
    assert_eq!(metrics.override_rate_bps, 10_000);
    assert_eq!(metrics.out_of_envelope_tests, 1);

    // Compliance map covers all new ReceiptKind codes 8..=13
    let map = evidence_plane_default_map();
    for kind in [
        ReceiptKind::InventoryEntry,
        ReceiptKind::ProtocolEvent,
        ReceiptKind::HumanOversight,
        ReceiptKind::TestReport,
        ReceiptKind::ChangeEnvelope,
        ReceiptKind::RetentionSeal,
    ] {
        assert!(compliance_verify(kind, &map).is_ok(), "{kind:?}");
    }
}
