# Tier Model E/I/A/K

NEXUS-ZT implements the **DEV-SPEC-00 tier model** with four independent dimensions, each graded 0–3:

| Dimension | Tiers | Meaning |
|-----------|-------|---------|
| **E — Enforcement** | E0–E3 | Policy enforcement mechanism |
| **I — Isolation** | I0–I3 | Process/VM/hardware isolation |
| **A — Attestation** | A1–A3 | Signing/quorum/threshold attestation |
| **K — Key Custody** | K1–K3 | Key wrapping/custody mechanism |

## Base Tier (Built Today)

**E1 / I0 / A1 / K1** across Linux, Windows, and macOS.

## The Golden Rule

> `probe()` decides the real tier; `declared()` is aspiration; if `probe() < declared()` the system degrades and registers the degradation, never lies.

## Per-Tier Details

### E — Enforcement

| Tier | Mechanism | OS Support |
|------|-----------|------------|
| E0 | None | All |
| E1 | ProtocolEnforcer (stub → real signal) | All |
| E2 | AppContainer / Job / WDAC / seatbelt / seccomp / Landlock | Windows / Linux / macOS |
| E3 | eBPF LSM / minifilter / ESF (opt-in, hardware-gated) | Linux (EPYC for SEV-SNP) |

### I — Isolation

| Tier | Mechanism | OS Support |
|------|-----------|------------|
| I0 | None (not available → record limitation) | All |
| I1 | Process isolation | All |
| I2 | VM (KVM / Hyper-V / VZ) | Linux / Windows / macOS |
| I3 | Hardware (SEV-SNP / TPM2 / SE) | Linux (EPYC) |

### A — Attestation

| Tier | Mechanism |
|------|-----------|
| A1 | Single signer (Ed25519, quote/verify) |
| A2 | Quorum (k-of-n Ed25519 signature aggregation) |
| A3 | Threshold (Lagrange reconstruction — deferred, S7) |

### K — Key Custody

| Tier | Mechanism |
|------|-----------|
| K1 | Software (SE-wrapped P-256; sign only, no read_key) |
| K2 | Dedicated service (IPC + ACL; LocalSystem denied) |
| K3 | HSM/SE-sealed (zeroization/rotation) |

## See Also

* [Architecture Overview](./architecture.md)
* [Diagrams](./diagrams.md)
