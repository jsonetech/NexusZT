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
- [x] F1-V1 - profile layer (loader/validator + `GET /v1/profile`, catalog, admin `PUT`)
- [x] F1-V2 - widget registry (`ui/widgets/*/manifest.json`, `scripts/ui/build-registry.mjs`, `ui/registry.json`)
- [x] F1-V3a - layout backend (resolver user > role > profile, `GET/PUT /v1/ui/layout`, reset, export/import, `user_layouts`/`role_layouts`)
- [x] F1-V3b - shell + grid engine (drag/resize pointer + keyboard)
- [x] F1-V4 - legacy home migration (`seal.form`, `history.table`, DOM snapshot)
- [x] F1-V5a - M2 extract (kpi.counter, anchor.status, nav.quick, admin.users, tenant.keys; migrated-sections snapshot)
- [x] F1-V5b - M3 profiles active + old inline path removed (8-case composition test); F1-V6 ... F1-V7 pending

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

### F1-V1 - profile layer

- Criterio: profiles load from `config/profiles/*.toml` with `deny_unknown_fields` and cross-reference validation (capability enum, widget ids, `kind_code -> ReceiptKind`, `schemaId -> payload_schemas`); `GET /v1/profile`, `GET /v1/profile/catalog`, `PUT /admin/tenants/{id}/profile` (Owner).
  - Comando: `cargo test -p nexus-gateway --lib profile --locked`; `cargo test -p nexus-gateway --test profile_routes --locked`
  - Resultado: 19 passed / 0 failed; 7 passed / 0 failed (re-run by the parent).
- Criterio: V2 migration (`tenants.profile_id`) and store accessors; clippy clean.
  - Comando: `cargo test -p nexus-gateway --lib authn::migrations --locked`; `cargo clippy -p nexus-gateway --all-targets --locked -- -D warnings`
  - Resultado: 3 passed / 0 failed; clippy exit 0.
- Nota: `toml` is a reuse from the workspace graph (no new package; the lock gained only the gateway edge). `routes/profile.rs` is a separate route file. `[ui] primary_schema` added; home entries are an untagged union (widget id or `{widget, schema_id}`); `compliance_map.schema_id` optional; cross-checks stricter than the blueprint (home and nav capabilities must be enabled, vocabulary keys must be in `GENERIC_VOCABULARY_KEYS`); the capability enum mirrors the full §4.2 table (11 ids, the v2 ones shipped disabled); a tenant without a profile answers `{profileId: null, legacy: true, profile: null}`; widget ids validate against the v1 catalog with a `TODO(F1-V2)` to use `ui/registry.json`.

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

### F1-V2 - widget registry

- Criterio: manifests validated (unique id, existing capability, existing data source, configSchema, states, roles) and a deterministic `ui/registry.json` consumed by the gateway (`include_str!`) and the UI.
  - Comando: `node scripts/ui/build-registry.mjs --check`
  - Resultado: `ui/registry.json is up to date (20 widgets)`, exit 0.
- Criterio: the §2.3 contract (every capability covered or closed by version; exactly one capability per widget) plus the gateway cross-checks against `Capability` and the shipped profiles.
  - Comando: `node --test tests/ui`; `cargo test -p nexus-gateway --lib profile --locked`
  - Resultado: UI exit 0 (50 tests, +4 registry); profile lib 20 passed, 0 failed (closed map over the enum; shipped profiles reference only registry widgets and enabled capabilities).
- Criterio: clippy and fmt clean.
  - Comando: `cargo clippy -p nexus-gateway --all-targets --locked -- -D warnings`
  - Resultado: exit 0 (re-run by the parent).
- Nota: `device.enroll` and `verify.portal` are closed by version (`closedByVersion`) instead of v1 widgets; `--check` and the UI test normalize CRLF before comparing (Windows checkout); manifests also use the blueprint's optional `piiFields` (§7) and `composite` (§3) fields; `widget_capability()` now resolves through the embedded registry.

### F1-V3a - layout backend

- Criterio: `user_layouts`/`role_layouts` (migration V3) and server-side validation (`LAYOUT_INVALID` with a field code, `WIDGET_NOT_ALLOWED` against registry + active profile + manifest roles), resolver with strict user > role > profile precedence, routes `GET/PUT /v1/ui/layout`, `POST /reset`, `GET/PUT /export|import`.
  - Comando: `cargo test -p nexus-gateway --test ui_layout --locked`
  - Resultado: ok. 17 passed; 0 failed.
- Criterio: layout unit tests, V3 migration, UI route contract and clippy clean.
  - Comando: `cargo test -p nexus-gateway --lib layout --locked`; `cargo test -p nexus-gateway --lib authn::migrations --locked`; `node --test tests/ui`; `cargo clippy -p nexus-gateway --all-targets --locked -- -D warnings`
  - Resultado: 39 passed / 0 failed; 4 passed / 0 failed; 51 tests / 51 pass; clippy exit 0 (all re-run by the parent).
- Nota: role documents keep exactly the blueprint's three columns (the resolver applies widget order on tablet/mobile); the profile default is composed from `[ui] home` packed at each manifest's `defaultSize`; statuses are `LAYOUT_INVALID` 400, `WIDGET_NOT_ALLOWED` 403 and `profile_required` 409 for writes without an active profile; the 64 KiB cap is a documented choice (the blueprint gives no number); no Owner-facing role-layout route exists yet because the blueprint defines only the five layout routes.

### F1-V3b - shell + grid engine

- Criterio: shell (topbar, nav por capacidades, command palette, notificaciones, error boundary por widget) + grid de 12 columnas con drag/resize por pointer y teclado, consumiendo los endpoints del layout.
  - Comando: `node --test tests/ui`
  - Resultado: 95 tests, 95 pass, 0 fail (51 previos + 44 nuevos de geometría, breakpoints, validador, resolver, persistencia, palette y texto).
- Criterio: módulos nuevos válidos y backend intacto.
  - Comando: `node --check ui/app.js`; `cargo test -p nexus-gateway --locked`
  - Resultado: exit 0; gateway sin cambios (lib 252 passed / 1 ignored, suites de integración ok).
- Nota: aún no hay renderers de widgets (solo manifests): el grid monta por un mapa inyectable de renderers con estado vacío desde el manifest y cada montaje va envuelto por el error boundary; la edición de posición es solo desktop (tablet/móvil son orden-only por contrato del servidor); el drop por pointer deja el cambio en staging y Save/Enter confirma vía `saveUiLayout`; el validador cliente cubre estructura/ids/capacidad/rol/allowed/bounds/minSize y deja `configSchema` al servidor; `#view-home` es aditivo y no toca S1/S2/S7.

### F1-V4 - legacy home migration (M1)

- Criterio: `seal.form` y `history.table` extraídos como widgets reales con contrato `mount(container, ctx) -> {destroy()}`, home legacy montado por el grid cuando `profile = null`, y snapshot de DOM idéntico al baseline de F0.
  - Comando: `node --test tests/ui`; `cargo test -p nexus-gateway --locked`
  - Resultado: 108 tests, 108 pass, 0 fail (13 nuevos: mini-DOM, captura del baseline, snapshot y contrato de los renderers); gateway 350 passed / 0 failed / 2 ignored.
- Nota: el baseline se capturó mecánicamente de `ui/index.html` ANTES de migrar y el test verifica que el fixture siga igual a una captura fresca (no se puede editar a mano); normalizaciones documentadas (whitespace entre tags, quoting/escape de atributos, orden de atributos, entidades; sin valores dinámicos porque los outputs mutables se capturan en su texto inicial). Coexistencia con ids duplicados durante M1 (el código viejo se elimina en M2); el home legacy es read-only y compone el layout localmente en vez de llamar a `GET /v1/ui/layout`; el guard de montaje acepta también el token estático; el mount a nivel browser no tiene test de Node (necesita navegador real) pero sí lo tienen su parte pura y ambos DOM de widgets.

### F1-V5a - M2 extract to widgets

- Criterio: el resto del catálogo con sección DOM real migrado a widgets, con el snapshot de DOM extendido y el código viejo conservado (M3 lo elimina).
  - Comando: `node --test tests/ui`; `cargo test -p nexus-gateway --locked`
  - Resultado: 123 tests, 123 pass, 0 fail (15 nuevos); gateway 350 passed / 0 failed / 2 ignored; clippy 0; fmt 0 diffs.
- Nota: 5 renderers nuevos (kpi.counter, anchor.status, nav.quick, admin.users, tenant.keys) llevan a 7 los widgets del home legacy y `LEGACY_HOME_WIDGETS` filtra por rol del manifest; el fixture M1 quedó byte-idéntico. Normalización nueva documentada: se descartan los atributos `on*` inline porque el CSP los prohíbe y los widgets usan `addEventListener`. Widgets diferidos sin sección real hoy (history.timeline, chart.series, export.button, verify.upload/result, offline.queue/sync.status, profile.summary/admin.profile, audit.export, info.claim/help.panel, capture.quick) son entregables de F2-F7. `admin.users`/`tenant.keys` montan inertes en el home legacy hasta que exista el data resolver del shell.

### F1-V5b - M3 profiles active

- Criterio: perfiles activos (haccp/ai-act) con el home compuesto desde `GET /v1/ui/layout` y renderers reales; código inline viejo eliminado solo con los snapshots verdes; 100% de los widgets con UI actual migrados.
  - Comando: `node --test tests/ui`; `cargo test -p nexus-gateway --locked`
  - Resultado: 131 tests, 131 pass, 0 fail (también en el Node 22 requerido); gateway 350 passed / 0 failed / 2 ignored; clippy 0; fmt 0 diffs.
- Nota: `ui/index.html` −99 líneas (las 7 secciones inline eliminadas) más su wiring inline en `app.js`; los loaders sobreviven (KPI pinta el handle `kpi.counter`; el admin de tenant pinta `admin.users`/`tenant.keys`; la consola O3 reusa el diálogo de `history.table`; la verificación de recibos tiene su propio `acp-verify-out`); gate de admisión §7 (capacidad + rol del manifest) en `home.js`; el test de composición monta el home real para haccp/ai-act × 4 roles (8 casos). Los fixtures M1/M2 no se tocaron ni regeneraron; la aserción “el baseline coincide con index.html” se invirtió a “las secciones inline ya no están” porque M3 las elimina por diseño.

## R0/R1 (BLUEPRINT v3.0)

- [x] R0a - plano operador separado + roles explícitos en sellado/chat/MCP + test que enumera el router (R0.1-R0.2)
- [x] R0b - registro cerrado por defecto, CORS allowlist, IP real con XFF solo de proxy confiable, claves duplicadas sobre cuerpo crudo, slug único de tenant (R0.3-R0.7)
- [x] R1a - escritor serializado entre hilos y procesos + UNIQUE por cadena + head en memoria + idempotencia
- [x] R1b - log y clave por tenant, redacción veraz, runbook de log corrupto
- [x] R1c - kind_code 7 = DomainAttestation (contrato permanente, usado por los esquemas HACCP)

Evidencia: `crates/nexus-gateway/tests/audit_regression.rs` reproduce H1/H2/H3/H5/H7 en rojo sobre 6aad99d. Tras R0a: H1 y H2 pasan (spot-check del parent: 2 passed / 3 failed, los 3 restantes son R0b/R1) y `route_policy` 4/4 (el test enumera las 54 rutas del router y falla si alguna no tiene política). `cargo test -p nexus-gateway --locked --no-fail-fast` solo falla en los 3 tests de audit pendientes (esperado); clippy 0; UI 158/158. Una expectativa de test cambió legítimamente: una sesión que leía /metrics ahora espera 403 (antes afirmaba la fuga H1).

R0b: `audit_regression` 4/5 (solo queda el sellado concurrente, R1); `cargo test -p nexus-gateway --locked --no-fail-fast` 384 passed / 1 failed / 2 ignored; UI 159/159; clippy 0; fmt 0; nexus-core 37 passed. Config nuevo bajo `[gateway]`: `allow_registration` (false), `cors_allowed_origins` (vacío), `trusted_proxies` (vacío). Migraciones 4 (invitations, token `nxi_` hasheado, un solo uso, atado a email) y 5 (`tenants.slug` único con backfill determinista); login resuelve id > slug > nombre y rechaza nombres ambiguos; X-Forwarded-For solo desde proxy confiable y el límite de login también es por cuenta; claves duplicadas rechazadas sobre el cuerpo crudo antes de firmar. Desvíos documentados: excepción de bootstrap del primer Owner, bloqueo por cuenta (429 en vez de 401), slug nullable (límite de SQLite), paso completo en el runner de migraciones, entradas XFF no-IP ignoradas.

R1a: `audit_regression` 5/5 (re-verificado por el parent: 5 passed en 15 s), escritor serializado con Mutex por log + ledger SQLite sidecar `BEGIN IMMEDIATE` (PK `(log_id, session_id, seq)`, índice único de idempotencia, fila de head); la secuencia se reserva antes del append durable y se revierte si falla; `idempotency_key` opcional en `POST /v1/acp/receipt` con fingerprint del payload (replay devuelve la respuesta original; payload distinto -> 409). `cargo test -p nexus-gateway --no-fail-fast`: 390 passed / 2 ignored / 0 failed; nexus-acp + nexus-acp-nexus 142 passed; clippy 0; fmt 0. Desvíos: PK por cadena en vez de `UNIQUE(log_id, seq)` literal, recuperación del head lazy en el primer sello, head refrescado desde el ledger, historial de idempotencia solo en el sidecar (documentado), test de dos procesos con dos conexiones SQLite, signer no cacheado.

R1b: `audit_regression` 5/5 y `tenant_isolation` 1/1 (spot-check del parent); gateway 406 passed / 2 ignored / 0 failed; nexus-auth + nexus-acp + nexus-acp-nexus 164 passed; clippy 0; fmt 0. Layout: `<state_dir>` legado en su lugar + `tenants/<id>/` con log, ledger, signing key, data key y payload store por tenant. Redacción veraz: `attestationCommitment = HMAC-SHA-256(salt, canonical)` con el salt sellado dentro del ciphertext del sidecar (borrar la fila destruye salt y payload); el campo `gap` de AuditGap ya no lleva la declaración en claro. Nueva ruta `GET /v1/acp/receipts` (tenant plane). `/v1/tenant/keys` sirve la clave del tenant (scope tenant) y 404 hasta el primer sello. Residuales documentados: `request_hash` sin salt en el ledger de idempotencia y una fila huérfana cifrada si falla el append al ledger.

R1c: kind 7 = DomainAttestation en el registry permanente (code/from_code, validación v1.2, sellado Owner/Operator, opción en el Control Center, fila del README); los 3 esquemas HACCP sellan end-to-end (`the_haccp_profile_schemas_seal_end_to_end`, con `haccp.traceability.v1` agregado) y `compliance_map` apunta a 7. `cargo test -p nexus-acp -p nexus-gateway`: 534 passed / 0 failed / 2 ignored; audit_regression 5/5; clippy 0; fmt 0. La única falla de UI era pre-existente (`GET /v1/acp/receipts` sin referencia en el dashboard) y se cerró con el helper `listTenantReceipts` en api.js - UI en verde otra vez.

Pendiente para cerrar R1 por completo (criterios de salida del blueprint aún sin evidencia): 10.000 sellos desde 32 hilos y 2 procesos, test de corte a mitad de escritura, y bench de p99 < 50 ms con 100.000 recibos.

## F1 closure (BLUEPRINT v3.0 §8) - F1-V7

Cada criterio de salida ejecutable en este repo, con su comando y su resultado exacto.

### Registro: ningún widget anunciado sin renderer

Decisión por widget, leída del código (`ui/widgets/renderers.js`, `ui/registry.json`):

| Widget | Decisión | Motivo |
|---|---|---|
| capture.quick | implementado | home de haccp (`attestation.seal`) |
| export.button | implementado | home de ai-act (`bundle.export`) |
| verify.upload | implementado | home de haccp y ai-act (`bundle.verify`); envuelve el verificador S8 existente (`ui/layout/verify.js`) |
| audit.export | implementado | ai-act habilita `audit.export` (nav a S11); reusa `inRange`/`buildEvidencePackage` de `ui/layout/auditor.js` |
| offline.queue | implementado | haccp habilita `offline.capture`; lee la cola real que escribe el registrar (`QUEUE_STORAGE_KEY`) |
| admin.profile | retirado | sin renderer; la capability `admin.profile` sigue cubierta por `profile.summary` |
| chart.series | retirado | sin renderer y sin ruta de estadísticas |
| help.panel | retirado | sin renderer; `ui.meta` cubierta por `nav.quick` |
| info.claim | retirado | sin renderer; `ui.meta` cubierta por `nav.quick` |
| sync.status | retirado | sin renderer; `offline.capture` cubierta por `offline.queue` |
| verify.result | retirado | sin renderer; `bundle.verify` cubierta por `verify.upload`, que muestra el veredicto |

Ningún `config/profiles/*.toml` referenciaba los 6 retirados y ninguna prueba los fijaba (búsqueda en `config/`, `tests/` y `crates/`), así que solo cambia el registro generado y su lista de módulos servidos.

### Criterios

- Criterio: 100 % de widgets registrados con renderer, test de contrato y de a11y.
  - Comando: `node scripts/ui/build-registry.mjs --check`; `node --test tests/ui/widget-registry.test.mjs tests/ui/widget-contracts.test.mjs`
  - Resultado: `ui/registry.json is up to date (14 widgets)`; registry 5/5; contrato + a11y 42/42 (14 widgets x 3).
- Criterio: perfil de ejemplo nuevo con diff vacío en `ui/` y `crates/`.
  - Comando: `node --test tests/ui/example-profile.test.mjs`
  - Resultado: 4/4. `config/profiles/field-notes.toml` compone su home con widgets registrados y ninguna fuente de `ui/` o `crates/` menciona `field-notes`.
  - Nota: el catálogo del gateway se compila con `include_str!` (`loader.rs` SHIPPED), así que el perfil de ejemplo prueba la composición de la UI; cargarlo en el gateway exige agregar su entrada al catálogo compilado, que es el límite de arquitectura actual, no de la UI.
- Criterio: 24+ casos de onboarding correctos.
  - Comando: `node --test tests/ui/profile-mapping.test.mjs`
  - Resultado: 40/40 (las 30 combinaciones de las opciones publicadas más empates, hint declarado, opción desconocida, último gana, rol y catálogo vacío).
- Criterio: 0 cadenas de industria fuera de `config/`.
  - Comando: `node --test tests/ui/industry-strings.test.mjs`
  - Resultado: 2/2. Detector: vocabulario `haccp, ai-act, ai_act, food, kitchen, sanitary, milli_celsius` sobre `ui/**/*.js` y `crates/**/src/**/*.rs` de producción (módulos `#[cfg(test)]` excluidos; excepción documentada: una línea que referencia un fichero bajo `config/profiles/`). Cuatro comentarios de producción se limpiaron para cumplir la regla (`receipt.rs`, `schema.rs`, `routes/profile.rs`, `renderers.js`).
- Criterio: TFR < 1 s.
  - Comando: `node --test tests/ui/today-tfr.test.mjs`
  - Resultado: 1/1; `TFR (mini DOM, 50 receipts + landmark + profile): 16.9 ms (budget 1000 ms)`. Mide el CPU del primer render en el harness; el paint del navegador queda para captura manual (DESIGN.md §19.2).
- Criterio: suite de UI completa.
  - Comando: `node --test tests/ui`
  - Resultado: 464 tests, 464 passed, 0 failed.
- Criterio: gateway completo.
  - Comando: `cargo test -p nexus-gateway --locked --no-fail-fast`
  - Resultado: exit 0; 433 passed, 0 failed, 3 ignored. Por target: lib 305/1 ignored, main 1, acp_preflight 1, anchor_chaos 5, audit_regression 6, authn_admin 12, authn_routes 25/1 ignored, config_load 6, design_assets 1, gateway 30, profile_routes 7, r1_exit_evidence 2/1 ignored (226.70 s; `seal_p99_stays_below_50_ms_with_100_000_receipts` se mide con `--ignored --release`), route_policy 4, tenant_isolation 1, tsa_fuzz 2, ui_layout 17, verify_route 8, doctests 0.
- Criterio: clippy.
  - Comando: `cargo clippy -p nexus-gateway --all-targets --locked -- -D warnings`
  - Resultado: exit 0.
- Criterio: fmt.
  - Comando: `cargo fmt --all -- --check --config newline_style=Windows`
  - Resultado: exit 0, sin diffs.

No ejecutable aquí: "5 usuarios, al menos 4 completan sin ayuda en < 5 min" (necesita personas) y el TFR de escritorio en un navegador real. "Retirada de app.js" sigue pendiente y fuera de este alcance.
