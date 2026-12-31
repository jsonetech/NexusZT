// SPDX-License-Identifier: Apache-2.0
//! Fail-closed tests for `SpiTranscriptAnchor` wired to `nexus_acp::spi::Anchor`.

use std::sync::Arc;

use nexus_acp::spi::{Anchor as AcpAnchor, AnchorError, AnchorReceipt, Checkpoint};
use nx_transcript::{Anchor, SpiTranscriptAnchor};

struct StubAnchor {
    token: Vec<u8>,
    corrupt_checkpoint: bool,
    fail: bool,
}

impl AcpAnchor for StubAnchor {
    fn publish(&self, checkpoint: &Checkpoint) -> Result<AnchorReceipt, AnchorError> {
        if self.fail {
            return Err(AnchorError("anchor offline".into()));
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
async fn spi_transcript_anchor_verifies_monotonic_and_rejects_tampered() {
    let anchor = SpiTranscriptAnchor::new(Arc::new(StubAnchor {
        token: b"tx-token-v1".to_vec(),
        corrupt_checkpoint: false,
        fail: false,
    }));

    let r1 = anchor.anchor("turn:1", b"hash-1").await.unwrap();
    let r2 = anchor.anchor("turn:2", b"hash-2").await.unwrap();
    assert_eq!(anchor.tree_size(), 2);
    assert!(r1.starts_with("acp-tx:1:"));
    assert!(r2.starts_with("acp-tx:2:"));
    assert!(anchor.verify(&r1).await.unwrap());
    assert!(anchor.verify(&r2).await.unwrap());
    assert!(!anchor.verify("noop-anchor").await.unwrap());
    assert!(!anchor.verify(&format!("{r1}z")).await.unwrap());
    assert!(!anchor.verify("").await.unwrap());
}

#[tokio::test]
async fn spi_transcript_anchor_fails_closed_on_error_and_mismatch() {
    let failing = SpiTranscriptAnchor::new(Arc::new(StubAnchor {
        token: vec![],
        corrupt_checkpoint: false,
        fail: true,
    }));
    assert!(failing.anchor("turn:1", b"h1").await.is_err());
    assert_eq!(failing.tree_size(), 0);

    let mismatched = SpiTranscriptAnchor::new(Arc::new(StubAnchor {
        token: b"tok".to_vec(),
        corrupt_checkpoint: true,
        fail: false,
    }));
    assert!(mismatched.anchor("turn:1", b"h1").await.is_err());
    assert_eq!(mismatched.tree_size(), 0);
}
