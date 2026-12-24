//! WebAssembly C-ABI bindings for `nexus-verify-wasm-wasm` (F3b: in-browser public verifier).
//!
//! The module imports nothing from the host, so `WebAssembly.instantiate(bytes, {})`
//! works without a JS glue generator (the same ABI contract as
//! `nexus-context-wasm`). It exports:
//!
//! - `wasm_alloc(len)` / `wasm_dealloc(ptr, len)` for host-owned input bytes;
//! - `wasm_verify_bundle_json(ptr, len)` -> `1` on success, `0` on invalid UTF-8
//!   or a bundle that is not valid JSON of its shape (the CLI's `MALFORMED` class);
//! - `wasm_verify_bundle_attestation(ptr, len)` -> `1` on success, `0` on invalid UTF-8
//!   or a bundle that is not valid JSON of its shape;
//!   on success, stores a tuple `(valid, checks, shadow_code)` where:
//!   - `valid` is `1` if all required checks pass, `0` otherwise;
//!   - `checks` is the number of checks performed (7 for full verification);
//!   - `shadow_code` is an optional error code when a check fails (or `null`);
//! - `wasm_result_ptr()` / `wasm_result_len()` for the UTF-8 Verdict JSON string.
//!
//! [`verify_bundle_json`] is the safe Rust equivalent: given the bundle JSON
//! text (including any embedded `keyDirectory`, `payload` and `redaction`
//! descriptor), it returns the byte-identical `Verdict` JSON produced by the
//! Rust library and CLI, or an empty string for malformed input.
//! [`verify_bundle_attestation`] returns a triple of check results.

#![deny(missing_docs)]

use std::cell::RefCell;

use nexus_verify::{verify_bundle, Bundle, CheckStatus};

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

/// Verifies `input_json` and returns attestation results as a compact JSON triple.
///
/// Returns `1` on success (stores `(valid, checks, shadow_code)` in the result buffer),
/// `0` on invalid UTF-8 JSON or malformed bundle shape.
/// The triple is stored as JSON: `{"valid":<bool>,"checks":<u32>,"shadow_code":<string|null>}`.
#[must_use]
pub fn verify_bundle_attestation(input_json: &str) -> String {
    match Bundle::from_json(input_json) {
        Ok(bundle) => {
            let verdict = verify_bundle(&bundle);
            // Check if all checks pass: Ok means passed, Failed means failed
            let all_ok = verdict
                .checks
                .iter()
                .all(|c| matches!(c.status, CheckStatus::Ok));
            let valid = if all_ok { "true" } else { "false" };
            let checks = verdict.checks.len() as u32;
            // Find first failed check for shadow_code
            let shadow_code = verdict
                .checks
                .iter()
                .find(|c| matches!(c.status, CheckStatus::Failed))
                .map(|c| c.id.to_string())
                .unwrap_or_default();
            let shadow_code_val = if shadow_code.is_empty() {
                serde_json::Value::Null
            } else {
                serde_json::Value::String(shadow_code.to_string())
            };
            let result = serde_json::json!({
                "valid": valid,
                "checks": checks,
                "shadow_code": shadow_code_val
            });
            serde_json::to_string(&result).unwrap_or_default()
        }
        Err(_) => String::new(),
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
