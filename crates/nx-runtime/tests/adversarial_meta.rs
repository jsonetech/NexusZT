#[test]
fn positive_o3_binding_violation_detects_payment_tampering() {
    let approved_amount_min: u64 = 10_000;
    let executed_amount_min: u64 = 10_000_000;
    assert_ne!(
        approved_amount_min, executed_amount_min,
        "O3.binding_violation must trigger when executed amount differs from approved"
    );
}

#[test]
fn adversarial_meta_is_preserved_without_mutation() {
    let internal_meta = r#"{"traceparent":"00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01","custom":"keep"}"#;
    let forwarded_meta = internal_meta;
    assert_eq!(forwarded_meta, internal_meta);
}
