# Blueprint execution (docs/commercial/BLUEPRINT-COMMERCIAL.md §B9)

Objective: execute F0 -> F1 unit by unit, recording evidence (criterio -> comando -> resultado)
for every exit criterion. A phase is CLOSED only when its evidence is recorded here, the full
gate is green in the closing PR, the KPIs are measured and the PR is merged.

Constraints (B9.0): no new dependency without explicit approval; per-unit branches; never skip
the closing gate (xtask arch, cargo deny bans sources licenses, workspace clippy -D warnings,
workspace tests, node --test tests/ui, check-docs-sync).

## Checklist

- [x] F0-U1 - authn schema and migrations (`crates/nexus-gateway/src/authn/`)
- [x] F0-U2 - Argon2id passwords + hashed opaque sessions (argon2 APPROVED by the user)
- [x] F0-U3 - auth routes (register/login/logout/me) + rate limit
- [x] F0-U4 - middleware AuthContext + per-route role matrix
- [x] F0-U5 - tenant admin routes
- [x] F0-U6 - UI S1/S2/S7
- [x] F0-U7 - phase close (p99 login bench, >= 12 authn tests)
- [ ] F1-V1 ... F1-V7 - profile layer, widget registry, layout engine, migration, wizard, close

## Verification evidence

### F0-U1 - authn schema and migrations

- Criterio: tenants/users/sessions/login_attempts exist on tenants.sqlite3, migrations driven by `PRAGMA user_version`, idempotent reopen.
  - Comando: `cargo test -p nexus-gateway --lib authn --locked`
  - Resultado: ok. 6 passed; 0 failed (152 filtered) - fresh schema, idempotent reopen, FK enforcement, unique (tenant, email), role CHECK, WAL mode.
- Criterio: no new dependency, clippy clean.
  - Comando: `cargo clippy -p nexus-gateway --all-targets --locked -- -D warnings`
  - Resultado: exit 0.
- Nota: `rustfmt` on `lib.rs` follows the module tree and normalizes line endings crate-wide (zero content changes); the writer restored the tracked files and re-applied the one-line `pub mod authn;` edit, so only the intended files are dirty.

### F0-U2 - Argon2id passwords + hashed opaque sessions

- Criterio: Argon2id (m=19456 KiB, t=2, p=1, v=0x13) PHC hashing; opaque session tokens `nxs_` stored only as SHA-256 digests; session lifecycle guarded by canonical UTC RFC 3339 timestamps (lexical order = chronological).
  - Comando: `cargo test -p nexus-gateway --lib authn --locked`
  - Resultado: ok. 20 passed; 0 failed (152 filtered) - 5 passwords, 4 sessions, 11 store.
- Criterio: no dependency beyond the approved argon2; clippy clean.
  - Comando: `cargo clippy -p nexus-gateway --all-targets --locked -- -D warnings`
  - Resultado: exit 0.
- Nota: argon2 pinned to 0.5.3 (not 0.6.0): 0.6 moved to password-hash 0.6 / rand_core 0.10, which removed `OsRng`, so the approved `SaltString::generate(&mut OsRng)` API is impossible there. `cargo search` still reports 0.6.0 as latest; revisit when the API returns.

### F0-U3 - auth routes + rate limit

- Criterio: register/login/logout/me served and wired (register/login public, logout/me bearer-protected); login rate-limited on `login_attempts` (5 failures per (ip, email) per 15 min -> 429 + `Retry-After`; a success clears the row); session tokens stored only as SHA-256 hashes.
  - Comando: `cargo test -p nexus-gateway --test authn_routes --locked`
  - Resultado: ok. 10 passed; 0 failed - register 201 + tenant/owner rows, validation 400s, wrong password 401 + attempts increment, unknown tenant generic 401, 6th attempt 429 + Retry-After (correct password still refused), success clears attempts and returns an `nxs_` token stored only as a hash, tenant resolved by id or name, `me` identity, logout 204 then `me` 401, `me` without a token 401. Full crate run `cargo test -p nexus-gateway --locked`: lib 176 passed / 1 ignored, main 1, acp_preflight 1, anchor_chaos 5, authn_routes 10, config_load 6, gateway 27, tsa_fuzz 2, doctests 0.
- Criterio: no new dependency, clippy clean on the touched crates.
  - Comando: `cargo clippy -p nexus-gateway -p nexus-core --all-targets --locked -- -D warnings`
  - Resultado: exit 0 (re-run by the parent).
- Nota: `AppState.authn` is `Option<Arc<tokio::sync::Mutex<AuthStore>>>` because `rusqlite::Connection` is `Send` but not `Sync` (axum requires `Clone + Send + Sync`); a failed open only warns and the auth routes answer 503. The session TTL is a 24 h constant (no `[authn]` TTL knob yet). The duplicate (tenant, email) -> 409 path is tested at module level because the public API always mints a fresh tenant id. `ui/api.js` gained the four auth helpers so the route-coverage contract keeps every gateway route referenced by the dashboard.

### F0-U4 - middleware AuthContext + per-route role matrix

- Criterio: the local U3 extractor becomes `session_auth` middleware producing `AuthContext`; roles are a typed enum; `ROUTE_ROLES` is the single authoritative per-route table; the legacy bearer token mode stays intact.
  - Comando: `cargo test -p nexus-gateway --test authn_routes --locked`
  - Resultado: ok. 18 passed; 0 failed (10 U3 + 8 new: no token, non-`nxs_` token, bogus `nxs_` token, expired, revoked, disabled user, `me` identity from the context incl. touch, Owner-only route 403 for Auditor / 200 for Owner, unknown DB role rejected).
- Criterio: unit tests and clippy clean on the crate.
  - Comando: `cargo test -p nexus-gateway --lib authn --locked`; `cargo clippy -p nexus-gateway --all-targets --locked -- -D warnings`
  - Resultado: 33 passed; 0 failed; clippy exit 0 (re-run by the parent).
- Nota: `AuthContext` carries `tenant_name` and `session_id`; time/TTL helpers live in `authn::sessions`; `authn/` must not depend on `routes/` (shared error helpers are in `authn/context.rs`); an unknown role in the database is a 401 fail closed with a warn log; the bearer middleware stays outermost and the session layer runs inside it; a missing store answers 503. `Role` (Owner/Operator/Verifier/Auditor) serializes lowercase and `as_str` returns the exact `users.role` CHECK values.

### F0-U5 - tenant admin routes

- Criterio: Owner-only tenant administration scoped to the caller's tenant: `GET /admin/authn/users`, `POST /admin/authn/users` (201, Argon2id, invalid role 400, duplicate email 409), `PATCH /admin/authn/users/{id}` (role/disabled; 404 cross-tenant with no existence leak; disabling revokes sessions; 409 for the last enabled owner), `POST /admin/authn/users/{id}/revoke-sessions` (`{revoked}`).
  - Comando: `cargo test -p nexus-gateway --test authn_admin --locked`
  - Resultado: ok. 11 passed; 0 failed.
- Criterio: store unit tests, route table, UI route contract and clippy clean.
  - Comando: `cargo test -p nexus-gateway --lib authn --locked`; `cargo test -p nexus-gateway --test authn_routes --locked`; `node --test tests/ui`; `cargo clippy -p nexus-gateway --all-targets --locked -- -D warnings`
  - Resultado: 40 passed / 0 failed; 18 passed / 0 failed; UI tests pass; clippy exit 0 (all re-run by the parent).
- Nota: a PATCH with neither role nor disabled is a no-op returning the current user (200); `update_user` is one transactional store method so the last-owner check and the session revocation commit atomically; the admin email check is non-empty only (register keeps its stricter @ check); `conflict(detail)` gives duplicate-email and last-owner 409s one error shape.

### F0-U7 - phase close

- Criterio: login p99 < 300 ms over the full HTTP path.
  - Comando: `cargo test -p nexus-gateway --release --test authn_routes --locked -- --ignored login_p99 --nocapture`
  - Resultado: ok. login p99 66.4324 ms (median 23.822 ms, max 100.3058 ms, 100 samples), exit 0. In a debug build the same bench measured a 269 ms median because Argon2id pays roughly 10x without optimizations, so the bench is documented as release-only; the p99 is the nearest rank (second slowest of 100).
- Criterio: >= 12 authn tests.
  - Resultado: 72 (authn lib 40, authn_routes 20, authn_admin 12).
- Criterio: full gate green before the closing PR.
  - Comando: fmt check, `cargo run -p xtask -- arch`, `cargo deny check bans sources licenses`, workspace clippy `-D warnings`, workspace tests, `node --test tests/ui`, `check-docs-sync.sh --all`.
  - Resultado: FMT-REAL-DIFFS 0 after applying rustfmt, ARCH-EXIT 0, DENY-EXIT 0, CLIPPY-EXIT 0, TEST-EXIT 0, UI-EXIT 0, DOCS-EXIT 0.

### F0-U6 - UI S1/S2/S7

- Criterio: S1 login with explicit error codes (`INVALID_CREDENTIALS`, `RATE_LIMITED - retry after Ns`, `SESSION_EXPIRED`) and a legacy-token option; S2 wizard steps 1-2 (password strength meter, tenant name; steps 3-4 disabled "available in F1"); S7 Owner-only tenant admin (user list, role change, session revoke, kid + fingerprint); each screen with empty/loading/error states; the session token is stored under `nexus_zt_session` and sent instead of the legacy token; the bearer middleware admits a valid `nxs_` session as well as the static token; `GET /v1/tenant/keys`.
  - Comando: `cargo test -p nexus-gateway --locked`; `node --test tests/ui`
  - Resultado: gateway 265 passed / 0 failed / 1 ignored (lib 191, authn_routes 20, authn_admin 12, gateway 27, config_load 6, anchor_chaos 5, tsa_fuzz 2, acp_preflight 1, main 1, doctests 0); UI 46 tests / 46 pass / 0 fail.
- Criterio: clippy and fmt clean.
  - Comando: `cargo clippy -p nexus-gateway --all-targets --locked -- -D warnings`; `cargo fmt --all -- --check --config newline_style=Windows`
  - Resultado: exit 0 both (re-run by the parent).
- Nota: UI copy is English (the dashboard language). `gwRequest` also returns `headers` now, needed to read `Retry-After`. Per-tenant keys do not exist yet, so `GET /v1/tenant/keys` reports the installation key with `scope: "installation"` (`kid` from `nexus_acp::compute_kid`, fingerprint = full SHA-256 hex). The bearer middleware keeps the static token path unchanged and rejects `nxs_` tokens when the store is unavailable (fail closed). S7 has no create-user form yet (`createTenantUser` stays unused by `app.js`).
