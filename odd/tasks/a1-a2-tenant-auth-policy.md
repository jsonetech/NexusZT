# A1 + A2 — Tenant provisioning authorization and canonical default policy

## Objective
Eliminate the cross-organization tenant management exposure (A1) and fix the invalid default `policy.toml` / risk-tier serde name mismatch (A2) in `nexus-gateway`, with negative tests, before starting A3 (strict verification).

## Problem
- **A1 (CRITICAL):** `POST /v1/tenants`, `GET /v1/tenants`, `GET /v1/tenants/{id}` and `POST /v1/tenants/{id}/rotate-data-key` are registered under `Plane::Tenant` with `OWNER_ONLY`. They never inspect `AuthContext`, resolve the filesystem state from the process-global `NEXUS_ACP_STATE_DIR`, and accept an arbitrary `tenant_id`. Any registered tenant's Owner can list, read, create, or rotate data keys of any other tenant. No `org_id`/`organization_id` exists in `AuthContext`, `users`, or `tenants`, so an organization ownership check cannot be built without a new identity data model.
- **A2 (CRITICAL):** `POST /v1/tenants` wrote `policy.toml` with `limited_art_50`, while `tenant_policy::RiskTier` deserializes `limited_art50` and `high_risk_annex_i_i_i` (from `HighRiskAnnexIII` via `#[serde(rename_all = "snake_case")]`). `bootstrap.rs` calls `TenantPolicyEngine::load_from_dir` and aborts startup on parse error, so creating one tenant could prevent the server from restarting.

## Why
These are the first two blockers in the prioritized 6-step plan from the critical audit (28 Dec 2026). Until A1 and A2 are closed, the build must not be exposed to third parties, and no further verification work (A3) should start on top of an unsafe authorization surface.

## Scope
- **In scope:** `crates/nexus-gateway/src/lib.rs`, `crates/nexus-gateway/src/policy.rs`, `crates/nexus-gateway/src/routes/tenants.rs`, `crates/nexus-gateway/src/tenant_policy.rs`, `crates/nexus-gateway/tests/*`, `tests/ui/contract.test.mjs`, `crates/nexus-agent/src/interceptor.rs` (canonical serde consistency only).
- **Out of scope:** A3 strict verification, `nexus-acp`, `nexus-sentinel`, UI surface changes, new organization data model, push/PR/merge (user-owned), working docs (`docs/NexusZT+ZeroTrust-integrado.md` and other untracked docs remain untouched).

## Constraints
- Red lines preserved: no `unsafe` in `nexus-acp`, no crypto rewrites, `HumanOversight` Kind 10 intact, no skipped audit, `deny.toml` permissive-only.
- Fail-closed: unknown risk tier names must fail deserialization, never default to a permissive tier.
- `tests/route_policy.rs` enforces 1:1 parity between `.route("...")` literals in `lib.rs` and `ROUTE_POLICIES` in `policy.rs`; `tests/ui/contract.test.mjs` enforces dashboard-reference parity. Both must stay green.
- Never run plain `cargo fmt` on this CRLF checkout; always pass `--config newline_style=Windows`.
- RDD is off for this clone (delivery unmanaged under ordinary repository policy).
- Conventional Commits without AI attribution; work-unit commit on this feature branch.

## Actionable checklist
- [x] A1-1: Remove `/v1/tenants`, `/v1/tenants/{id}`, `/v1/tenants/{id}/rotate-data-key` route registrations (`lib.rs`) and their `ROUTE_POLICIES` entries (`policy.rs`); delete or disable `routes/tenants.rs`; remove the stale `ADMIN_ONLY_ROUTES` exemption from `tests/ui/contract.test.mjs`.
- [x] A1-2: Add negative HTTP tests (two registered tenant owners A/B; assert create/list/get/rotate are unavailable/denied to tenant sessions) and verify `route_policy` + UI contract parity.
- [x] A2-1: Add `#[serde(rename = "high_risk_annex_iii")]` to `tenant_policy::RiskTier::HighRiskAnnexIII` (and `nexus-agent::interceptor::AgentRiskTier::HighRiskAnnexIII` for canonical consistency); provide a canonical default `policy.toml` generator using `minimal`, `limited_art50`, `high_risk_annex_i`, `high_risk_annex_iii`.
- [x] A2-2: Add tests that the canonical default policy parses through `TenantPolicyEngine::load_from_dir` and that legacy invalid strings (`limited_art_50`, `high_risk_annex_i_i_i`) fail deserialization.
- [x] A1/A2-3: Run narrow checks (`cargo test -p nexus-gateway --locked`, `-p nexus-agent`, `node --test tests/ui/contract.test.mjs`, clippy, fmt Windows check, `xtask arch`).
- [x] A1/A2-4: Work-unit commit on branch `fix/a1-a2-tenant-auth-policy` with Conventional Commit message and no AI attribution; update this document and its Engram mirror.

## Acceptance criteria
- No tenant session can create, list, inspect, or rotate another tenant via HTTP; the `/v1/tenants*` surface no longer exists for tenant roles.
- All generated/default `policy.toml` risk-tier strings deserialize into `TenantPolicyEngine` without error; invalid tier names fail closed.
- Negative tests prove both A1 and A2 regressions cannot silently return.
- `cargo test -p nexus-gateway --locked` (including `route_policy` and new negative tests), UI contract test, clippy `-D warnings`, and fmt check are green.

## Applicable checks
```sh
cargo test -p nexus-gateway --locked
cargo test -p nexus-agent --locked
node --test tests/ui/contract.test.mjs
cargo clippy -p nexus-gateway -p nexus-agent --all-targets --locked -- -D warnings
cargo fmt --all -- --config newline_style=Windows --check
cargo run -p xtask -- arch
```

## TDD mode
Standard (tests alongside implementation); runner: `cargo test --workspace --locked`. Strict TDD mode is not enabled for this project.

## Delivery
`ask-on-risk`; forecast < 400 authored changed lines; single work-unit commit on `fix/a1-a2-tenant-auth-policy`. Push, PR, and merge remain user decisions.

## Authorized scope
`crates/nexus-gateway/src/{lib.rs,policy.rs,routes/tenants.rs,tenant_policy.rs}`, `crates/nexus-gateway/tests/*`, `tests/ui/contract.test.mjs`, `crates/nexus-agent/src/interceptor.rs`, `odd/tasks/a1-a2-tenant-auth-policy.md`.

## Progress
- 2026-12-28: read-only mapping completed (`explore` ses_d446c9a1effe3P3m5OwsjDG8D5). Key facts: no organization identity exists in `AuthContext`/`users`/`tenants`; `routes/tenants.rs` uses process-global `try_default_state_dir()`; `bootstrap.rs:287-300` aborts startup on `TenantPolicyEngine::load_from_dir` error; `tenant_policy.rs:47-55` serde bug (`high_risk_annex_i_i_i`, `limited_art50`) vs `routes/tenants.rs:248` invalid `limited_art_50`; `nexus-agent/src/interceptor.rs:31` has the same `HighRiskAnnexIII` serde bug while `as_str()` returns canonical.
- Route strategy for A1: **remove** `/v1/tenants*` HTTP surface entirely (no org identity model exists; installation-level tenant provisioning does not belong in a tenant-scoped session route), and remove corresponding `ROUTE_POLICIES` entries and stale UI contract exemption.
- Implementation + negative tests COMPLETE (writer ses_d4467dcf1ffeZCWcODTdKrhEZr, parent spot check all green):
  - A1: removed 3 `/v1/tenants*` routes from `lib.rs`, 3 `ROUTE_POLICIES` entries from `policy.rs`, `pub mod tenants;` from `routes/mod.rs`, deleted `routes/tenants.rs`, removed stale `ADMIN_ONLY_ROUTES` exemption from `tests/ui/contract.test.mjs`. Denied requests fail closed with 403 `forbidden` via `policy::guard` (no MatchedPath on unmatched paths).
  - New negative HTTP test `tests/tenant_admin_surface.rs::tenant_sessions_and_operator_token_cannot_use_removed_provisioning_routes`: two Owners alpha/bravo, positive control `GET /v1/auth/me` and `GET /v1/acp/receipts` = 200; POST/GET `/v1/tenants`, GET `/v1/tenants/{alpha|bravo}`, POST `/v1/tenants/{alpha|bravo}/rotate-data-key` all denied for both sessions and static operator token; no victim tenant directory created.
  - A2: `#[serde(rename = "high_risk_annex_iii")]` on `tenant_policy::RiskTier::HighRiskAnnexIII` and `nexus-agent::interceptor::AgentRiskTier::HighRiskAnnexIII`; `pub fn default_policy_toml(tenant_id: &str) -> String` in `tenant_policy.rs` emits canonical tiers (`minimal`, `limited_art50`, `high_risk_annex_i`, `high_risk_annex_iii`) with TOML string escaping.
  - Tests: `tenant_policy::tests::default_policy_toml_parses_and_loads_from_dir`, `tenant_policy::tests::invalid_risk_tier_names_fail_closed` (`limited_art_50` and `high_risk_annex_i_i_i` both rejected), `interceptor::tests::risk_tier_serde_uses_canonical_valid_risk_tiers` (5 canonical round-trips).
  - Gates: `cargo test -p nexus-gateway --locked` exit 0 (route_policy 4/4, tenant_admin_surface 1/1, lib 394 passed/1 ignored, nexus-bundle 10/10), `cargo test -p nexus-agent --locked` exit 0 (88 passed), `node --test tests/ui/contract.test.mjs` 7/7 pass, `cargo clippy -p nexus-gateway -p nexus-agent --all-targets --locked -- -D warnings` exit 0, `cargo fmt --all -- --config newline_style=Windows --check` exit 0 (after `cargo fmt -p nexus-gateway -- --config newline_style=Windows`), `cargo run -p xtask -- arch` exit 0 (8/8 assertions). Parent spot check: targeted tests 4 runs all exit 0.
  - Already-written bad `policy.toml` files (if any) must be rewritten/deleted by operator before restart; bootstrap fails closed on parse error.
- Next: work-unit commit on `fix/a1-a2-tenant-auth-policy`, then A3 strict verification (separate task, user-owned start).
