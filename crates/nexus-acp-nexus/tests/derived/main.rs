// SPDX-License-Identifier: Apache-2.0
//! Derived tests for `nexus-acp-nexus` (§11.5): receipt sink safety.

use nexus_acp_nexus::FileReceiptSink;

#[test]
fn file_receipt_sink_constructs_with_temp_path() {
    let path = std::env::temp_dir().join(format!(
        "nexus-derived-sink-{}.jsonl",
        std::process::id()
    ));
    let _sink = FileReceiptSink::new(&path);
    let _ = std::fs::remove_file(path);
}
