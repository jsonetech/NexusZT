# Feature: Tenant Personalization (Fase 2)

## Objective
Extend NexusZT with per-tenant policy enforcement and tenant-scoped storage kernel, enabling each tenant to have its own VerifyPolicy, role-action mapping, receipt-kind assignment, TSA/DoubleSigner requirements, and amount thresholds. This is the foundation for the NAP Agent Attestation Platform middleware (Fase 1 Tool Interceptor runs against it).

## Problem
The Tool Interceptor (Fase 1) needs a per-tenant `VerifyPolicy` to decide whether a tool call is authorized, blocked, or pending human oversight. Currently `nexus-acp::verify_policy::VerifyPolicy` only covers checkpoint signature algorithms (trusted_algs, min_signatures) — not tenant-specific tool enforcement. Tenant isolation exists (`TenantScope`, `PayloadStore`, `AuthContext`) but there is no per-tenant policy engine, no tenant provisioning API, and no data-key rotation.

## Why
- The Fase 1 Tool Interceptor (14-step `intercept()`) requires `VerifyPolicyEngine` per tenant to classify risk, determine `ReceiptKind` (8..=13), check `requires_tsa`/`requires_double_signer`, and enforce `human_oversight_threshold_bps`.
- Each tenant needs its own `policy.toml` with roles (Owner, Operator, Verifier, Auditor) mapped to actions (trade, diagnose, browse, click, etc.) with receipt kinds and thresholds.
- Data-key rotation per tenant is needed for crypto-shredding (GDPR) and compliance.

## Scope
**In scope:**
1. `TenantVerifyPolicy` struct in `nexus-acp` (or `nexus-gateway`): version, tenant_id, roles map, actions map, log_vkey
2. `TenantPolicyEngine`: loads `policy.toml` per tenant, evaluates tool calls against roles/actions, returns `InterceptResult`-compatible decision
3. Tenant provisioning API: `POST /v1/tenants`, `GET /v1/tenants/{id}`, `GET /v1/tenants` (Owner only)
4. Per-tenant data key rotation: `POST /v1/tenants/{id}/rotate-data-key`
5. Integration with existing `TenantScope` (directory per tenant, signing key, data key, payload store)
6. Unit tests for all new code

**Out of scope:**
- Changing existing `VerifyPolicy` for checkpoints (that is F1/crypto-agility, separate)
- UI widgets for tenant management (F3)
- Multi-tenant NAP Core deployment (F4)

## Constraints
- Apache-2.0 license; keep SPDX headers on new files
- deny.toml: only permissive licenses (no AGPL, MPL-2.0, etc.)
- Toolchain 1.100.1, edition 2021
- `cargo fmt --all -- --config newline_style=Windows --check` on Windows
- `cargo clippy --workspace --all-targets --locked -- -D warnings`
- `cargo test --workspace --locked`
- No `unsafe` in `nexus-acp` (forbid(unsafe_code))
- Tenant IDs: ASCII letters, digits, `-`, `_`; 1..=128 chars (existing `TenantScope::is_safe_component`)
- Fail-closed: if tenant policy not found, block
- Data key: 32 bytes URL-safe base64, 43 chars (existing `PAYLOAD_DATA_KEY_FILE`)
- Each tenant has independent receipt log, signing key, data key, payload store

## Actionable Checklist (stable task IDs)
- [ ] TP-1: Add `TenantVerifyPolicy` struct + `TenantPolicyEngine` to `nexus-gateway/src/tenant_policy.rs` (roles, actions, receipt_kind, requires_tsa, requires_double_signer, max_amount_bps, human_oversight_threshold_bps)
- [ ] TP-2: Add `policy.toml` loader for per-tenant policy (from tenant dir or config)
- [ ] TP-3: Add tenant provisioning routes: `POST /v1/tenants`, `GET /v1/tenants/{id}`, `GET /v1/tenants` (Owner only, `policy.rs`)
- [ ] TP-4: Add data key rotation endpoint: `POST /v1/tenants/{id}/rotate-data-key`
- [ ] TP-5: Wire `TenantPolicyEngine` into `AppState` and `bootstrap.rs` startup
- [ ] TP-6: Unit tests for policy engine (authorized, blocked, pending human oversight, missing policy)
- [ ] TP-7: Run `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`
- [ ] TP-8: Commit all changes on feature branch with Conventional Commit

## Acceptance Criteria
- A tenant can be provisioned via API and gets its own directory with signing key + data key
- A tenant's `policy.toml` can define roles → actions → receipt kinds with thresholds
- The policy engine returns Authorized/Blocked/PendingHumanOversight correctly
- Missing tenant policy → Blocked (fail-closed)
- Data key rotation creates a new key without replacing the old one until confirmed
- All checks pass: fmt, clippy, tests

## Applicable Checks
- `cargo test -p nexus-gateway --locked`
- `cargo clippy -p nexus-gateway --all-targets --locked -- -D warnings`
- `cargo fmt --all -- --config newline_style=Windows --check`

## Authorized Scope
`crates/nexus-gateway/src/tenant_policy.rs` (new), `crates/nexus-gateway/src/routes/tenants.rs` (new), `crates/nexus-gateway/src/policy.rs` (extend), `crates/nexus-gateway/src/bootstrap.rs` (extend), `crates/nexus-gateway/src/lib.rs`/`main.rs` (wire routes)

## Progress
- Created: feature document (this file)
- Next: TP-1 implementation

## Rationale
Per-tenant policy is the missing link between Fase 1 Tool Interceptor and multi-tenant NAP Core. Without it, every tenant shares the same enforcement rules, which violates the blueprint's "un log y una clave por workspace" principle extended to policy.