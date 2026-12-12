//! `FileReceiptSink`: one receipt per line, durable, and robust against a torn tail.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use nexus_acp::ReceiptSink;
use nexus_acp_nexus::FileReceiptSink;

fn scratch(label: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "nexus-acp-nexus-{label}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn every_receipt_is_one_line_and_missing_directories_are_created() {
    let dir = scratch("sink");
    let path = dir.join("deep").join("receipts.jsonl");
    let sink = FileReceiptSink::new(path.clone());

    sink.append(br#"{"n":1}"#, b"sig").unwrap();
    sink.append(br#"{"n":2}"#, b"sig").unwrap();

    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "{\"n\":1}\n{\"n\":2}\n"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_torn_tail_does_not_swallow_the_next_receipt() {
    let dir = scratch("sink-torn");
    let path = dir.join("receipts.jsonl");
    let sink = FileReceiptSink::new(path.clone());
    sink.append(br#"{"n":1}"#, b"sig").unwrap();

    // The process died in the middle of writing the next receipt.
    OpenOptions::new()
        .append(true)
        .open(&path)
        .unwrap()
        .write_all(br#"{"n":"#)
        .unwrap();
    sink.append(br#"{"n":3}"#, b"sig").unwrap();

    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "{\"n\":1}\n{\"n\":\n{\"n\":3}\n",
        "the fragment stays on its own line and the new receipt starts a fresh one"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_path_that_cannot_be_written_is_a_sink_error() {
    let dir = scratch("sink-error");
    let path = dir.join("receipts.jsonl");
    // A directory where the log file should be.
    std::fs::create_dir_all(&path).unwrap();

    let err = FileReceiptSink::new(path)
        .append(b"{}", b"sig")
        .expect_err("a directory is not a log file");
    assert!(!err.0.is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}
