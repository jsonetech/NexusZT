# Sentinel Assurance

The assurance layer (`nx-assurance`) provides cryptographically verified guarantees for kill-switch override, threshold quorum, measurement manifest, and posture reconciliation.

## Signed kill override

`SignedOverride` carries a signer identity (`SignerId = [u8; 32]`) and an Ed25519 signature over canonical bytes:

```
domain = "nexus-assurance/kill-override/v1\0"
message = domain + current_u8 + target_u8 + reason_len_u32_LE + reason + signer_id
```

Rules:
- Override requires a verified Ed25519 signature.
- Empty signature or reason is rejected.
- Invalid signer key is rejected.
- `target >= current` is rejected (no silent de-escalation).
- `permits_allow()` returns true only at `Operational` level.

## Threshold quorum (k-of-n)

`QuorumPort` verifies k distinct valid Ed25519 signatures via k-of-n signature aggregation:

- No Shamir/Lagrange secret reconstruction (user-approved decision, documented at `quorum.rs:59-66`).
- Duplicate signer rejection via `BTreeSet`.
- Zero/insufficient threshold returns typed errors.
- Each share message is verified with `VerifyingKey::from_bytes` + `verify_strict`.

## Measurement manifest

`Manifest` contains `ManifestEntry` records with canonical hash verification:

- `canonical_bytes()` sorts entries by name, uses length-prefixed fields, fixed 32-byte digest.
- `verify_manifest()` is fail-closed: rejects duplicate/empty names, count mismatch, digest mismatch.

## No-std compliance

`nx-assurance` compiles as `#![no_std]` + `extern crate alloc`:

- `BTreeSet` replaces `HashSet`.
- No `std::` references in `src/*.rs` (except `extern crate std` under `#[cfg(test)]`).
- No `build.rs`, no proc-macro dependencies.
- Verified with `cargo check --no-default-features`.
