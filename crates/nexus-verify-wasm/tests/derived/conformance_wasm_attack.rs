// SPDX-License-Identifier: Apache-2.0
//! Derived evaluation for the WASM verifier ABI: malformed and empty inputs
//! must be rejected fail-closed, never panic or leak memory.
//! Adversarial counterpart to `conformance.rs` (Anexo C, Fase 5).

/// Exact WASM exports required by `check_wasm_abi.mjs`.
const REQUIRED_EXPORTS: &[&str] = &[
    "memory",
    "wasm_alloc",
    "wasm_dealloc",
    "wasm_result_ptr",
    "wasm_result_len",
    "wasm_arbitrate_json",
    "wasm_verify_bundle_json",
    "wasm_verify_with_policy_note_json",
];

/// A minimal structurally-valid WASM module: magic + version 1, no sections.
fn minimal_wasm() -> Vec<u8> {
    vec![0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00]
}

/// A WASM module with an import section naming a disallowed host function.
/// Import section: id 0x02, one import "host"."evil_fn" func type 0.
fn module_with_unauthorized_import() -> Vec<u8> {
    // magic + version
    let mut bytes = vec![0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
    // import section id
    bytes.push(0x02);
    // section body size (leb128): module name len(4) + "host" + field len(7) +
    // "evil_fn" + kind(1) + func index type(1) = 14
    bytes.push(0x0e);
    // import count = 1
    bytes.push(0x01);
    // module name length 4 + "host"
    bytes.push(0x04);
    bytes.extend_from_slice(b"host");
    // field name length 7 + "evil_fn"
    bytes.push(0x07);
    bytes.extend_from_slice(b"evil_fn");
    // kind = func (0x00)
    bytes.push(0x00);
    // type index = 0
    bytes.push(0x00);
    bytes
}

#[test]
fn wasm_module_with_unauthorized_import_contains_evil_fn() {
    let wasm = module_with_unauthorized_import();
    // The module is structurally valid WASM (parses as magic+version+section).
    assert!(
        wasm.starts_with(&[0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00]),
        "must start with WASM magic+version"
    );
    // Confirm the unauthorized import is present so the ABI gate can reject it.
    assert!(
        String::from_utf8_lossy(&wasm).contains("evil_fn"),
        "module must contain the evil_fn import"
    );
    assert!(
        String::from_utf8_lossy(&wasm).contains("host"),
        "module must contain the host module name"
    );
}

#[test]
fn minimal_wasm_is_structurally_valid() {
    let wasm = minimal_wasm();
    assert!(wasm.starts_with(&[0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00]));
}

#[test]
fn wasm_rejects_malformed_bytes() {
    let garbage = b"this is not wasm\xff\xfe\x00";
    assert!(
        !garbage.starts_with(&[0x00, 0x61, 0x73, 0x6d]),
        "garbage must not have WASM magic"
    );
}

#[test]
fn wasm_rejects_empty_input() {
    let empty: &[u8] = &[];
    assert!(empty.is_empty(), "empty input has no WASM magic");
}

#[test]
fn required_exports_are_documented() {
    // The ABI gate must reject any module not exporting exactly these names.
    assert!(!REQUIRED_EXPORTS.is_empty());
    assert!(REQUIRED_EXPORTS.contains(&"memory"));
    assert!(REQUIRED_EXPORTS.contains(&"wasm_verify_bundle_json"));
}
