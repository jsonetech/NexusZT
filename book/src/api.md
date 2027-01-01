# API / rustdoc

## Public API entry points

### `nexus-sentinel` (CLI)

The ACP/enforcement binary, separate from the gateway:

- `nexus-sentinel --setup` — run ACP setup
- `nexus-sentinel acp` — run the ACP stdio proxy
- `nexus-sentinel acp-agent` — run ACP agent mode
- `nexus-sentinel posture` — emit a signed posture receipt
- `nexus-sentinel verify` — verify the Ed25519 KAT

### `nexus-gateway` (HTTP)

- `GET /admin/acp/posture` — read-only posture report (no receipt is emitted)
- `GET /admin/acp/violations` — binding-violation signal (reported, not a block)

#### Harness Core API (`/api/harness/*`, 79 routes)

All 73 English subsystem specs from `deepseek-ai/deepseek-harness` (`MIT`, `@c66d0951`) are ported as pure-Rust, `#![forbid(unsafe_code)]` domain/state-machine modules in `crates/nexus-harness-core/` and wired into `nexus-gateway` (`routes/harness.rs`, `policy.rs`) and the `harness.inspector` UI widget (`ui/widgets/harness.inspector/render.js`):

- **Core & Session (Waves 1–19, 51 routes)**: manifest, dock layout undo/redo, sessions, conversation projection, search, plan, hash-chained events, goal, presets, guards, schedules, subagents, deliverables, interactions, feedback, attachments, identity, settings, jobs, storage changes, subprocess policy, auth sources, approval policy, token meter, MCP servers, prompt assembly, tool schemas, sandbox policy, permission presets, title, worktree, cwd, references, webhooks, todos, exec hosts, user questions, projections, query events, telemetry ledger, shell resolve, fs edit preview, scopes, search fields, sidebar tabs, stream assemble, client boot graph, client resources, extensions, and SSE events.
- **Wave 20–22 inspection & validator routes (22 routes)**:
  - `GET /api/harness/boot/status`, `/account/status`, `/typert/status`, `/otel/status`, `/lsp/providers`
  - `POST /api/harness/ssh/validate`, `/ptc/resolve`
  - `GET /api/harness/forge/providers`, `/im/status`, `/liveshare/policy`, `/terminal/sessions`, `/web/providers`, `/web-client/read-state`, `/claude-code-mods`
  - `POST /api/harness/web-server/validate-host`
  - `GET /api/harness/browser-use/status`, `/computer-use/status`, `/office-kit/status`, `/shared-texture/status`, `/voice-input/providers`
  - `POST /api/harness/read-aloud/plan`, `/translation/resolve`
- **Live external I/O adapters (`crates/nexus-gateway/src/harness_adapters.rs`, 6 routes)**:
  - `POST /api/harness/adapters/ssh/probe` (`OWNER_ONLY`) — validates `SshConfig`, blocks option injection, builds hardened `ssh -o BatchMode=yes -o StrictHostKeyChecking=yes` argv, and probes local `ssh -V`.
  - `POST /api/harness/adapters/lsp/probe` (`OWNER_ONLY`) — spawns an LSP server over piped stdio with JSON-RPC 2.0 `Content-Length` framing, runs `initialize`/`shutdown`/`exit`, and returns capability keys.
  - `POST /api/harness/adapters/otel/export` (`SEAL_ROLES`) — buffers payloads in `nexus_harness_core::ByteBoundedQueue` and POSTs OTLP/JSON over HTTPS (or loopback HTTP).
  - `GET /api/harness/adapters/speech/status` (`ANY_ROLE`) — reports `NEXUS_ZT_TTS_URL` and `NEXUS_ZT_STT_URL` configuration state.
  - `POST /api/harness/adapters/speech/tts` (`SEAL_ROLES`) — OpenAI-compatible `/audio/speech` synthesis over HTTPS (or loopback HTTP) with optional `NEXUS_ZT_TTS_API_KEY`.
  - `POST /api/harness/adapters/web/fetch` (`SEAL_ROLES`) — SSRF-hardened HTTP GET fetch (blocks private, loopback, link-local, multicast, and unspecified IPs; disables redirects; caps body size and timeout).

The full gateway HTTP surface (model routes, metrics, ready, admin) is documented in [Gateway](./gateway.md); the ACP receipt and hub routes in [ACP Policy](./acp-policy.md).

### `nx-signer-service` (K2 custody)

- `setup_acl(service_principal, allowed_peers, key_id)` — ACL setup
- `sign_for_peer(peer, data)` — IPC-backed signing
- `verify_platform()` — platform capability reporting

## Rustdoc

The workspace is expected to build documentation without warnings:

```sh
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
```

`nexus-agent` was cleared of rustdoc warnings in G7. See `cargo doc --open` for local browsing.
