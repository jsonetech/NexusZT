//! The bundle export's anchor accounting: a failed publication increments
//! `anchor_pending_total` exactly once, a successful one does not.
//!
//! One test in this binary on purpose: the counter is process-wide, so a
//! second concurrent test would make the exact count unprovable.

use std::path::PathBuf;

use nexus_acp::spi::{AnchorReceipt, Checkpoint};
use nexus_gateway::anchor::anchor_pending_counter;
use nexus_gateway::bundle::{export_bundle, CheckpointPublisher, ReceiptSelection};

mod common;

/// A publisher answering a fixed result for the checkpoint it is given.
struct Publisher {
    outcome: Result<AnchorReceipt, String>,
}

impl CheckpointPublisher for Publisher {
    fn anchor_checkpoint(
        &mut self,
        _log_id: &str,
        checkpoint: &Checkpoint,
    ) -> Result<AnchorReceipt, String> {
        self.outcome.clone().map(|mut receipt| {
            receipt.checkpoint = *checkpoint;
            receipt
        })
    }
}

fn scratch() -> PathBuf {
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or(0);
    std::env::temp_dir().join(format!(
        "nexus-bundle-export-{}-{unique}",
        std::process::id()
    ))
}

#[test]
fn a_failed_anchor_is_counted_once_and_a_successful_one_not() {
    // This test owns the process: the counter starts here.
    let registry = prometheus::Registry::new();
    let counter = anchor_pending_counter(&registry).expect("the counter registers");

    let scratch = scratch();
    let log = common::real_log(&scratch.join("state"), 3);
    let before = counter.get();

    let mut succeeding = Publisher {
        outcome: Ok(AnchorReceipt {
            checkpoint: Checkpoint {
                tree_size: 0,
                root: [0; 32],
            },
            token: vec![1, 2, 3],
        }),
    };
    let export =
        export_bundle(&log, "log", &ReceiptSelection::Last, Some(&mut succeeding)).expect("export");
    assert_eq!(export.tsa_token, Some(vec![1, 2, 3]));
    assert!(export.anchor_error.is_none());
    assert_eq!(
        counter.get(),
        before,
        "a successful publication is not counted"
    );

    // A TSA outage: every failed export increments exactly once, never more.
    for attempt in 1..=3u64 {
        let reason = format!("tsa down ({attempt})");
        let mut failing = Publisher {
            outcome: Err(reason.clone()),
        };
        let export = export_bundle(&log, "log", &ReceiptSelection::Last, Some(&mut failing))
            .expect("an anchor failure still exports");
        assert!(export.tsa_token.is_none());
        assert_eq!(export.anchor_error.as_deref(), Some(reason.as_str()));
        assert_eq!(
            counter.get(),
            before + attempt,
            "export {attempt} of the outage increments the counter exactly once"
        );
    }

    let _ = std::fs::remove_dir_all(&scratch);
}
