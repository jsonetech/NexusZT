// SPDX-License-Identifier: Apache-2.0
//! Derived regression properties for `nexus-verify` (§11.5).

use nexus_verify::{Bundle, Policy};

#[test]
fn corrupt_and_empty_bundle_json_fail_closed() {
    assert!(Bundle::from_json("{corrupt").is_err());
    assert!(Bundle::from_json("").is_err());
}

#[test]
fn corrupt_policy_json_fails_closed() {
    assert!(Policy::from_json("{corrupt").is_err());
    assert!(Policy::from_json("").is_err());
}
