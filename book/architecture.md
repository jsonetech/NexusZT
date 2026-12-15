# Architecture

NEXUS-ZT Sentinel is a portable policy enforcement platform built on the NEXUS-ACP protocol. It separates the **invariant** (portable, deterministic, verifiable: NEXUS-ACP policy, evidence chain, canonical_strict+Ed25519 receipts, kill-switch monotonicity, CUSUM/EWMA anomaly detection, fail-closed behavior) from the **mechanism** (platform-specific: eBPF/AppContainer/Sandbox, KVM/Hyper-V/VZ, SEV-SNP/TPM2/SE, HSM/TPM-sealed/SE-wrapped key custody).

> Lo que se vende es el invariante; se instala el mecanismo.

## Core principles

1. **Probe vs declare**: `probe()` decides the real tier; `declared()` is aspiration. If `probe() < declared()`, the system degrades honestly and records it — never lies.
2. **Fail-closed**: Every enforcement port fails closed when its mechanism is unavailable.
3. **Tier honesty**: No adapter reports a tier higher than its actual mechanism. Absent mechanisms report `T0` and fail closed.
4. **Additive change**: New crate additions (`nx-assurance`, `nx-platform`, `nx-runtime`, `nx-crypto-ct`, `libs/nx-receipt-format`) are strictly additive; no existing behavior is removed.

## Workspace layout

| Area | Crates / libs |
|------|---------------|
| Core policy | `nexus-acp`, `nexus-acp-wire`, `nexus-acp-nexus` |
| Assurance | `nx-assurance` (kill, quorum, measurement, posture, anomaly) |
| Platform | `nx-platform` (OS-specific enforcement adapters) |
| Runtime | `nx-runtime` (probe wiring, posture emission, sink) |
| Crypto | `nx-crypto-ct` (constant-time primitives, `#![no_std]`) |
| Receipts | `libs/nx-receipt-format` (schema: Decision, Observation, AuditGap, Posture, SessionEnd) |
| Gateway | `nexus-gateway` (network/dashboard, delegates ACP to `nexus-sentinel`) |
| Sentinel binary | `nexus-sentinel` (ACP/enforcement entry points, no network/secrets deps) |
| Signer service | `nx-signer-service` (K2 custody, IPC channel, ACL setup) |
| Build tooling | `xtask` (architecture gates, TCK runner) |

## Tier model E/I/A/K (0–3)

- **E** Enforcement: `ProtocolEnforcer` (E1 baseline), `NativeE2Enforcer` (E2 stub → T0 honest), E3 deferred (kernel drivers, EV cert)
- **I** Isolation: I0 baseline (no real isolation → T0), I1–I3 deferred (hypervisor/container)
- **A** Attestation: A1 baseline, A2–A3 deferred (hardware attestation, SEV-SNP/TPM2)
- **K** Custody: K1 baseline, K2 via `nx-signer-service` (IPC-backed KeyCustodyPort), K3 deferred (threshold/resharing)

## Guarantees (graduated)

- **S0 ADR**: Architecture decision record, no code (~2 days)
- **S1**: `nx-assurance` pure Rust (~1 week)
- **S2**: `nx-platform` E1/I0/A1/K1 across 3 OS (~1 week)
- **S3**: Posture receipt end-to-end (~3 days)
- **S4–S7**: Deferred pending hardware/certificates
