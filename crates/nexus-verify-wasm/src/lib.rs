//! WebAssembly C-ABI bindings for `nexus-verify` (F3b: in-browser public verifier).
//!
//! The module imports nothing from the host, so `WebAssembly.instantiate(bytes, {})`
//! works without a JS glue generator (the same ABI contract as
//! `nexus-context-wasm`). It exports:
//!
//! - `wasm_alloc(len)` / `wasm_dealloc(ptr, len)` for host-owned input bytes;
//! - `wasm_verify_bundle_json(ptr, len)` -> `1` on success, `0` on invalid UTF-8
//!   or a bundle that is not valid JSON of its shape (the CLI's `MALFORMED` class);
//! - `wasm_result_ptr()` / `wasm_result_len()` for the UTF-8 Verdict JSON string.
//!
//! [`verify_bundle_json`] is the safe Rust equivalent: given the bundle JSON
//! text (including any embedded `keyDirectory`, `payload` and `redaction`
//! descriptor), it returns the byte-identical `Verdict` JSON produced by the
//! Rust library and CLI, or an empty string for malformed input.

#![deny(missing_docs)]

use std::cell::RefCell;

use nexus_verify::{
    verify_bundle, verify_bundle_with_policy_and_cosignatures, Bundle, CheckpointNote,
    CosignatureEvidence, Policy,
};

thread_local! {
    static RESULT_BUF: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Verifies `input_json` and returns the exact Verdict JSON of `nexus-verify`.
///
/// Returns an empty string when the input is not valid UTF-8 JSON of the
/// bundle shape (`serde_json::to_string(&verdict)` otherwise, byte-identical to
/// the Rust library and CLI). Never panics on untrusted input.
#[must_use]
pub fn verify_bundle_json(input_json: &str) -> String {
    match Bundle::from_json(input_json) {
        Ok(bundle) => serde_json::to_string(&verify_bundle(&bundle)).unwrap_or_default(),
        Err(_) => String::new(),
    }
}

/// Verifies a bundle against a verifier-chosen policy and a checkpoint note.
///
/// `policy_json` is a [`Policy`] document and `note_text` a D2 checkpoint note
/// in the text format of [`CheckpointNote::from_note_text`]. The note must be
/// the checkpoint the bundle is included in; when it carries a log signature,
/// that signature is verified with the policy's log key for the note's origin.
/// Returns the byte-identical `Verdict` JSON produced by the CLI, or an empty
/// string when any input is malformed. ML-DSA-44 cosignatures report
/// `MlDsa44Unavailable` because this build has no verifier, exactly as the CLI
/// does without one.
#[must_use]
pub fn verify_bundle_with_policy_note_json(
    bundle_json: &str,
    policy_json: &str,
    note_text: &str,
) -> String {
    let Ok(bundle) = Bundle::from_json(bundle_json) else {
        return String::new();
    };
    let Ok(policy) = Policy::from_json(policy_json) else {
        return String::new();
    };
    let Ok(note) = CheckpointNote::from_note_text(note_text) else {
        return String::new();
    };
    let evidence: Vec<CosignatureEvidence> = note
        .cosignatures
        .iter()
        .map(|cosignature| CosignatureEvidence {
            witness_id: cosignature.witness_id.clone(),
            body: cosignature.body.clone(),
            signature: cosignature.signature.clone(),
        })
        .collect();
    let log_vkey = note
        .log_signature
        .as_ref()
        .and_then(|_| policy.log_for_origin(&note.body.origin))
        .map(|log| log.to_log_vkey());
    let log_signature = note.log_signature.clone();
    match serde_json::to_string(&verify_bundle_with_policy_and_cosignatures(
        &bundle,
        &policy,
        &evidence,
        log_vkey.as_ref(),
        log_signature.as_ref(),
    )) {
        Ok(json) => json,
        Err(error) => {
            eprintln!("nexus-verify-wasm: cannot serialize the verdict: {error}");
            String::new()
        }
    }
}

/// Allocate `len` bytes in WASM linear memory for host input.
#[no_mangle]
pub extern "C" fn wasm_alloc(len: usize) -> *mut u8 {
    let mut buf = Vec::<u8>::with_capacity(len.max(1));
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

/// Free `len` bytes previously allocated by [`wasm_alloc`].
///
/// # Safety
///
/// `ptr` must have been returned by [`wasm_alloc`] with the same `len`, and
/// must not be used after this call.
#[no_mangle]
pub unsafe extern "C" fn wasm_dealloc(ptr: *mut u8, len: usize) {
    if !ptr.is_null() {
        let cap = len.max(1);
        drop(unsafe { Vec::from_raw_parts(ptr, 0, cap) });
    }
}

/// Verifies the UTF-8 bundle JSON at `(ptr, len)` and stores the verdict JSON
/// in the thread-local result buffer. Returns `1` on success, `0` on invalid
/// UTF-8 or malformed bundle JSON (in which case the result buffer is empty).
///
/// # Safety
///
/// `ptr` must point to `len` valid readable bytes in WASM linear memory.
#[no_mangle]
pub unsafe extern "C" fn wasm_verify_bundle_json(ptr: *const u8, len: usize) -> i32 {
    if ptr.is_null() {
        RESULT_BUF.with(|cell| cell.borrow_mut().clear());
        return 0;
    }
    let slice = unsafe { std::slice::from_raw_parts(ptr, len) };
    let Ok(input) = std::str::from_utf8(slice) else {
        RESULT_BUF.with(|cell| cell.borrow_mut().clear());
        return 0;
    };
    let bytes = verify_bundle_json(input).into_bytes();
    let ok = i32::from(!bytes.is_empty());
    RESULT_BUF.with(|cell| *cell.borrow_mut() = bytes);
    ok
}

/// Verifies a bundle, a policy and a checkpoint note from WASM linear memory.
///
/// Returns `1` and stores the verdict JSON in the result buffer, or `0` when
/// any input is not valid UTF-8 or does not parse (the result buffer is then
/// empty). The caller must free the three input buffers with
/// [`wasm_dealloc`].
///
/// # Safety
///
/// `bundle_ptr`/`policy_ptr`/`note_ptr` must each point to `len` valid readable
/// bytes in WASM linear memory, and each pointer must come from [`wasm_alloc`]
/// with the same length (or otherwise remain valid for the call).
#[no_mangle]
pub unsafe extern "C" fn wasm_verify_with_policy_note_json(
    bundle_ptr: *const u8,
    bundle_len: usize,
    policy_ptr: *const u8,
    policy_len: usize,
    note_ptr: *const u8,
    note_len: usize,
) -> i32 {
    let clear = || RESULT_BUF.with(|cell| cell.borrow_mut().clear());
    let bundle_slice = unsafe { std::slice::from_raw_parts(bundle_ptr, bundle_len) };
    let policy_slice = unsafe { std::slice::from_raw_parts(policy_ptr, policy_len) };
    let note_slice = unsafe { std::slice::from_raw_parts(note_ptr, note_len) };
    let Ok(bundle_text) = std::str::from_utf8(bundle_slice) else {
        clear();
        return 0;
    };
    let Ok(policy_text) = std::str::from_utf8(policy_slice) else {
        clear();
        return 0;
    };
    let Ok(note_text) = std::str::from_utf8(note_slice) else {
        clear();
        return 0;
    };
    let bytes =
        verify_bundle_with_policy_note_json(bundle_text, policy_text, note_text).into_bytes();
    let ok = i32::from(!bytes.is_empty());
    RESULT_BUF.with(|cell| *cell.borrow_mut() = bytes);
    ok
}

/// Pointer to the latest Verdict JSON bytes produced by [`wasm_verify_bundle_json`].
#[no_mangle]
pub extern "C" fn wasm_result_ptr() -> *const u8 {
    RESULT_BUF.with(|cell| cell.borrow().as_ptr())
}

/// Length in bytes of the latest Verdict JSON produced by [`wasm_verify_bundle_json`].
#[no_mangle]
pub extern "C" fn wasm_result_len() -> usize {
    RESULT_BUF.with(|cell| cell.borrow().len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policy_and_note_path_reports_a_witness_quorum() {
        use ed25519_dalek::{Signer as _, SigningKey};

        let signing = |seed: u8| -> SigningKey {
            let mut bytes = [0u8; 32];
            bytes[0] = seed;
            SigningKey::from_bytes(&bytes)
        };
        let key_a = signing(1);
        let key_b = signing(2);
        let log_key = signing(3);
        let hex = |bytes: &[u8]| {
            bytes
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>()
        };

        let root = [0x42u8; 32];
        let body = nexus_verify::NoteBody::new_opaque_from_log("tenant-a", 7, root).expect("body");
        let log_pub = log_key.verifying_key().to_bytes();
        let log_key_id =
            nexus_verify::key_id(&body.origin, nexus_verify::SignatureType::Log, &log_pub);
        let log_signature = nexus_verify::LogSignature::new(
            body.origin.clone(),
            log_key_id,
            log_key.sign(body.canonical_text().as_bytes()).to_bytes(),
        );
        let sign = |witness_id: &str, key: &SigningKey, timestamp: u64| {
            let message = nexus_verify::cosignature_message(timestamp, &body);
            let signature: [u8; 64] = key.sign(message.as_bytes()).to_bytes();
            nexus_verify::CosignatureEvidence::ed25519(
                witness_id,
                body.clone(),
                &key.verifying_key().to_bytes(),
                timestamp,
                signature,
            )
        };
        let note = nexus_verify::CheckpointNote {
            version: nexus_verify::NOTE_VERSION,
            body: body.clone(),
            log_signature: Some(log_signature),
            cosignatures: vec![sign("w1", &key_a, 100), sign("w2", &key_b, 101)],
        };
        let note_text = note.to_note_text();

        let policy = serde_json::json!({
            "policyVersion": 1,
            "witnesses": [
                {"name": "w1", "operator": "org-a", "vkey": hex(&key_a.verifying_key().to_bytes())},
                {"name": "w2", "operator": "org-b", "vkey": hex(&key_b.verifying_key().to_bytes())},
                {"name": "w3", "operator": "org-c", "vkey": hex(&[7u8; 32])}
            ],
            "logs": [
                {
                    "origin": body.origin,
                    "keyId": hex(&log_key_id),
                    "publicKey": hex(&log_pub)
                }
            ],
            "require": {"witnessQuorum": 2}
        });
        let bundle = serde_json::json!({
            "receipt": {
                "receipt": {"v": "1.2", "kind": "decision", "alg": "Ed25519", "seq": 0},
                "payloadSha256": "00",
                "signatureHex": "00",
                "publicKeyHex": "00",
                "kid": "00",
                "alg": "Ed25519"
            },
            "leafIndex": 0,
            "treeSize": 7,
            "root": hex(&root),
            "inclusionProof": []
        });

        let verdict = verify_bundle_with_policy_note_json(
            &bundle.to_string(),
            &policy.to_string(),
            &note_text,
        );
        let verdict: serde_json::Value = serde_json::from_str(&verdict).expect("the verdict JSON");
        assert_eq!(verdict["witnessed"], serde_json::json!(true));
        assert!(
            verdict["proves"]
                .as_array()
                .expect("proves")
                .iter()
                .any(|line| {
                    line.as_str()
                        .is_some_and(|text| text.contains("witness operators"))
                }),
            "the quorum proof is missing: {verdict}"
        );
    }

    #[test]
    fn policy_and_note_path_rejects_malformed_inputs() {
        let bundle = r#"{"receipt":{},"leafIndex":0,"treeSize":1,"root":"00","inclusionProof":[]}"#;
        assert_eq!(
            verify_bundle_with_policy_note_json(bundle, "{}", "not a note"),
            ""
        );
        assert_eq!(
            verify_bundle_with_policy_note_json("not json", "{}", "not a note"),
            ""
        );
    }

    #[test]
    fn abi_round_trips_a_bundle_and_rejects_malformed_input() {
        let valid = r#"{
            "receipt": {
                "receipt": {"v": "1.2", "kind": "decision", "alg": "Ed25519", "seq": 0},
                "payloadSha256": "00",
                "signatureHex": "00",
                "publicKeyHex": "00",
                "kid": "00",
                "alg": "Ed25519"
            },
            "leafIndex": 0,
            "treeSize": 1,
            "root": "00",
            "inclusionProof": []
        }"#;
        let ptr = wasm_alloc(valid.len());
        unsafe {
            std::ptr::copy_nonoverlapping(valid.as_ptr(), ptr, valid.len());
            let ok = wasm_verify_bundle_json(ptr, valid.len());
            wasm_dealloc(ptr, valid.len());
            assert_eq!(ok, 1);
            let out = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            assert_eq!(out, verify_bundle_json(valid).as_bytes());
            let parsed: serde_json::Value = serde_json::from_slice(out).expect("verdict JSON");
            assert_eq!(parsed["checks"].as_array().map(Vec::len), Some(7));
        }

        let bad = b"not json";
        let ptr = wasm_alloc(bad.len());
        unsafe {
            std::ptr::copy_nonoverlapping(bad.as_ptr(), ptr, bad.len());
            assert_eq!(wasm_verify_bundle_json(ptr, bad.len()), 0);
            wasm_dealloc(ptr, bad.len());
            assert_eq!(wasm_result_len(), 0);
        }
        assert_eq!(verify_bundle_json("not json"), "");
    }
}
