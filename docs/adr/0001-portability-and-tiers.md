# ADR 0001: Portability, Tiered Assurance Model (E, I, A, K), and Regulatory Boundary

- Status: Accepted
- Date: 2026-12-14

## Context
NEXUS-SENTINEL must run as a single product across Linux, Windows, and macOS without fragmenting into three separate codebases or claiming unverified kernel/hardware guarantees.

## Decision
1. **Invariant vs Mechanism**: Policy evaluation, receipt chaining, canonicalization, monotonic kill-switch logic, and fail-closed semantics live in pure, portable crates (`nexus-acp`, `nx-assurance`, `nx-receipt-format`). Platform mechanisms live behind ports in `nx-platform`.
2. **Tiered Posture `(E, I, A, K)`**:
   - `Enforcement` (E0..E3), `Isolation` (I0..I3), `Attestation` (A0..A3), `KeyCustody` (K0..K3).
   - `probe()` determines the actual runtime tier; `declared()` is only the target. If `probe() < declared()`, the runtime degrades honestly and records the verified tier in a `Posture` receipt.
3. **Regulatory Boundary**: The product is strictly an **evidence and policy control layer**. It never holds funds, settles payments, or acts as a money transmitter.
4. **Backward Compatibility**: All new receipt fields (`postureRef`, `predecessorRef`, `SessionEnd`) are optional and omitted when absent, preserving byte-for-byte parity with the 18 frozen vectors (13 `v1.1` + 5 `v1.2`).
