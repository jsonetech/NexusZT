//! WebAssembly C-ABI bindings for `nexus-context` (`FormatArbiter`).
//!
//! Exports `wasm_alloc`, `wasm_dealloc`, `wasm_arbitrate_json`,
//! `wasm_result_ptr`, and `wasm_result_len` so the MV3 Chrome extension can
//! compress JSON/YAML to TOON completely offline inside the browser.

#![deny(missing_docs)]

use std::cell::RefCell;

use nexus_context::{FormatArbiter, ToonLimits};
use serde_json::json;

thread_local! {
    static RESULT_BUF: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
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
/// `ptr` must have been returned by [`wasm_alloc`] with the same `len`.
#[no_mangle]
pub unsafe extern "C" fn wasm_dealloc(ptr: *mut u8, len: usize) {
    if !ptr.is_null() {
        let cap = len.max(1);
        drop(unsafe { Vec::from_raw_parts(ptr, 0, cap) });
    }
}

/// Arbitrate UTF-8 bytes at `(ptr, len)` using [`FormatArbiter`], storing the
/// JSON result in the thread-local result buffer. Returns `1` on success, `0`
/// on invalid UTF-8.
///
/// # Safety
///
/// `ptr` must point to `len` valid readable bytes in WASM linear memory.
#[no_mangle]
pub unsafe extern "C" fn wasm_arbitrate_json(ptr: *const u8, len: usize) -> i32 {
    if ptr.is_null() {
        return 0;
    }
    let slice = unsafe { std::slice::from_raw_parts(ptr, len) };
    let Ok(input) = std::str::from_utf8(slice) else {
        return 0;
    };
    let out = FormatArbiter::arbitrate_stateless(ToonLimits::desk(), 0.01, 1, 2, input);
    let blockers: Vec<&str> = out.decision.blockers.iter().map(|b| b.as_str()).collect();
    let payload = json!({
        "mode": "offline-wasm",
        "format": out.format.as_str(),
        "converted": out.converted,
        "text": out.text,
        "tokens_before": out.estimate.before,
        "tokens_after": out.estimate.after,
        "tokens_saved": out.estimate.saved,
        "score": out.decision.score,
        "factors": {
            "size": out.decision.factors.size,
            "uniformity": out.decision.factors.uniformity,
            "provider": out.decision.factors.provider,
            "reliability": out.decision.factors.reliability,
            "savings": out.decision.factors.savings,
            "roundtrip": out.decision.factors.roundtrip,
        },
        "blockers": blockers,
    });
    let bytes = serde_json::to_vec(&payload).unwrap_or_default();
    RESULT_BUF.with(|cell| {
        *cell.borrow_mut() = bytes;
    });
    1
}

/// Pointer to the latest JSON result bytes produced by [`wasm_arbitrate_json`].
#[no_mangle]
pub extern "C" fn wasm_result_ptr() -> *const u8 {
    RESULT_BUF.with(|cell| cell.borrow().as_ptr())
}

/// Length in bytes of the latest JSON result produced by [`wasm_arbitrate_json`].
#[no_mangle]
pub extern "C" fn wasm_result_len() -> usize {
    RESULT_BUF.with(|cell| cell.borrow().len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wasm_abi_round_trips_uniform_json() {
        let input = br#"[{"id":1,"name":"Alice","role":"admin"},{"id":2,"name":"Bob","role":"user"},{"id":3,"name":"Cara","role":"ops"},{"id":4,"name":"Dan","role":"dev"},{"id":5,"name":"Eve","role":"qa"},{"id":6,"name":"Fay","role":"sre"}]"#;
        let ptr = wasm_alloc(input.len());
        unsafe {
            std::ptr::copy_nonoverlapping(input.as_ptr(), ptr, input.len());
            let ok = wasm_arbitrate_json(ptr, input.len());
            wasm_dealloc(ptr, input.len());
            assert_eq!(ok, 1);
            let out = std::slice::from_raw_parts(wasm_result_ptr(), wasm_result_len());
            let parsed: serde_json::Value =
                serde_json::from_slice(out).expect("result json must parse");
            assert_eq!(parsed["mode"], "offline-wasm");
            assert_eq!(parsed["converted"], true);
        }
    }
}
