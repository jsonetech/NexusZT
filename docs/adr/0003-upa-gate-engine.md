# ADR 0003: UPA-2027 as a Pure Rust State and Gate Engine

- Status: Accepted
- Date: 2026-12-16

## Context
The UPA-2027 playbook is the production engine. It defines phases (`P00`..`P15`),
artifacts (`ART-01`..`ART-28`), quality gates (`QG-00`..`QG-15`), roles
(`RA`, `RS`, `RC`, `RG`), operating modes, and `PROJECT_STATE`. Its decisions must be
deterministic, replayable, and auditable, and a person must remain accountable for
every approval.

## Decision
1. Model UPA-2027 as a **pure state machine plus gate evaluator** in `upa-core`:
   transitions take `PROJECT_STATE` and evidence as input and return a decision
   (allowed/blocked) with reasons. No I/O, clock, or environment access.
2. **Gate evidence is signed and auditable**: every gate decision is recorded as
   append-only evidence tied to the inputs that produced it, signed through the
   workspace's receipt and signing facilities, so a decision can be replayed and
   verified after the fact.
3. **Human sign-offs are never automated**: the engine may evaluate readiness and
   report what is missing, but role approvals (`RA`, `RS`, `RC`, `RG`) are recorded
   as explicit human evidence. The engine never fabricates, infers, or auto-fills an
   approval.

## Consequences
- Gate behavior is unit-testable with plain data; no mocks for the network.
- The evidence store and signing keys live in adapters, keeping the core portable.
- A blocked gate fails closed: missing or invalid evidence blocks, it never warns
  and proceeds.
- Audit tooling can re-evaluate any historical decision from stored evidence.

## Alternatives
- **Rules interpreted from YAML/JSON at runtime**: rejected because untested rule
  edits could change enforcement without a code review.
- **Playbook as documentation only**: rejected because gates would not be
  enforceable or auditable.
- **Automated sign-off when all checks pass**: rejected because accountability
  cannot be delegated to the engine.
