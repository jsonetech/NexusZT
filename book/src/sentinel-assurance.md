# Sentinel Assurance

Sentinel assurance provides graduated guarantees across the four tier dimensions (E/I/A/K) with honest degradation: the product always records the guarantee it actually has.

Sources: `docs/NEW-DEV-SPEC-00.md` §5–§10, implemented behavior in `nx-assurance`, `nx-platform`, `nx-runtime`, `nx-crypto-ct` and `libs/nx-receipt-format`.

## Posture receipt

The posture is recorded additively so the frozen receipt vectors keep passing byte-to-byte:

- `ReceiptKind::Posture` is a **new kind**, emitted at session start and on every posture change.
- `kind: "posture"` carries `{ e_tier, i_tier, a_tier, k_tier, platform, probe_evidence }`.
- `decision` and `observation` reference it through an **optional** `postureRef: Option<{ seq, hash }>`.
- The field is **omitted** when absent (never emitted as `null`): the canonical bytes of a v1.2 receipt without `postureRef` are identical to the current ones, so the frozen vectors remain valid.
- The posture receipt uses the same v1.2 domain: it is a *kind*, not a new version.
- New vectors are added only for `kind="posture"`; the vector-count assertion (`assert_eq!(vecs.len(), N)`) is updated, never relaxed.

Attestation degrades, it never lies: without SEV-SNP it reports a TPM quote (A2), without a TPM a signed measurement (A1). The real tier goes in the posture receipt, so the buyer sees what they actually bought.

## Kill switch

### Pure logic (`nx-assurance::kill`, Kani-verifiable)

- **Monotonicity**: `level(t+1) >= level(t)` except through a signed override.
- **Invariant**: `level > 0` ⇒ the response is never Allow.
- **Invariant**: every transition emits a `K0.mode_transition` receipt.

### Actuators (`EnforcementPort`, per platform)

| Level | E1 (protocol) | E2 (OS sandbox) | E3 (kernel) |
|---|---|---|---|
| **L0 throttle** | rate limit in the proxy | Job CPU limit / cgroup `cpu.max` / sandbox | BPF map rate limit |
| **L1 pause** | `set_pass_through_only` (already exists) | restricted token deny-write | BPF `file_open` deny `O_WRONLY` |
| **L2 quarantine** | revoke session + K0 | AppContainer without network / sandbox deny network | BPF `socket_connect` deny + identity revoke |
| **L3 freeze** | `IsolationPort.freeze()` → forensic snapshot | same | same |

Freeze at **I0** is not available: the limitation is registered in the receipt instead of being silently ignored. The kill-switch state machine is the same on all three OS; what changes is how much each tier can actually prevent, and that is what the receipt records.

### Signed override

- Signer identity: `SignerId = [u8; 32]`.
- Canonical message: domain-separated `nexus-assurance/kill-override/v1\0` + current `u8` + target `u8` + reason length + reason + signer id.
- `verify_strict` performs real Ed25519 verification.
- Rejects empty, forged or unsigned signatures, and `target >= current`.
- `permits_allow()` is honored only at the Operational level.

## Quorum (k-of-n)

- `QuorumPort` trait with `verify_quorum`.
- `Ed25519Quorum` verifies k distinct Ed25519 signatures through k-of-n aggregation.
- Duplicate signers are rejected via `BTreeSet`.
- **Honest design note**: this is signature aggregation, **not** Shamir/Lagrange secret reconstruction (user-approved decision, 2026-12-14). The specification's A3 threshold-share design remains deferred (S7).

## Measurement manifest

- `Manifest` struct with `ManifestEntry` items.
- `canonical_bytes`: entries sorted by name, length-prefixed fields, fixed 32-byte digest.
- `verify_manifest` is fail-closed: it rejects duplicate or empty names, count mismatch, and digest mismatch.

## No-std compliance

- `nx-assurance`: `#![no_std]` + `extern crate alloc`; no `std::` in production code.
- `nx-crypto-ct`: `#![no_std]` + `#![forbid(unsafe_code)]`.
- Verified by the `xtask` architecture assertions (`assert_no_std`, `assert_no_std_paths`), which the `arch` gate runs.

## CI coverage required by the specification

The specification requires one product with a three-OS matrix:

| Job | Requirement |
|---|---|
| Core invariants | Runs on ubuntu, windows and macos. `cargo test -p nexus-acp -p nx-assurance` plus byte-for-byte ACP vector parity: canonicalization **must** be identical cross-platform. |
| CT verification | Linux only (BINSEC runs nowhere else), always `no_std`: cross-compile to ELF for the three targets and run `cargo checkct` on `nx-assurance`. |
| TCK lanes | Lanes A, B, C × three OS, with a Rust conductor and runner (`xtask tck`). |
| Posture degradation | Force each tier downward (no KVM, no TPM, no eBPF...), assert `probe()` returns the real tier, the posture receipt records it, and policy fails closed according to that tier. |

The degradation test is what makes the product honest: without it, the tier model is marketing.

Repository CI as currently configured runs format, Clippy, tests and UI checks on Ubuntu and Windows in `.github/workflows/ci.yml`, plus WASM, cargo-deny, smoke boot, mdBook, best-effort cross builds and the documentation check. The core-invariant matrix, including the frozen ACP vector check, runs on Ubuntu, Windows **and macOS** in `.github/workflows/sentinel-ci.yml` on every pull request. The dedicated posture-degradation job is still a specification target: verify its presence before claiming it.

## Real blockers

| OS | Blocker | v0.1 consequence |
|---|---|---|
| Windows | Kernel driver needs EV certificate + Microsoft signing | E3 out; E2 with AppContainer+Job |
| Windows | Hyper-V absent on Home edition | I2 unavailable → I1; detect edition |
| Windows | Service runs as LocalSystem by default | **Use a dedicated account**; least privilege |
| macOS | ESF entitlement needs Apple approval | E3 out; E2 with sandbox profile |
| macOS | Secure Enclave only does P-256 | SE wraps keys; receipts stay Ed25519 |
| macOS | Notarization + hardened runtime mandatory | Entitlements declared; cannot distribute without them |
| macOS | Low `RLIMIT_MEMLOCK` by default | Partial `mlock` → registered degradation |
| Linux | eBPF LSM not enabled by default on many distros | Detect `CONFIG_BPF_LSM` + `lsm=`; degrade to E2 |
| Linux | Firecracker needs `/dev/kvm` | Detect permissions; no KVM → I1 |
| Linux | SEV-SNP only on AMD EPYC + specific kernel | A3 is the exception, not the rule |
| All | BINSEC is Linux-only and `no_std`-only | CT verification is Linux-only even when the target is another OS |

These constraints drive three design decisions: v0.1 uses no drivers or special entitlements (D1), the Secure Enclave only wraps keys and never signs receipts (D2), and attestation degrades instead of lying (D3).

## See also

* [Architecture Overview](./architecture.md)
* [Tier Model E/I/A/K](./tiers-model.md)
* [Receipt Integrity](./security/receipt-integrity.md)
* [Diagrams](./diagrams.md)
