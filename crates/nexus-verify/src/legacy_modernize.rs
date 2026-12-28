//! Pure legacy→D2 checkpoint-note mapping (Fase 5, task F5-1).
//!
//! # The two note formats
//!
//! A pre-D2 note ([`crate::checkpoint_note::LEGACY_ORIGIN_PREFIX`]) carries
//! the body `nexus-zt.tlog/v1/<log-id>` / tree size / base64 root, followed
//! by `-- <witness_id> <base64(64)>` cosignature lines: bare 64-byte
//! Ed25519 signatures over the canonical body text only — no
//! `cosignature/v1` domain, no timestamp, no embedded key id, no blank-line
//! separator and no log signature line.
//!
//! A D2 note uses the opaque origin `nexus-zt.log/<opaque-hex>` derived by
//! [`opaque_log_id`], a blank line before typed `— ` signature lines (log
//! signature type `0x01`, Ed25519 cosignature type `0x04` with key id and
//! time, ML-DSA-44 cosignature type `0x06`). See
//! [`crate::checkpoint_note`] for the full format.
//!
//! # The mapping
//!
//! [`modernize_note_text`] parses a note with the unified
//! [`CheckpointNote::from_note_text`] parser, requires a legacy note, and
//! preserves the source checkpoint `(log_id, tree_size, root)` together with
//! the original note text verbatim for provenance.
//! [`LegacyModernization::to_d2_body`] rebuilds the D2 body through
//! [`NoteBody::new_opaque_from_log`], which derives the opaque origin with
//! [`opaque_log_id`]; the origin is never constructed by hand.
//!
//! # What is not migrated
//!
//! Legacy cosignatures are **not carried over**. A legacy signature covers a
//! different canonical message (the bare body, without the domain and time
//! prefix a D2 cosignature signs) and carries no key id or timestamp, so it
//! cannot be re-expressed in the D2 note format. D2 re-anchoring (Fase 5,
//! task F5-2, gateway side) creates fresh quorum signatures over the new D2
//! body. This module is pure: no signing, no verification, no I/O and no
//! clock reads — a fail-closed field mapping only.

use crate::checkpoint_note::{CheckpointNote, NoteBody};

/// Why a legacy note could not be mapped to a D2 body.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ModernizeError {
    /// The text is not a valid D2 or legacy checkpoint note.
    #[error("checkpoint note text is malformed: {0}")]
    ParseFailure(String),
    /// The text parsed, but the note is not a pre-D2 legacy note: only
    /// `nexus-zt.tlog/v1/` notes can be modernized.
    #[error("the note is not a pre-D2 legacy note and cannot be modernized")]
    NotLegacyNote,
    /// The parsed legacy fields cannot be written as a D2 body.
    #[error("the legacy checkpoint fields cannot be mapped to a D2 body: {0}")]
    InvalidBody(String),
}

/// A parsed pre-D2 checkpoint note, ready to be mapped to a D2 body.
///
/// Holds the original note text verbatim (provenance) plus the source
/// checkpoint fields extracted from the legacy body. Build one with
/// [`modernize_note_text`]; rebuild the D2 body with [`Self::to_d2_body`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegacyModernization {
    /// The original legacy note text, verbatim, for provenance.
    pub original_text: String,
    /// The legacy log id (the part after the `nexus-zt.tlog/v1/` origin prefix).
    pub log_id: String,
    /// Number of leaves in the Merkle tree, preserved from the legacy body.
    pub tree_size: u64,
    /// RFC 9162 Merkle root, preserved from the legacy body.
    pub root: [u8; 32],
}

impl LegacyModernization {
    /// Rebuilds the D2 body from the preserved source fields.
    ///
    /// The opaque origin `nexus-zt.log/<opaque-hex>` is derived by
    /// [`NoteBody::new_opaque_from_log`] from the legacy log id; this method
    /// never constructs an origin by hand. The D2 body's `log_id` field holds
    /// the derived opaque id, not the legacy name: the legacy name lives on
    /// in [`Self::log_id`] and in the preserved [`Self::original_text`]. The
    /// legacy cosignatures are not part of the result: D2 re-anchoring
    /// creates fresh quorum signatures.
    ///
    /// # Errors
    ///
    /// Returns [`ModernizeError::InvalidBody`] when the D2 writer rejects the
    /// source fields (it only rejects an empty log id, which the legacy
    /// parser already excludes).
    pub fn to_d2_body(&self) -> Result<NoteBody, ModernizeError> {
        NoteBody::new_opaque_from_log(&self.log_id, self.tree_size, self.root)
            .map_err(|error| ModernizeError::InvalidBody(error.to_string()))
    }
}

/// Parses a legacy (pre-D2) checkpoint note text and preserves its source
/// checkpoint for D2 mapping.
///
/// Fails closed: the text must parse with [`CheckpointNote::from_note_text`]
/// and the note must use the legacy `nexus-zt.tlog/v1/` origin. D2 notes,
/// policy-declared custom origins and malformed text are all rejected.
///
/// # Errors
///
/// Returns [`ModernizeError::ParseFailure`] when the text is not a valid
/// note, and [`ModernizeError::NotLegacyNote`] when it parses but is not a
/// legacy note.
pub fn modernize_note_text(text: &str) -> Result<LegacyModernization, ModernizeError> {
    let note = CheckpointNote::from_note_text(text)
        .map_err(|error| ModernizeError::ParseFailure(error.to_string()))?;
    // The mapping is defined on the note origin, so require the legacy body
    // explicitly as well: the unified parser only ever produces legacy
    // cosignatures on a legacy body, so both checks agree on parsed notes.
    if !note.is_legacy() || !note.body.is_legacy() {
        return Err(ModernizeError::NotLegacyNote);
    }
    Ok(LegacyModernization {
        original_text: text.to_owned(),
        log_id: note.body.log_id.clone(),
        tree_size: note.body.tree_size,
        root: note.body.root,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checkpoint_note::{
        b64_encode, opaque_log_id, CosignatureEvidence, LOG_ORIGIN_PREFIX,
    };

    /// Builds legacy note text with `witnesses` bare `-- ` cosignature lines.
    /// The mapping never verifies signatures, so structural dummy payloads
    /// suffice for the unified parser.
    fn legacy_note_text(
        log_id: &str,
        tree_size: u64,
        root: [u8; 32],
        witnesses: &[&str],
    ) -> String {
        let body = NoteBody::new_legacy(log_id, tree_size, root).expect("legacy body");
        let mut note = CheckpointNote::unsigned(body);
        for (index, witness) in witnesses.iter().enumerate() {
            let mut signature = [0u8; 64];
            signature[0] = index as u8 + 1;
            note.cosignatures.push(CosignatureEvidence::legacy_ed25519(
                *witness,
                note.body.clone(),
                signature,
            ));
        }
        note.to_legacy_note_text()
    }

    #[test]
    fn a_legacy_note_maps_to_a_d2_body_preserving_the_checkpoint() {
        let text = legacy_note_text("tenant-a", 7, [0x42; 32], &["w1", "w2"]);
        let modernized = modernize_note_text(&text).expect("legacy note maps");
        assert_eq!(modernized.log_id, "tenant-a");
        assert_eq!(modernized.tree_size, 7);
        assert_eq!(modernized.root, [0x42; 32]);

        let d2 = modernized.to_d2_body().expect("d2 body");
        assert_eq!(
            d2.origin,
            format!("{LOG_ORIGIN_PREFIX}{}", opaque_log_id("tenant-a"))
        );
        assert!(
            !d2.origin.contains("tenant-a"),
            "the D2 origin stays opaque"
        );
        assert!(!d2.is_legacy());
        // The D2 body carries the derived opaque id, not the legacy name.
        assert_eq!(d2.log_id, opaque_log_id("tenant-a"));
        assert_eq!(d2.tree_size, 7);
        assert_eq!(d2.root, [0x42; 32]);
    }

    #[test]
    fn an_unsigned_legacy_note_still_maps() {
        let body = NoteBody::new_legacy("tenant-a", 1, [0x11; 32]).expect("legacy body");
        let text = CheckpointNote::unsigned(body).to_legacy_note_text();
        let modernized = modernize_note_text(&text).expect("unsigned legacy note maps");
        assert_eq!(modernized.log_id, "tenant-a");
        assert_eq!(modernized.tree_size, 1);
        assert!(!modernized.to_d2_body().expect("d2 body").is_legacy());
    }

    #[test]
    fn a_d2_note_is_rejected_as_not_legacy() {
        // A D2 note (opaque origin), signed or not, is not a legacy note.
        let body = NoteBody::new_opaque_from_log("tenant-a", 7, [0x42; 32]).expect("d2 body");
        let d2_text = CheckpointNote::unsigned(body).to_note_text();
        assert_eq!(
            modernize_note_text(&d2_text).expect_err("a D2 note is not legacy"),
            ModernizeError::NotLegacyNote
        );

        // A policy-declared custom origin (G3) is also not a legacy note.
        let custom = NoteBody {
            origin: "custom-org/log-1".to_owned(),
            log_id: "custom-org/log-1".to_owned(),
            tree_size: 3,
            root: [0x11; 32],
        };
        let custom_text = CheckpointNote::unsigned(custom).to_note_text();
        assert_eq!(
            modernize_note_text(&custom_text).expect_err("a custom origin is not legacy"),
            ModernizeError::NotLegacyNote
        );
    }

    #[test]
    fn malformed_note_text_fails_closed() {
        // Truncated or non-note text.
        assert!(matches!(
            modernize_note_text(""),
            Err(ModernizeError::ParseFailure(_))
        ));
        assert!(matches!(
            modernize_note_text("not a checkpoint note"),
            Err(ModernizeError::ParseFailure(_))
        ));
        // Legacy origin with an undecodable root line.
        assert!(matches!(
            modernize_note_text("nexus-zt.tlog/v1/tenant-a\n7\nnot-base64!!\n"),
            Err(ModernizeError::ParseFailure(_))
        ));

        let root_b64 = b64_encode(&[0x42; 32]);
        // An em-dash line after a legacy body: the legacy parser rejects it.
        let em_dash = format!("nexus-zt.tlog/v1/tenant-a\n7\n{root_b64}\n— w1 AAAA\n");
        assert!(matches!(
            modernize_note_text(&em_dash),
            Err(ModernizeError::ParseFailure(_))
        ));
        // A `-- ` line after a D2 body: the D2 parser rejects it.
        let d2_origin = format!("{LOG_ORIGIN_PREFIX}{}", opaque_log_id("tenant-a"));
        let legacy_line = format!("{d2_origin}\n7\n{root_b64}\n-- w1 AAAA\n");
        assert!(matches!(
            modernize_note_text(&legacy_line),
            Err(ModernizeError::ParseFailure(_))
        ));
    }

    #[test]
    fn legacy_cosignatures_are_not_carried_over() {
        let text = legacy_note_text("tenant-a", 7, [0x42; 32], &["w1", "w2"]);
        assert!(
            text.contains("\n-- w1 "),
            "the source note carries witness lines"
        );
        let modernized = modernize_note_text(&text).expect("legacy note maps");
        let d2 = modernized.to_d2_body().expect("d2 body");

        // The mapped D2 note is unsigned: fresh quorum signatures are created
        // at re-anchor time (F5-2), never copied from the legacy note.
        let note = CheckpointNote::unsigned(d2);
        assert!(note.cosignatures.is_empty());
        let note_text = note.to_note_text();
        assert!(
            !note_text.contains("— "),
            "no em-dash signature line is carried over"
        );
        assert!(
            !note_text.contains("-- "),
            "no legacy signature line is carried over"
        );
    }

    #[test]
    fn the_original_text_is_preserved_verbatim() {
        let text = legacy_note_text("tenant-a", 7, [0x42; 32], &["w1"]);
        let modernized = modernize_note_text(&text).expect("legacy note maps");
        assert_eq!(modernized.original_text, text);
        assert!(modernized.original_text.ends_with('\n'));
        assert!(modernized.original_text.contains("\n-- w1 "));
    }

    #[test]
    fn the_mapped_d2_body_round_trips_through_the_existing_serialization() {
        let text = legacy_note_text("tenant-a", 7, [0x42; 32], &["w1", "w2"]);
        let modernized = modernize_note_text(&text).expect("legacy note maps");
        let d2 = modernized.to_d2_body().expect("d2 body");

        // The existing note serialization round-trips the mapped body.
        let note = CheckpointNote::unsigned(d2.clone());
        let note_text = note.to_note_text();
        let parsed = CheckpointNote::from_note_text(&note_text).expect("parse mapped note");
        assert!(!parsed.is_legacy());
        assert_eq!(parsed.body, d2);
        assert_eq!(parsed.body.log_id, opaque_log_id("tenant-a"));
        assert_eq!(parsed.body.tree_size, 7);
        assert_eq!(parsed.body.root, [0x42; 32]);

        // The canonical body text also parses back to the same body.
        assert_eq!(
            NoteBody::parse_body(&d2.canonical_text()).expect("parse body"),
            d2
        );
    }
}
