//! The alert condition of a TSA outage is documented next to the counter it
//! reads: an operator who sees `anchor_pending_total` rise must find the exact
//! expression to page on, not have to derive it.

use std::path::PathBuf;

#[test]
fn the_anchor_pending_alert_expression_is_documented() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../book/src/security/receipt-integrity.md");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    // The checkout may be CRLF: the alert is matched without its line ending.
    let text = text.replace("\r\n", "\n");
    assert!(
        text.contains("anchor_pending_total"),
        "{} no longer documents the counter",
        path.display()
    );
    assert!(
        text.contains("increase(anchor_pending_total[5m]) > 0"),
        "{} no longer documents the alert expression",
        path.display()
    );
}
