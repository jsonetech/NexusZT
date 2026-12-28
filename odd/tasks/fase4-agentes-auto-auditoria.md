# Feature: Fase 4 - Agentes y auto-auditoría

## Objective
Complete Fase 4 of the NexusZT roadmap: agent-driven evidence generation, receipt-driven self-audit, and Agent-First Public API. Connect Tool Interceptor (Fase 1), tenant policy (Fase 2), and Evidence Plane storage/UI (Fase 3) into an agent-first architecture where every agent action is sealed, signed, and auditable via NexusZT receipts.

## Problem
Fase 1-3 established the Tool Interceptor, per-tenant policies, and Evidence Plane storage. Fase 4 needs to:
- Enable agents to generate receipts for every tool call (ReceiptDrivenSelfAudit)
- Build Agent-First Public API (A2A agent card + MCP tools, feature-gated, never in sentinel)
- Implement self-audit loop where agents verify their own receipts via nexus-verify
- Connect RetentionSeal (Kind 13) and D2 checkpoints for agent self-audit evidence
- Integrate HumanOversight (Kind 10) with agent actions requiring approval

## Scope
**In scope:**
1. ReceiptDrivenSelfAudit core in nexus-verify (RetentionSeal Kind 13 + D2 checkpoints for self-audit)
2. Agent-driven evidence generation (nexus-agent integration with receipt generation)
3. AgentFirstPublicAPI: A2A agent card `/.well-known/agent-card.json` + nexus-mcp tools (feature-gated `a2a`, never in sentinel)
4. Self-audit loop: agent queries its own receipts and verifies them offline
5. HumanOversight integration for high-risk agent actions
6. Tests for Fase 4 components

**Out of scope:**
- New Evidence Plane widgets (F3)
- Cross-crate refactoring outside Fase 4 scope
- Strands framework implementation (external Python, not Rust workspace)

## Constraints
- Apache-2.0, SPDX headers on new files
- deny.toml: permissive licenses only
- Toolchain 1.100.1, edition 2021
- cargo fmt --all -- --config newline_style=Windows --check
- cargo clippy --workspace --all-targets --locked -- -D warnings
- cargo test --workspace --locked
- No unsafe in nexus-acp
- nexus-a2a feature-gated, NEVER linked into nexus-sentinel
- HumanOversight Kind 10 mandatory for high-risk actions

## Actionable Checklist (stable task IDs)
- [x] F4-1: ReceiptDrivenSelfAudit - RetentionSeal Kind 13 + D2 checkpoint self-audit in nexus-verify
- [x] F4-2: Agent-driven evidence generation - nexus-agent receipt generation integration
- [x] F4-3: AgentFirstPublicAPI - A2A agent card endpoint + nexus-mcp verifier tools
- [x] F4-4: Self-audit loop - agent queries and verifies own receipts offline
- [x] F4-5: HumanOversight integration for agent actions (Kind 10)
- [x] F4-6: Tool Interceptor integration with agent session loop
- [x] F4-7: Run cargo test --workspace --locked
- [x] F4-8: Run cargo clippy -D warnings and cargo fmt --check
- [x] F4-9: Commit all changes on feature branch

## Acceptance Criteria
- Every agent tool call generates a signed receipt (Kind 8-13)
- Self-audit verifies receipts offline via nexus-verify
- A2A agent card served at /.well-known/agent-card.json (feature-gated)
- nexus-mcp read-only verifier tools work with agent receipts
- HumanOversight (Kind 10) blocks high-risk actions until approved
- All tests pass, clippy clean, fmt clean

## Applicable Checks
- cargo test -p nexus-verify --locked
- cargo test -p nexus-agent --locked
- cargo test -p nexus-a2a --locked
- cargo test -p nexus-mcp --locked
- cargo test --workspace --locked
- cargo clippy --workspace --all-targets --locked -- -D warnings
- cargo fmt --all -- --config newline_style=Windows --check

## Authorized Scope
crates/nexus-agent/*, crates/nexus-a2a/*, crates/nexus-mcp/*, crates/nexus-verify/src/checkpoint_note.rs, crates/nexus-gateway/src/routes/admin.rs, crates/nexus-gateway/src/routes/a2a.rs, crates/nexus-gateway/src/evidence/*

## Progress
- Created: feature document (this file)
- F4-1 done: `nexus-verify/src/checkpoint_note.rs` adds the receipt-driven
  self-audit: `verify_receipt_self_audit` (strict Evidence-Plane envelope
  audit for kinds 8..=13 incl. RetentionSeal Kind 13 commitment shape + D2
  quorum with log signature 0x01/68B, Ed25519 cosig 0x04/76B, ML-DSA-44
  0x06/2432B, distinct-operator dedup, split-view fail-closed, anchored-root
  binding), `audit_agent_receipt_envelope` (envelope-only entry for F4-4),
  `agent_evidence_kind_code`, `SelfAuditInput`/`SelfAuditVerdict`/
  `SelfAuditFailure`, `AGENT_EVIDENCE_KINDS`; 8 new lib tests.
- F4-2 done: `nexus-agent/src/receipts.rs` (domain-separated `intent_hash`,
  zero-float canonical `AgentToolReceipt` payload with no raw args,
  `build_agent_receipt_payload`) + `nexus-agent/src/interceptor.rs` ports
  (`ToolInterceptorPort`, `ReceiptArchivePort`, `OversightGatePort`,
  `ToolRiskClassifier`, `InterceptDecision`, `AgentToolCall`,
  `AgentRiskTier`); gateway adapter in
  `nexus-gateway/src/evidence/agent_bridge.rs` seals through the canonical
  seal path (Ed25519 + ML-DSA-65 when configured).
- F4-3 verified + fixed: nexus-a2a (3 tests) and nexus-mcp (7 tests) pass;
  agent card at `/.well-known/agent-card.json` with ETag/Cache-Control and
  tenant isolation confirmed. Fixed a latent bug: `verify_receipt_strict`
  whitelists only kinds 1..=7, so Evidence-Plane receipts (8..=13) were
  rejected by the A2A bridge and the MCP verifier. Added
  `nexus-gateway/src/evidence/receipt_verify.rs` (`verify_evidence_receipt`)
  and routed `nexus-mcp`'s `verify_attestation` through
  `nexus_verify::audit_agent_receipt_envelope` for kinds 8..=13 (nexus-acp
  untouched per red line).
- F4-4 done: `nexus-agent/src/self_audit.rs` (`SelfAuditor::audit_recent`
  envelope + chain audit, `audit_with_checkpoint` D2 quorum + root binding,
  `audit_inclusion_proof` RFC 9162 delegate); gateway
  `GatewayReceiptArchive` fetches the agent's own sealed receipts through the
  correlation index + canonical log; 8 new tests.
- F4-5 done: `resolve_decision` fail-closed rules (pending without gate /
  gate error / rejection / expiry all cancel; only approval proceeds),
  `GatewayOversightGate` polls the durable Art. 14 queue (Annex III actions
  get `requires_dual_control`, Art. 14(5) two distinct reviewers enforced by
  the existing ack-then-decide flow, which seals the Kind 10 receipt);
  7 interceptor tests + 4 gate tests.
- F4-6 done: `NexusAgent::new_with_interceptor` registers an async
  `BeforeToolCall` hook: classify -> intercept -> seal -> decide; blocked
  calls cancelled, high-risk calls wait on the oversight gate; session chain
  (`previous_receipt_id`) tracked across calls; `GatewayAgentInterceptor`
  evaluates `TenantPolicyEngine` and seals authorized/blocked/pending
  attempts; 3 bridge mapping tests.
- Known gap (out of authorized scope): `bootstrap.rs` still builds the agent
  with `NexusAgent::new` (no interceptor). Wiring the live gateway agent to
  `new_with_interceptor` + `AgentPorts` (built from `AppState.tenant_policy_engine`,
  `GatewayAgentInterceptor`, `GatewayReceiptArchive`, `GatewayOversightGate`)
  is a follow-up touching bootstrap/state, which this feature's Authorized
  Scope excludes.
- F4-7 done: `cargo test --workspace --locked` — every test binary passes
  except the documented pre-existing failure `route_policy::every_registered_
  route_has_a_policy_entry` (routes without a policy entry: `/a2a/jsonrpc`,
  `/a2a/rest/{*path}` — Track A PR #112, feature-gated, not a regression;
  this phase adds no routes). Per-crate new-test totals: nexus-verify +8,
  nexus-agent +22 (incl. 2 end-to-end hook tests proving blocked calls are
  cancelled before execution), nexus-mcp +4, gateway evidence +13.
- F4-8 done: `cargo clippy --workspace --all-targets --locked -- -D warnings`
  clean; `cargo fmt --all -- --config newline_style=Windows --check` clean;
  `cargo run -p xtask -- arch` passes; CBOM matches the baseline (22
  components); WASM ABI check passes; UI tests 494/495 (the single failure is
  the pre-existing tenant-route dashboard contract gap from Fase 2, unrelated
  to this phase).
- F4-9 done: committed on `feat/tenant-personalization` as `77314d1`
  (feat(agent): receipt-driven self-audit and Tool Interceptor
  integration; 18 files, +3640/-45).

## Rationale
Fase 4 bridges the agent layer with NexusZT's receipt-driven audit trail, enabling agent-first architecture where every action is cryptographically sealed and self-auditable.