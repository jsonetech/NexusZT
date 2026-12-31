// SPDX-License-Identifier: Apache-2.0
//! Derived boundary tests for `nexus-acp-ffi` (§11.5): null pointers and zero lengths.

use nexus_acp_ffi::codes::ERR_NULL_PTR;

#[test]
fn null_proof_inputs_return_null_ptr_error() {
    // Null proof/root pointer with non-zero length must fail closed without panicking.
    let rc = unsafe {
        nexus_acp_ffi::nexus_acp_verify_inclusion(
            std::ptr::null(),
            0,
            0,
            0,
            std::ptr::null(),
            32,
            std::ptr::null(),
        )
    };
    assert_eq!(rc, ERR_NULL_PTR);
}
