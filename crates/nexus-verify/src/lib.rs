//! `nexus-verify` - the pure verifier of NexusZT anchor evidence bundles.
//!
//! A bundle is one signed receipt, its RFC 9162 inclusion proof, the
//! checkpoint (tree size and root) it is included in, and optionally an RFC
//! 3161 timestamp token over the checkpoint root, a key directory that says
//! whose signing key it is, and a selectively redacted display payload. The
//! verifier decides every fact from the bundle itself: it reads no receipt
//! log, no tenant key and no installation state.
//!
//! # Checks
//!
//! [`verify_bundle`] runs seven named checks, in this order:
//!
//! 1. [`CHECK_RECEIPT_SIGNATURE`](verdict::CHECK_RECEIPT_SIGNATURE): the
//!    receipt's Ed25519 signature, payload hash and key id agree with the key
//!    it embeds ([`nexus_acp::receipt::verify_receipt_strict`]).
//! 2. [`CHECK_CHAIN_PREV_HASH`](verdict::CHECK_CHAIN_PREV_HASH): the receipt's
//!    signed `seq`/`prevHash` are coherent and, when the bundle declares a
//!    predecessor, they are that predecessor.
//! 3. [`CHECK_MERKLE_INCLUSION`](verdict::CHECK_MERKLE_INCLUSION): the leaf
//!    follows the RFC 9162 proof to the checkpoint root.
//! 4. [`CHECK_CHECKPOINT_ROOT`](verdict::CHECK_CHECKPOINT_ROOT): the receipt
//!    and the proof rebuild exactly the declared checkpoint root.
//! 5. [`CHECK_TSA_TOKEN`](verdict::CHECK_TSA_TOKEN): when a timestamp token is
//!    present, its message imprint covers the checkpoint root (SHA-256).
//! 6. [`CHECK_KEY_DIRECTORY`](verdict::CHECK_KEY_DIRECTORY): the receipt's key
//!    is the one the bundle's key directory lists for its key id. An unknown
//!    key id is a failure (`unknown_issuer`), never a silent pass.
//! 7. [`CHECK_PAYLOAD_REDACTION`](verdict::CHECK_PAYLOAD_REDACTION): every
//!    field the redaction descriptor names is exported hash-only, and the
//!    verifier reports it as redacted by the producer, never as verified
//!    content.
//!
//! # Scope
//!
//! The legacy [`verify_bundle`] path says what a green result proves and does
//! not prove. It never proves that the attested fact is true (the signer
//! asserts it), who the signing key belongs to beyond the bundle's own
//! directory, or when the checkpoint existed: its TSA check verifies only the
//! message imprint.
//!
//! For verifier-chosen trust (D0), [`verify_bundle_with_policy`] ignores the
//! bundle's own `keyDirectory` and `tsaRoots` and evaluates issuers, full
//! CMS/X.509 TSA chains and witness quorums against an external [`Policy`],
//! reporting a [`VerdictLevel`] plus independent `timestamped` and `witnessed`
//! flags.
//!
//! # Portability
//!
//! The library core uses no OS-only API: no file system, clock, thread or
//! network. The `nexus-verify` binary does the file reading, so the same
//! library can be compiled to `wasm32-unknown-unknown` for the in-browser
//! verifier (F3b).

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod bundle;
pub mod checkpoint_note;
pub mod der;
pub mod keydir;
pub mod legacy_modernize;
pub mod policy;
pub mod redaction;
pub mod tsa;
pub mod verdict;
pub mod verify;

pub use bundle::{Bundle, BundleError};
pub use checkpoint_note::{
    agent_evidence_kind_code, audit_agent_receipt_envelope, b64_decode, b64_encode,
    cosignature_message, key_id, opaque_log_id, validate_opaque_log_id, verify_bundle_with_quorum,
    verify_bundle_with_quorum_and_mldsa, verify_cosignatures, verify_cosignatures_with_mldsa,
    verify_note_quorum, verify_note_quorum_full, verify_note_quorum_with_mldsa,
    verify_receipt_self_audit, CheckpointNote, Cosignature, CosignatureEvidence, LogSignature,
    LogVkey, MlDsa44Cosignature, MlDsa44Verifier, NoteBody, NoteError, QuorumFailure,
    QuorumVerdict, SelfAuditFailure, SelfAuditInput, SelfAuditVerdict, SignatureType,
    WitnessDirectory, WitnessKey, AGENT_EVIDENCE_KINDS, CHECK_WITNESS_QUORUM, DEFAULT_QUORUM,
    LEGACY_ORIGIN_PREFIX, LOG_ORIGIN_PREFIX, NOTE_VERSION, ORIGIN_PREFIX,
};
pub use keydir::{KeyDirectory, KeyDirectoryError, KeyEntry};
pub use legacy_modernize::{modernize_note_text, LegacyModernization, ModernizeError};
pub use policy::{Policy, PolicyError, PolicyIssuer, PolicyRequirements, PolicyWitness};
pub use redaction::{RedactionDescriptor, RedactionField, REDACTED_MARKER};
pub use tsa::{
    message_imprint, verify_timestamp_token, MessageImprint, TimestampVerification, TsaError,
    TsaVerificationError,
};
pub use verdict::{
    CheckResult, CheckStatus, Verdict, VerdictLevel, VerifyCode, CHECK_CHAIN_PREV_HASH,
    CHECK_CHECKPOINT_ROOT, CHECK_KEY_DIRECTORY, CHECK_MERKLE_INCLUSION, CHECK_PAYLOAD_REDACTION,
    CHECK_RECEIPT_SIGNATURE, CHECK_TSA_TOKEN,
};
pub use verify::{
    verify_bundle, verify_bundle_with_keys, verify_bundle_with_policy,
    verify_bundle_with_policy_and_cosignatures,
};

/// Exit codes of the `nexus-verify` binary.
///
/// The contract is stable: a code is never renumbered once shipped. `0` is a
/// valid verdict; `2`-`4` are input errors; `10`-`16` name the first failed
/// check, in verdict order, so a script can tell the failure classes apart.
pub mod exit {
    /// Every check passed (or was honestly not checked / not present /
    /// redacted): the bundle is valid.
    pub const VALID: u8 = 0;
    /// The command line was not understood.
    pub const USAGE: u8 = 2;
    /// A file could not be read.
    pub const IO: u8 = 3;
    /// The bundle (or key directory) is not valid JSON of its shape.
    pub const MALFORMED: u8 = 4;
    /// The receipt signature check failed.
    pub const RECEIPT_SIGNATURE: u8 = 10;
    /// The chain link check failed.
    pub const CHAIN_PREV_HASH: u8 = 11;
    /// The Merkle inclusion check failed.
    pub const MERKLE_INCLUSION: u8 = 12;
    /// The checkpoint root check failed.
    pub const CHECKPOINT_ROOT: u8 = 13;
    /// The timestamp token check failed.
    pub const TSA_TOKEN: u8 = 14;
    /// The key directory check failed.
    pub const KEY_DIRECTORY: u8 = 15;
    /// The payload redaction check failed.
    pub const PAYLOAD_REDACTION: u8 = 16;
    /// The offline witness quorum check failed (only when requested).
    pub const WITNESS_QUORUM: u8 = 17;
    /// A policy requirement was unmet: issuer trust (`--policy` only).
    pub const POLICY_ISSUER: u8 = 18;
    /// A policy requirement was unmet: trusted timestamp (`--policy` only).
    pub const POLICY_TIMESTAMP: u8 = 19;
    /// A policy requirement was unmet: witness quorum (`--policy` only).
    pub const POLICY_WITNESS: u8 = 20;

    /// The exit code of the first failed check of `verdict`, or [`VALID`].
    #[must_use]
    pub fn of_verdict(verdict: &super::verdict::Verdict) -> u8 {
        verdict
            .checks
            .iter()
            .find(|check| check.status == super::verdict::CheckStatus::Failed)
            .map_or(VALID, |check| of_check(check.id))
    }

    /// The exit code that names `check_id` as a failure class.
    #[must_use]
    pub fn of_check(check_id: &str) -> u8 {
        match check_id {
            super::verdict::CHECK_RECEIPT_SIGNATURE => RECEIPT_SIGNATURE,
            super::verdict::CHECK_CHAIN_PREV_HASH => CHAIN_PREV_HASH,
            super::verdict::CHECK_MERKLE_INCLUSION => MERKLE_INCLUSION,
            super::verdict::CHECK_CHECKPOINT_ROOT => CHECKPOINT_ROOT,
            super::verdict::CHECK_TSA_TOKEN => TSA_TOKEN,
            super::verdict::CHECK_KEY_DIRECTORY => KEY_DIRECTORY,
            super::verdict::CHECK_PAYLOAD_REDACTION => PAYLOAD_REDACTION,
            super::verdict::CHECK_WITNESS_QUORUM => WITNESS_QUORUM,
            _ => USAGE,
        }
    }
}
