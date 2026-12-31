use nx_runtime::{declared_base_posture, posture_receipt_input, probe_runtime_posture, AGENT_VERSION};
use serde_json::json;

#[test]
fn posture_receipt_input_preserves_probe_evidence_without_mutation() {
    let report = probe_runtime_posture(declared_base_posture());
    let evidence = json!({"projector_lag": 3, "source": "unit-test"});
    let input = posture_receipt_input(
        &report,
        "sess-lag-1",
        "linux",
        Some(&evidence),
        AGENT_VERSION,
    );
    assert_eq!(input.session_id, "sess-lag-1");
    assert_eq!(input.platform, "linux");
    assert_eq!(input.probe_evidence, Some(&evidence));
    assert_eq!(input.agent_version, AGENT_VERSION);
    assert_eq!(input.host_is_nested, Some(report.host_is_nested));
}
