use nexus_acp::receipt::{compliance_verify, ComplianceMap, ReceiptKind};

#[test]
fn compliance_map_satisfies_trusted_kind() {
    let map = ComplianceMap::new("EU-AI-Act", vec![ReceiptKind::DomainAttestation]);
    assert!(map.satisfies(ReceiptKind::DomainAttestation));
    assert!(!map.satisfies(ReceiptKind::Decision));
}

#[test]
fn compliance_verify_returns_ok_for_trusted_kind() {
    let maps = vec![ComplianceMap::new(
        "EU-AI-Act",
        vec![ReceiptKind::DomainAttestation],
    )];
    assert!(compliance_verify(ReceiptKind::DomainAttestation, &maps).is_ok());
}

#[test]
fn compliance_verify_returns_err_for_untrusted_kind() {
    let maps = vec![ComplianceMap::new(
        "EU-AI-Act",
        vec![ReceiptKind::DomainAttestation],
    )];
    assert!(compliance_verify(ReceiptKind::Decision, &maps).is_err());
}
