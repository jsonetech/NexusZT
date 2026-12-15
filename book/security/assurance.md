# Security Assurance Manual

## Overview

This manual documents the security posture of NEXUS-ZT Sentinel, including tier guarantees, kill-switch behavior, custody service, and fencing.

## Tier guarantees

| Tier | Component | Mechanism | Honest reporting |
|------|-----------|-----------|------------------|
| E0/E1 | ProtocolEnforcer | Policy signal (atomic bool) | T1 if signal, T0 otherwise |
| E2 | NativeE2Enforcer | seccomp partial (Linux) | T0 on Windows/macOS |
| E3 | Kernel drivers | Deferred (EV cert required) | Not claimed |
| I0–I3 | Isolation | None real (I0) | T0, fail closed |
| A1–A3 | Attestation | Deferred (SEV-SNP/TPM2) | A1 baseline, degrades honestly |
| K1–K2 | Custody | IPC-backed KeyCustodyPort | Sign-only, no read_key |
| K3 | Threshold/resharing | Deferred | Not claimed |

## Kill switch

- Monotonic: `level(t+1) >= level(t)` except signed override.
- `level > 0` ⇒ never `Allow`.
- Transition emits receipt `K0.mode_transition`.
- Actuators: L0 throttle, L1 pause (`set_pass_through_only`), L2 quarantine, L3 freeze (I0 not available → record limitation).
- Override requires verified Ed25519 signature; `target >= current` rejected.

## Custody service (K2)

`nx-signer-service` provides:
- `IpcChannel` with name validation, rate limiting, session timeout.
- `setup_acl()` — rejects `LocalSystem`, empty/shared peers, non-8-byte key_id.
- `verify_platform()` — honest platform capability reporting.

## Fencing (G5)

`FileReceiptSink::append` delegates to `append_fenced`, which:
1. Claims a per-session lease via `claim_lease`.
2. Calls `fenced_append` before the single write site.
3. Stale generation → typed `SinkError`, no fallback write.
4. Ghost writer rejected; JSONL file byte-for-byte unchanged.
