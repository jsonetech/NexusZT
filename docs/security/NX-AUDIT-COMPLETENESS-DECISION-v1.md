# ADR NX-AUDIT-001: Audit Both Decisions and Operations

- **Status:** Accepted
- **Date:** 2026-12-12
- **Scope:** `nexus-acp` (receipt schema v1.2), `nexus-acp-wire` (`PolicyGate`), `docs/security/`

## Context

The ACP specification states that *"The Agent MAY request permission"* and *"the Agent performs its own operations"*. A coding agent can invoke `fs/*` or `terminal/*` without issuing `session/request_permission`. Auditing only permission requests leaves a systematic blind spot in the audit trail.

## Decision

**NEXUS-ZT / `nexus-acp` audits BOTH decisions and operations.**

- **Commercial claim:** *"Verifiable cryptographic traceability of what the agent decided and executed."*
- **Schema delta (`v1.2`, domain `b"nexus-acp/receipt/v1.2\0"`):**
  - `kind`: `"decision" | "observation" | "audit_gap"`
  - `decisionRef`: `{ seq, requestHash } | null`
  - `policyVerdict`: `"observed"` for observations, `"gap"` for overflow declarations
  - `decidedBy`: `"agent"` for agent-initiated operations without a permission gate decision
  - `redaction`: `"hash-only"` by default for observations (never stores raw file content or command secrets)
- **Binding verification (`NX-AUDIT-007`):**
  - Unpermissioned operation with no prior approval → `O1.observed_no_permission`
  - Executed target matches approved decision → `O2.observed_after_decision`
  - Executed target differs from approved decision → `O3.binding_violation` (linked via `decisionRef`)
- **Sink overflow semantics (`NX-AUDIT-008`):**
  - Never silently drop observations or break the hash chain.
  - Record `(fromSeq, lostCount)` on overflow and emit a signed `G1.audit_gap` receipt upon recovery.
- **Enforcement posture:** Observe-only by default. Blocking unpermissioned operations requires explicit shadow-mode calibration first.

## Backwards Compatibility

All **13 frozen `v1.1` golden vectors** remain untouched and verified under `b"nexus-acp/receipt/v1.1\0"`. Verification dispatches strictly on `receipt["v"]`.
