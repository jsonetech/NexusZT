# Sentinel Assurance

Sentinel assurance provides graduated guarantees across the four tier dimensions (E/I/A/K) with honest degradation.

## Kill Switch

The kill switch is portable logic in `nx-assurance::kill`:
* Monotonicity: `level(t+1) >= level(t)` except signed override
* `level > 0` ⇒ never Allow
* Transition emits a K0 `mode_transition` receipt
* Actuators per platform: L0 throttle, L1 pause (set_pass_through_only), L2 quarantine, L3 freeze

## Signed Override

* Signer identity: `SignerId = [u8; 32]`
* Canonical message: domain-separated `nexus-assurance/kill-override/v1\0` + current u8 + target u8 + reason length + reason + signer_id
* `verify_strict` performs real Ed25519 verification
* Rejects: empty/forged/unsigned signatures, `target >= current`
* `permits_allow()` only in Operational level

## Quorum (k-of-n)

* `QuorumPort` trait with `verify_quorum`
* `Ed25519Quorum` verifies k distinct Ed25519 signatures via k-of-n aggregation
* Duplicate signer rejection via BTreeSet
* **Honest design**: This is signature aggregation, NOT Shamir/Lagrange secret reconstruction (user-approved 2026-12-14)

## Measurement Manifest

* `Manifest` struct with `ManifestEntry` items
* `canonical_bytes`: sorted by name, length-prefixed fields, fixed 32-byte digest
* `verify_manifest`: fail-closed (rejects duplicate/empty names, count mismatch, digest mismatch)

## No-Std Compliance

* `nx-assurance`: `#![no_std]` + `extern crate alloc`, no `std::` in production code
* `nx-crypto-ct`: `#![no_std]` + `#![forbid(unsafe_code)]`
* Verified via `xtask` architecture assertions (`assert_no_std`, `assert_no_std_paths`)
