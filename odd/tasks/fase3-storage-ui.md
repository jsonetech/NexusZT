# Feature: Fase 3 - Almacenamiento y UI especializados

## Objective
Complete Fase 3 of the NexusZT roadmap: specialized storage (Evidence Plane per-tenant isolation, WORM/S3 archival, HA PostgreSQL adapters) and specialized UI (Control Center dashboard widgets, CSP enforcement, layout validation). Connect tenant policy (Fase 2) with Evidence Plane storage per tenant.

## Problem
Fase 2 created per-tenant policy engines and provisioning. Fase 3 needs to ensure:
- Each tenant has isolated Evidence Plane storage (acp-evidence.sqlite3 per tenant)
- The 16 /v1/evidence/* routes are fully implemented and connected to per-tenant stores
- The 4 CSP-safe Evidence Plane widgets (evidence.inventory, evidence.oversight, evidence.timeline, evidence.annex4) work with their endpoints
- Layout validation governs widget placement per tenant profile capabilities
- WORM archival and backup endpoints work per tenant

## Scope
**In scope:**
1. Verify all 16 /v1/evidence/* routes are implemented and connected to per-tenant Evidence Store
2. Connect tenant_scope with evidence store path (each tenant gets acp-evidence.sqlite3)
3. Verify 4 Evidence Plane widgets have renderers and registry entries
4. Verify layout validator enforces per-profile capability gating
5. Verify WORM (anchor/worm.rs) and backup (backup.rs) work per tenant
6. Run full test suite: cargo test --workspace, clippy, fmt

**Out of scope:**
- New widget creation (F4)
- A2A adapter changes (already feature-gated, never in sentinel)

## Constraints
- Apache-2.0, SPDX headers on new files
- deny.toml: permissive licenses only
- Toolchain 1.100.1, edition 2021
- cargo fmt --all -- --config newline_style=Windows --check
- cargo clippy --workspace --all-targets --locked -- -D warnings
- cargo test --workspace --locked
- No unsafe in nexus-acp
- Fail-closed: missing tenant evidence store → error

## Actionable Checklist (stable task IDs)
- [ ] F3-1: Verify evidence store path per tenant_scope (acp-evidence.sqlite3 in tenant dir)
- [ ] F3-2: Verify all 16 /v1/evidence/* routes in routes/evidence.rs are wired in build_router
- [ ] F3-3: Verify 4 Evidence Plane widgets in renderers.js + registry.json
- [ ] F3-4: Verify layout validator enforces Capability gating per profile
- [ ] F3-5: Verify WORM archival (anchor/worm.rs) per tenant
- [ ] F3-6: Verify backup endpoints (backup.rs) per tenant
- [ ] F3-7: Run cargo test --workspace --locked
- [ ] F3-8: Run cargo clippy -D warnings and cargo fmt --check
- [ ] F3-9: Commit all changes on feature branch

## Acceptance Criteria
- Each tenant has isolated evidence storage
- All 16 evidence routes respond correctly per tenant
- 4 CSP-safe evidence widgets render with data from their endpoints
- Layout validation blocks widgets not enabled by tenant profile
- All tests pass, clippy clean, fmt clean

## Applicable Checks
- cargo test -p nexus-gateway --locked
- cargo test --workspace --locked
- cargo clippy --workspace --all-targets --locked -- -D warnings
- cargo fmt --all -- --config newline_style=Windows --check

## Authorized Scope
crates/nexus-gateway/src/evidence/*, crates/nexus-gateway/src/routes/evidence.rs, crates/nexus-gateway/src/routes/ui.rs, crates/nexus-gateway/src/layout/validator.rs, crates/nexus-gateway/src/anchor/worm.rs, crates/nexus-gateway/src/backup.rs, ui/widgets/renderers.js, ui/registry.json

## Progress
- Created: feature document (this file)
- F3-1 to F3-8: Complete (evidence store per-tenant, 20 routes, 4 widgets, layout validator, WORM, backup per-tenant fix, cargo test, clippy, fmt)
- F3-9: Complete (commit on feature branch)

## Rationale
Fase 3 bridges per-tenant policy (F2) with the Evidence Plane storage and UI, enabling regulated tenants to store, verify, and export evidence with per-tenant isolation.