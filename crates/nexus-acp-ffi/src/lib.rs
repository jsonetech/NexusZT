//! C ABI for verifying ACP receipts, checkpoints and Merkle proofs.
//!
//! This crate is the thin adaptor that lets a native app (Swift, Kotlin, C)
//! verify an attestation without trusting a server. It contains no logic of
//! its own: every function delegates to `nexus-acp`, which keeps
//! `#![forbid(unsafe_code)]`. The `unsafe` here is confined to reading the
//! caller's buffers, with a null check before every read and a fail-closed
//! return (the same discipline as `nexus-context-wasm`).
//!
//! The header `include/nexus_acp.h` is written by hand and compiled in CI
//! (`tests/header.c`), so it cannot drift from these exports: `tests/ffi.rs`
//! asserts that the header declares exactly the functions below.
//!
//! Error codes are the stable contract; see [`codes`].

#![deny(missing_docs)]
#![deny(unsafe_op_in_unsafe_fn)]

pub mod codes;

use codes::{
    ERR_CHAIN, ERR_INTERNAL, ERR_MALFORMED, ERR_NULL_PTR, ERR_POLICY, ERR_PROOF, ERR_UNKNOWN_ALG,
    ERR_VERIFICATION, OK,
};
use nexus_acp::merkle::{leaf_hash_bytes, verify_consistency, verify_inclusion};
use nexus_acp::receipt::{verify_receipt_strict, ReceiptError, SignedReceipt};
use nexus_acp::verify_policy::{
    verify_with_mode, CheckpointV2, VerifyDecision, VerifyMode, VerifyPolicy,
};

/// Reads a caller buffer as a slice; `len == 0` is an empty slice, and a null
/// pointer with a non-zero length is refused.
///
/// # Safety
/// When `ptr` is non-null it must point to `len` readable bytes that stay
/// valid for the duration of the call.
unsafe fn input<'a>(ptr: *const u8, len: usize) -> Option<&'a [u8]> {
    if len == 0 {
        return Some(&[]);
    }
    if ptr.is_null() {
        return None;
    }
    Some(unsafe { std::slice::from_raw_parts(ptr, len) })
}

/// Reads exactly 32 bytes at `ptr`.
///
/// # Safety
/// When `ptr` is non-null it must point to at least 32 readable bytes.
unsafe fn fixed32<'a>(ptr: *const u8) -> Option<&'a [u8; 32]> {
    let bytes = unsafe { input(ptr, 32) }?;
    bytes.try_into().ok()
}

/// Parses a 32-byte-chunk proof; `None` when the length is not a multiple of 32.
fn siblings(proof: &[u8]) -> Option<Vec<[u8; 32]>> {
    if !proof.len().is_multiple_of(32) {
        return None;
    }
    let (chunks, remainder) = proof.as_chunks::<32>();
    debug_assert!(remainder.is_empty());
    Some(chunks.to_vec())
}

/// Maps a receipt error onto the stable code table.
fn code_for(error: &ReceiptError) -> i32 {
    match error {
        ReceiptError::VerificationFailed(_) => ERR_VERIFICATION,
        ReceiptError::ChainFork(_) => ERR_CHAIN,
        ReceiptError::Io(_) => ERR_INTERNAL,
        ReceiptError::Json(_)
        | ReceiptError::FloatForbidden
        | ReceiptError::DuplicateKey(_)
        | ReceiptError::InvalidHex(_)
        | ReceiptError::NestingTooDeep { .. }
        | ReceiptError::InvalidLength { .. } => ERR_MALFORMED,
    }
}

/// Verify that `record` is leaf `index` of a tree of `tree_size` leaves whose
/// root is `root`, given `proof` (sibling hashes, 32 bytes each, bottom-up).
///
/// Returns [`OK`] or one of the error codes.
///
/// # Safety
/// Each pointer must be valid for its length; `root` must point to 32 bytes.
#[no_mangle]
pub unsafe extern "C" fn nexus_acp_verify_inclusion(
    record: *const u8,
    record_len: usize,
    index: u64,
    tree_size: u64,
    proof: *const u8,
    proof_len: usize,
    root: *const u8,
) -> i32 {
    let Some(record) = (unsafe { input(record, record_len) }) else {
        return ERR_NULL_PTR;
    };
    let Some(proof) = (unsafe { input(proof, proof_len) }) else {
        return ERR_NULL_PTR;
    };
    let Some(root) = (unsafe { fixed32(root) }) else {
        return ERR_NULL_PTR;
    };
    let Some(siblings) = siblings(proof) else {
        return ERR_MALFORMED;
    };
    if verify_inclusion(&leaf_hash_bytes(record), index, tree_size, &siblings, root) {
        OK
    } else {
        ERR_PROOF
    }
}

/// Verify that the tree of `new_size` leaves with `new_root` extends the tree
/// of `old_size` leaves with `old_root`, given a `proof` of 32-byte chunks.
///
/// Returns [`OK`] or one of the error codes.
///
/// # Safety
/// Each pointer must be valid for its length; roots must point to 32 bytes.
#[no_mangle]
pub unsafe extern "C" fn nexus_acp_verify_consistency(
    old_size: u64,
    new_size: u64,
    proof: *const u8,
    proof_len: usize,
    old_root: *const u8,
    new_root: *const u8,
) -> i32 {
    let Some(proof) = (unsafe { input(proof, proof_len) }) else {
        return ERR_NULL_PTR;
    };
    let (Some(old_root), Some(new_root)) =
        (unsafe { fixed32(old_root) }, unsafe { fixed32(new_root) })
    else {
        return ERR_NULL_PTR;
    };
    let Some(siblings) = siblings(proof) else {
        return ERR_MALFORMED;
    };
    if verify_consistency(old_size, old_root, new_size, new_root, &siblings) {
        OK
    } else {
        ERR_PROOF
    }
}

/// Verify one signed receipt (JSON) against the public key it embeds, and
/// optionally against the expected previous hash (UTF-8, may be empty/null).
///
/// This proves authorship and position, not that the decision was correct
/// and not that *we* issued it: the key travels inside the receipt.
///
/// Returns [`OK`] or one of the error codes.
///
/// # Safety
/// Each pointer must be valid for its length.
#[no_mangle]
pub unsafe extern "C" fn nexus_acp_verify_receipt(
    json: *const u8,
    len: usize,
    expected_prev: *const u8,
    expected_prev_len: usize,
) -> i32 {
    let Some(json) = (unsafe { input(json, len) }) else {
        return ERR_NULL_PTR;
    };
    let Some(expected_prev) = (unsafe { input(expected_prev, expected_prev_len) }) else {
        return ERR_NULL_PTR;
    };
    let expected_prev = if expected_prev.is_empty() {
        None
    } else {
        match std::str::from_utf8(expected_prev) {
            Ok(text) => Some(text),
            Err(_) => return ERR_MALFORMED,
        }
    };
    let signed: SignedReceipt = match serde_json::from_slice(json) {
        Ok(signed) => signed,
        Err(_) => return ERR_MALFORMED,
    };
    match verify_receipt_strict(&signed, expected_prev) {
        Ok(()) => OK,
        Err(error) => code_for(&error),
    }
}

/// Maps a verdict onto the stable code table.
fn checkpoint_code(decision: VerifyDecision, rule_id: &str) -> i32 {
    match decision {
        VerifyDecision::Accept => OK,
        VerifyDecision::Reject => {
            if rule_id == "V1.unknown_algorithm" {
                ERR_UNKNOWN_ALG
            } else {
                ERR_POLICY
            }
        }
    }
}

/// Records the Enforce code (identical on mode-independent failures) and returns it.
///
/// # Safety
/// `shadow_code` must be null or point to a writable `i32`.
unsafe fn write_shadow(shadow_code: *mut i32, code: i32) -> i32 {
    if !shadow_code.is_null() {
        unsafe { shadow_code.write(code) };
    }
    code
}

/// Verify a `CheckpointV2` (JSON) against a `VerifyPolicy` (JSON).
///
/// `mode` is `0` for Enforce and `1` for Observe. The return value is the
/// decision that applies: in Observe it is always [`OK`]. When `shadow_code`
/// is non-null it receives the code Enforce would have returned on every
/// path, so a native canary can measure what Enforce would reject before
/// enabling it.
///
/// Returns [`OK`] or one of the error codes.
///
/// # Safety
/// Each pointer must be valid for its length; `shadow_code` may be null but
/// otherwise must point to a writable `i32`.
#[no_mangle]
pub unsafe extern "C" fn nexus_acp_verify_checkpoint(
    checkpoint_json: *const u8,
    checkpoint_len: usize,
    policy_json: *const u8,
    policy_len: usize,
    mode: u32,
    shadow_code: *mut i32,
) -> i32 {
    let Some(checkpoint_json) = (unsafe { input(checkpoint_json, checkpoint_len) }) else {
        return unsafe { write_shadow(shadow_code, ERR_NULL_PTR) };
    };
    let Some(policy_json) = (unsafe { input(policy_json, policy_len) }) else {
        return unsafe { write_shadow(shadow_code, ERR_NULL_PTR) };
    };
    let Ok(checkpoint) = serde_json::from_slice::<CheckpointV2>(checkpoint_json) else {
        return unsafe { write_shadow(shadow_code, ERR_MALFORMED) };
    };
    let Ok(policy) = serde_json::from_slice::<VerifyPolicy>(policy_json) else {
        return unsafe { write_shadow(shadow_code, ERR_MALFORMED) };
    };
    let mode = match mode {
        0 => VerifyMode::Enforce,
        1 => VerifyMode::Observe,
        _ => return unsafe { write_shadow(shadow_code, ERR_MALFORMED) },
    };
    let verdict = verify_with_mode(&checkpoint, &policy, mode);
    let applied = checkpoint_code(verdict.decision, verdict.rule_id);
    let enforced = match verdict.shadow {
        Some(shadow) => checkpoint_code(shadow.decision, shadow.rule_id),
        None => applied,
    };
    unsafe { write_shadow(shadow_code, enforced) };
    applied
}
