# ACP Policy

ACP is the **Agent Client Protocol** permission layer: it governs what actions an agent can take on which resources, and records every decision as a signed receipt.

Sources: `README.md`, `docs/ARCHITECTURE.md` §3, `docs/NEW-DEV-SPEC-00.md` §6.

## Three crates, one gate

The gate is split so the deciding part has no dependencies to speak of. These three crates are `Apache-2.0`; the rest of the workspace is `MIT`.

| Crate | Role |
|---|---|
| `nexus-acp` | The decision engine. Depends on no other workspace crate and no ACP SDK. Owns policy (launch-time profiles `observe`, `observer`, `developer`, `operator`; workspace roots; sensitive paths; per-turn limits), the ports the host implements, v1.2/v1.1 receipt building with Ed25519 signing over domain-separated canonical JSON and per-session `prevHash` chaining, chain recovery from the log (`ReceiptStore::recover_chains`) and against an anchored checkpoint (`recover_chains_anchored`), the RFC 9162 Merkle log with inclusion and consistency proofs (`merkle`), the `Anchor` port with TSA anchoring (`anchor`), and the ACP Hub catalog + validated `acp.json`. |
| `nexus-acp-wire` | The SDK side. `PolicyGate` is a handler in the ACP proxy chain (`run_stdio_proxy`): it decides `session/request_permission` and refuses credential elicitation, appends a signed receipt per decision (if the receipt cannot be written, the answer **degrades to ask**), records `fs/*` and `terminal/*` operations as observations, and forwards everything else untouched. Also provides `run_stdio_agent` (behind `nexus-gateway acp-agent`) and `mcp_stdio_shim` (stdio agent → gateway `POST /v1/mcp`). |
| `nexus-acp-nexus` | The NEXUS side of the ports: `BudgetGuardView` (over `nexus-agent`), `CryptoReceiptSigner` (over `nexus-crypto`), `FileReceiptSink`, the persisted signing key, the SQLite `CorrelationStore`, and the `nexus-acp-proxy` binary (which runs the default policy, with no workspace root). |

The receipt schema is `docs/security/receipt-v1.2.schema.json`.

## How a decision is made

`policy` answers a `session/request_permission` from what the agent **reports** (the tool call's `kind` and `locations`, and the turn counters) with allow, deny or ask:

- by launch-time profile, workspace roots, sensitive paths and per-turn limits;
- credential forms (`elicitation/create`) are refused;
- `links` turns an allow into an ask when a symbolic link lies on the way into a root.

## Receipt kinds

| Kind | Description |
|---|---|
| `Decision` | An access decision (Allow/Deny/Ask) |
| `Observation` | An observed event or state |
| `AuditGap` | A gap in the audit trail |
| `Posture` | Posture probe result (E/I/A/K tiers, platform, probe evidence) |
| `SessionEnd` | Session close record (record_count, session_hash, duration_ms, anchor) |

## Evidence chain

Receipts are hash-chained per session: `seq`, `prevHash`, `payload_sha256`, Ed25519 signature. The chain is verified on startup via `recover_chains()`. On session close, a `SessionEnd` receipt carries the TSA-anchored root hash; if every anchor provider fails, `Pending` is recorded rather than an unsigned local clock.

Against a previously published `Checkpoint { tree_size, root }`, `recover_chains_anchored(&checkpoint)` also rejects a log shorter than the checkpoint (truncation) or a log whose prefix root differs (rewrite), both as `ChainFork`.

## Canonical serialization

All receipts use `canonical_strict` serialization:

* duplicate key rejection;
* float rejection at any depth;
* control-character rejection;
* domain separation (v1.1 / v1.2).

## Ports E/I/A/K

| Port | Methods | Purpose |
|---|---|---|
| `EnforcementPort` | declared, probe, apply, revoke | Policy enforcement |
| `IsolationPort` | declared, probe, spawn, freeze, destroy | Process/isolation |
| `AttestationPort` | declared, measure, quote, verify | Attestation |
| `KeyCustodyPort` | declared, wrap, sign, lock | Key custody (sign only, no `read_key`) |
| `TimeSource` | monotonic_ns, wall_rfc3339, skew_ms | Time |
| `EntropySource` | fill | Entropy |

## Fail-closed rules

* If `probe() < declared()` → degrade, register, never lie.
* `level > 0` ⇒ never Allow (kill switch).
* Kill-switch monotonicity: `level(t+1) >= level(t)` except through a signed override.
* An override requires a verified Ed25519 signature and `target < current` for de-escalation.

## Operating the gate

Gateway subcommands: `--setup`, `acp`, `acp-agent`. Admin routes:

| Route | Purpose |
|---|---|
| `GET /admin/acp/receipts`, `GET /admin/acp/violations`, `POST /admin/acp/receipts/verify`, `GET /admin/acp/correlation` | Signed receipts and their validity, governance violations, receipt verification, trace correlation |
| `GET /admin/acp-hub/agents`, `POST /admin/acp-hub/agents/{id}/toggle`, `.../mode`, `.../install` | ACP Hub catalog: enable, switch mode, install |
| `GET/PUT /admin/acp-hub/config`, `POST /admin/acp-hub/presets`, `POST /admin/acp-hub/sync` | Read/replace `acp.json`, apply a preset, refresh the registry |

The ACP endpoints read and write the ACP state directory; see `docs/deployment/self-hosted.md` sections 9–11.

## See also

* [Architecture Overview](./architecture.md)
* [Receipt Integrity](./security/receipt-integrity.md)
* [Sentinel Assurance](./sentinel-assurance.md)
