// SPDX-License-Identifier: Apache-2.0
//! Fail-closed tests for `SpiFindingAnchor` wired to `nexus_acp::spi::Anchor`
//! and `nx_receipt_format` control-character validation.

use std::sync::Arc;

use nexus_acp::spi::{Anchor, AnchorError, AnchorReceipt, Checkpoint};
use nexus_artex_finding::{
    FindingAnchor, FindingRecord, FindingSeverity, FindingStatus, SpiFindingAnchor,
};
use uuid::Uuid;

struct RecordingAnchor {
    token: Vec<u8>,
    corrupt_checkpoint: bool,
    fail: bool,
}

impl Anchor for RecordingAnchor {
    fn publish(&self, checkpoint: &Checkpoint) -> Result<AnchorReceipt, AnchorError> {
        if self.fail {
            return Err(AnchorError("tsa unavailable".into()));
        }
        let cp = if self.corrupt_checkpoint {
            Checkpoint {
                tree_size: checkpoint.tree_size + 1,
                root: checkpoint.root,
            }
        } else {
            *checkpoint
        };
        Ok(AnchorReceipt {
            checkpoint: cp,
            token: self.token.clone(),
        })
    }
}

#[tokio::test]
async fn spi_anchor_anchors_and_verifies_monotonic_checkpoints() {
    let anchor = SpiFindingAnchor::new(Arc::new(RecordingAnchor {
        token: b"rfc3161-token-v1".to_vec(),
        corrupt_checkpoint: false,
        fail: false,
    }));

    let r1 = anchor
        .anchor_receipt("finding:1", b"hash-one")
        .await
        .unwrap();
    let r2 = anchor
        .anchor_receipt("finding:2", b"hash-two")
        .await
        .unwrap();

    assert_ne!(r1, r2);
    assert!(r1.starts_with("acp-anchor:1:"));
    assert!(r2.starts_with("acp-anchor:2:"));
    assert_eq!(anchor.tree_size(), 2);

    assert!(anchor.verify_anchor(&r1).await.unwrap());
    assert!(anchor.verify_anchor(&r2).await.unwrap());

    // Fail-closed: unknown, empty, tampered, and noop refs return false.
    assert!(!anchor.verify_anchor("noop-finding-anchor").await.unwrap());
    assert!(!anchor.verify_anchor("").await.unwrap());
    assert!(!anchor.verify_anchor(&format!("{r1}x")).await.unwrap());
}

#[tokio::test]
async fn spi_anchor_fails_closed_on_provider_error_and_checkpoint_mismatch() {
    let failing = SpiFindingAnchor::new(Arc::new(RecordingAnchor {
        token: vec![],
        corrupt_checkpoint: false,
        fail: true,
    }));
    assert!(failing.anchor_receipt("b1", b"h1").await.is_err());
    assert_eq!(failing.tree_size(), 0);

    let mismatched = SpiFindingAnchor::new(Arc::new(RecordingAnchor {
        token: b"tok".to_vec(),
        corrupt_checkpoint: true,
        fail: false,
    }));
    assert!(mismatched.anchor_receipt("b1", b"h1").await.is_err());
    assert_eq!(mismatched.tree_size(), 0);
}

#[tokio::test]
async fn spi_anchor_rejects_control_chars_in_boundary_and_title() {
    let anchor = SpiFindingAnchor::new(Arc::new(RecordingAnchor {
        token: b"tok".to_vec(),
        corrupt_checkpoint: false,
        fail: false,
    }));
    assert!(anchor.anchor_receipt("bad\x0Bid", b"h1").await.is_err());

    let finding = FindingRecord {
        id: Uuid::new_v4(),
        task_id: Uuid::new_v4(),
        title: "ok finding".into(),
        description: "desc".into(),
        severity: FindingSeverity::High,
        status: FindingStatus::Open,
        receipt_id: None,
        created_at: 1,
        updated_at: 1,
    };
    let canon = SpiFindingAnchor::build_receipt_payload(&finding, "b:1").unwrap();
    assert!(String::from_utf8(canon).unwrap().contains("\"1.2\""));

    let mut bad = finding;
    bad.title = "evasion\x1B[31m".into();
    assert!(SpiFindingAnchor::build_receipt_payload(&bad, "b:1").is_err());
}
