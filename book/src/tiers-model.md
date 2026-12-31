# Tier Model E/I/A/K

NEXUS-ZT records posture as four independent dimensions, each graded 0–3: **E** enforcement, **I** isolation, **A** attestation, **K** key custody. The product detects at runtime which tier is active and **records it in the evidence**. It never claims a tier it does not have.

Source: `docs/NEW-DEV-SPEC-00.md` §1, §4, §5.

## Canonical tiers

| Tier | E · Enforcement | I · Isolation | A · Attestation | K · Key custody |
|---|---|---|---|---|
| **3** | Authoritative kernel: eBPF LSM / WFP+minifilter+ObCallbacks / ESF | Hardware-isolated microVM / dedicated host *(unikernel track retired)* | Confidential TEE: SEV-SNP / TDX | External HSM, threshold shares |
| **2** | Authoritative OS sandbox: seccomp+Landlock+ns / AppContainer+Job+RestrictedToken+WDAC / Sandbox profile | Hardware VM: Firecracker / Hyper-V / Virtualization.framework | Hardware-root quote: TPM 2.0 / Secure Enclave / VBS | Hardware-bound key: TPM-sealed / SE-wrapped / VBS |
| **1** | Protocol mediation (what `nexus-acp-wire` does today) | Process sandbox | Measured image hash + signed manifest | OS store: Keychain / Credential Manager / keyring |
| **0** | Observation only (`Observe`) | None | None | File + argon2id |

## The golden rule

> `probe()` decides the real tier; `declared()` is only the aspiration. If `probe() < declared()`, the system **degrades and registers the degradation**. It never lies.

The runtime posture is a `Posture { enforce, isolation, attest, custody }` tuple of `Tier` values, reconciled by `probe_runtime_posture` and persisted as a signed posture receipt.

## Current posture

The base built today is **E1 / I0 / A1 / K1 on all three operating systems** (observed and verified in DEV-SPEC-00 delivery). SENTINEL does not replace that base: it adds the higher tiers as backends.

- A Windows client can reach E2/I2/A2/K2.
- A Linux host on AMD EPYC can reach E3/I3/A3/K3.

Same conceptual binary, same chain, same policy, different **verified guarantee**.

## Per-OS capabilities

| Capability | Linux | Windows | macOS |
|---|---|---|---|
| **E3** kernel | eBPF LSM (Aya) — needs `CONFIG_BPF_LSM` + `lsm=bpf` | WFP callout + minifilter + ObRegisterCallbacks — needs EV cert and Microsoft attestation signing | Endpoint Security Framework — needs an Apple-approved entitlement |
| **E2** sandbox | seccomp-bpf + Landlock (≥5.13) + namespaces + cgroup v2 | AppContainer + Job Objects + Restricted Token + WDAC — no driver | Sandbox (seatbelt) profile + entitlements — no ESF |
| **E1** protocol | `nexus-acp-wire` ✅ | `nexus-acp-wire` ✅ | `nexus-acp-wire` ✅ |
| **I3** dedicated | Retired (unikernels discarded) | Not native | Not native |
| **I2** VM | Firecracker + KVM | Hyper-V / WHVP — not on Windows Home | Virtualization.framework (macOS 11+) |
| **I1** process | ns + cgroups | AppContainer + Job | Sandbox profile |
| **A3** TEE | SEV-SNP (AMD EPYC) / TDX (Intel) | VBS/HVCI if hardware and edition allow | — |
| **A2** hardware root | TPM 2.0 quote | TPM 2.0 via CNG / VBS attestation | Secure Enclave (P-256) |
| **A1** measurement | hash + manifest ✅ | hash + manifest ✅ | hash + manifest ✅ |
| **K2** hardware | TPM-sealed + kernel keyring | CNG Platform Crypto Provider (TPM) | SE-wrapped |
| **K1** OS | keyring / Secret Service | Credential Manager / DPAPI | Keychain |
| Monotonic time | `CLOCK_MONOTONIC` | `QueryPerformanceCounter` | `CLOCK_MONOTONIC_RAW` |
| Entropy | `getrandom(2)` | `BCryptGenRandom` | `SecRandomCopyBytes` |
| Memory | `mlock` + `RLIMIT_CORE=0` + `PR_SET_DUMPABLE=0` | `VirtualLock` + WER off + mitigation policy | `mlock` (low limit) + `RLIMIT_CORE=0` |

## Planned by phase

| Phase | Adds |
|---|---|
| S4 | E2 native per OS; kill switch with real actuators |
| S5 | A2/K2 hardware (TPM 2.0, Secure Enclave wrapping) with real detection |
| S6 | I2 isolation (Firecracker / Hyper-V / Virtualization.framework); forensic snapshot on freeze |
| S7 (deferred) | E3 opt-in + A3 + interactive threshold quorum; requires drivers, entitlements, or specific hardware |

L4 (zero-knowledge proofs) is explicitly deferred: deterministic policy already provides correctness, and ZK would add privacy, not correctness.

## See also

* [Architecture Overview](./architecture.md)
* [Sentinel Assurance](./sentinel-assurance.md)
* [Diagrams](./diagrams.md)
