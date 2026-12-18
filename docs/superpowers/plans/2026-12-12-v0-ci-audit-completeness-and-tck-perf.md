# V0-Canal CI, Audit Completeness & TCK Optimization Implementation Plan

> **Status: completed; superseded.** Kept as a historical record. The registry scripts it names (`build_registry.py`, `verify_agents.py`) never landed in this repository: registry validation is external tooling, so those steps are not reproducible from this checkout.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Ship the V0-canal ACP Registry release & nightly drift-detection pipelines (with real `authMethods` handshake preflight), close the audit-completeness blind spots on unpermissioned `fs/*`/`terminal/*`/subagent/fork/replay paths, and optimize the 3-lane `acp-tck` runner and fixture.

**Architecture:** `nexus-gateway` exposes a standalone ACP terminal-agent handshake (advertising `authMethods` for registry verification) alongside `nexus-acp-proxy` (`Proxy.v1()`). Inside `nexus-acp-wire`, `PolicyGate` extends beyond `session/request_permission` and `elicitation/create` to emit `decidedBy: "protocol"` observation receipts for `fs/*` and `terminal/*`, track root/child/fork chain semantics, and deduplicate `session/load`/`resume` replays by `(sessionId, toolCallId, requestHash)`. CI splits into Pipeline A (tagged release + preflight), Pipeline B (registry fork validation), and Pipeline C (two-way nightly drift tripwire).

**Tech Stack:** Rust (`nexus-acp`, `nexus-acp-wire`, `nexus-acp-nexus`, `nexus-gateway`), `agent-client-protocol v5.9.0`, GitHub Actions, PowerShell (`run-acp-tck.ps1`), Python (`acp-tck`, `verify_agents.py`, `build_registry.py`).

**Spec:** User architectural specification & V0/V3/audit-completeness review (2026-12-12).

## Global Constraints

- Pure `#![forbid(unsafe_code)]` in `nexus-acp`, `nexus-acp-wire`, and `nexus-acp-nexus`; `nexus-acp` MUST remain free of `nexus-*` and `agent-client-protocol` dependencies.
- Conventional commits only; never add `Co-Authored-By` or AI attribution.
- Pin the three-way version triplet (`agent-client-protocol` SDK ↔ `agent-client-protocol-schema` ↔ `acp-tck` tag/SHA) in every gate run; never depend on `agent-client-protocol-schema` directly.
- Never print raw `acp-tck` transcripts or `stderr` in CI/summary logs; redact to `conformant`, `tier_counts`, requirement `id`/`status`, and diff counts.
- `agent.json` for V0-canal MUST point directly to the plain terminal agent binary, never to `agent-client-protocol-conductor`.

## Review Focus

- **Unpermissioned `fs/*` / `terminal/*` bypass:** An agent calling `fs/write_text_file` or `terminal/create` without `session/request_permission` must still produce a signed `O1.observed_operation` receipt (`decidedBy: "protocol"`) rather than passing silently.
- **`session/load` / `session/resume` replay:** Replayed `tool_call` / `permission` / `fs/*` events must hit `(sessionId, toolCallId, requestHash)` idempotency and NEVER emit duplicate receipts or break `seq` continuity.
- **Subagent & `session/fork` chain continuity:** Child sessions and forked sessions must have deterministic `seq` / `prevHash` initialization and not collide with or corrupt the parent session's chain.
- **Terminal-only tool calls without `locations`:** A tool call carrying `terminalId` and no `locations` must hit an explicit policy rule (`K2.missing_locations_ask` or `T1.terminal_ask`), not an accidental fallback.
- **Registry preflight `authMethods`:** Launching the released binary over stdio with an `initialize` JSON-RPC request must return `authMethods` containing `type: "terminal"` (or `"agent"`) so `verify_agents.py --auth-check` passes before tagging.

---

### Task 1: Standalone ACP Agent Handshake (`authMethods`) & Local Preflight

**Files:**
- Modify: `crates/nexus-gateway/src/main.rs:25-35,226-295`
- Test: `crates/nexus-gateway/tests/acp_preflight.rs` (Create)

**Interfaces:**
- Produces: `nexus-gateway acp-agent` (or `nexus-gateway acp --agent`) stdio JSON-RPC `initialize` response including:
  ```json
  "authMethods": [{ "id": "nexus-setup", "name": "NEXUS Terminal Setup", "type": "terminal", "args": ["--setup"] }]
  ```

- [ ] **Step 1: Write the failing preflight integration test**

Create `crates/nexus-gateway/tests/acp_preflight.rs` spawning `nexus-gateway acp-agent` over stdio, sending `{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":1,"clientCapabilities":{},"clientInfo":{"name":"preflight","version":"0.1.0"}}}`, and asserting `result.authMethods` is a non-empty array where at least one item has `type == "terminal"` or `type == "agent"`.

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p nexus-gateway --test acp_preflight`
Expected: FAIL because `acp-agent` subcommand / `authMethods` handshake is not implemented yet.

- [ ] **Step 3: Implement `run_acp_agent_mode()` in `crates/nexus-gateway/src/main.rs`**

Add `Some("acp-agent") => return run_acp_agent_mode().await` in `main()`, handling `initialize` with `protocolVersion: 1` and `authMethods` (`type: "terminal"`, `args: ["--setup"]`), `session/new`, and `session/prompt` (or delegating to `nexus_acp_wire::PolicyGate` in standalone mode), exiting cleanly on stdin EOF.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test -p nexus-gateway --test acp_preflight`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add crates/nexus-gateway/src/main.rs crates/nexus-gateway/tests/acp_preflight.rs
git commit -m "feat(acp): add nexus-gateway acp-agent initialize authMethods handshake"
```

---

### Task 2: V0-Canal CI Pipelines (Pipeline A Release, Pipeline B Manifest, Pipeline C Nightly)

**Files:**
- Create: `.github/workflows/release.yml`
- Create: `.github/workflows/nightly-acp.yml`
- Create: `docs/acp-registry/agent.json`

**Interfaces:**
- Consumes: `nexus-gateway acp-agent` (`Task 1`), `scripts/run-acp-tck.ps1` (`Task 5`), `scripts/verify_acp_vectors.py`.
- Produces: Public GitHub Release `.zip` + `.sha256` on `v*.*.*` tag, preflight-verified `authMethods`, and two-way nightly drift checks.

- [ ] **Step 1: Create `.github/workflows/release.yml` (Pipeline A)**

Configure workflow on `push: tags: ['v*.*.*']`:
1. Build `nexus-gateway` (`windows-latest` `x86_64-pc-windows-msvc`, plus optional `ubuntu-latest` / `macos-latest` matrix).
2. Run preflight: pipe JSON-RPC `initialize` into `nexus-gateway acp-agent` and assert `authMethods` contains `type` in `("agent", "terminal")`.
3. Package `nexus-gateway-<target>.zip` and compute `sha256`.
4. Upload assets to GitHub Release (`softprops/action-gh-release`) so asset URLs return HTTP 200.

- [ ] **Step 2: Create `docs/acp-registry/agent.json` (Pipeline B template)**

Author the ACP Registry manifest pointing `distribution.binary.windows-x86_64.cmd` directly to `nexus-gateway.exe` with `args: ["acp-agent"]` (plain terminal agent, NOT `agent-client-protocol-conductor`), `icon.svg` 16x16 monochrome `currentColor`, and `license_url`. Document local validation commands in header/README:
- `SKIP_URL_VALIDATION=1 uv run --with jsonschema .github/workflows/build_registry.py`
- `uv run --with jsonschema .github/workflows/build_registry.py`
- `python3 .github/workflows/verify_agents.py --auth-check --agent nexus-zt`

- [ ] **Step 3: Create `.github/workflows/nightly-acp.yml` (Pipeline C)**

Configure scheduled `cron` + `workflow_dispatch` with two jobs:
1. `pinned-gate`: `cargo test --workspace --locked`, `uv run --with cryptography python scripts/verify_acp_vectors.py`, and `scripts/run-acp-tck.ps1` against pinned `$TckTag`.
2. `latest-tripwire` (`continue-on-error: true`): run `acp-tck` against upstream `main` / latest `agent-client-protocol` to surface spec drift early without blocking PR merges, plus HTTP 200 + `sha256` check of `docs/acp-registry/agent.json` against the latest GitHub Release.

- [ ] **Step 4: Validate YAML syntax and commit**

Run: `python -c "import yaml; yaml.safe_load(open('.github/workflows/release.yml')); yaml.safe_load(open('.github/workflows/nightly-acp.yml'))"`
Expected: Exit code 0.

```bash
git add .github/workflows/release.yml .github/workflows/nightly-acp.yml docs/acp-registry/agent.json
git commit -m "ci(acp): add V0 release preflight, registry manifest, and nightly drift workflows"
```

---

### Task 3: Audit Completeness — Observe `fs/*` & `terminal/*` + Explicit No-Locations Policy

**Files:**
- Modify: `crates/nexus-acp/src/policy.rs`
- Modify: `crates/nexus-acp-wire/src/proxy.rs:23-28,330-370,520-622`
- Test: `crates/nexus-acp-wire/tests/wire_lanes.rs`

**Interfaces:**
- Produces:
  - Constants `METHOD_FS_READ`, `METHOD_FS_WRITE`, `METHOD_TERMINAL_CREATE`, `METHOD_TERMINAL_OUTPUT`, `METHOD_TERMINAL_RELEASE` in `crates/nexus-acp-wire/src/proxy.rs`.
  - Observation receipt emission with `decidedBy: DecidedBy::Protocol` and `rule_id: "O1.observed_operation"` when `fs/*` or `terminal/*` requests pass through without a prior `session/request_permission`.
  - Explicit `rule_id` (`"K2.missing_locations_ask"`) for `terminal`-only tool calls lacking `locations` in `crates/nexus-acp/src/policy.rs`.

- [ ] **Step 1: Write failing tests for unpermissioned `fs/*`/`terminal/*` observation & missing `locations`**

In `crates/nexus-acp-wire/tests/wire_lanes.rs`, add:
1. `fs_and_terminal_without_permission_emit_observed_protocol_receipts`: dispatch `fs/write_text_file` and `terminal/create` through `PolicyGate`, assert `Handled::No` (pass-through untouched) AND assert 2 signed v1.1 receipts written to the sink with `decidedBy == "protocol"` and `ruleId == "O1.observed_operation"`.
2. `terminal_tool_call_without_locations_hits_explicit_rule`: evaluate `session/request_permission` with `kind: "execute"` and `terminalId: "term-1"` (no `locations`), assert `Decision::Ask` and `rule_id == "K2.missing_locations_ask"`.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p nexus-acp-wire --test wire_lanes`
Expected: FAIL because `fs/*`/`terminal/*` currently emit no receipts and `K2.missing_locations_ask` is not distinct.

- [ ] **Step 3: Implement observation receipt recording and explicit no-locations rule**

1. In `crates/nexus-acp/src/policy.rs`, return `rule_id: "K2.missing_locations_ask"` when `locations` is empty on non-read operations before falling back to generic `Ask`.
2. In `crates/nexus-acp-wire/src/proxy.rs`, add `is_observed_operation_method(method)` matching `fs/*` and `terminal/*` requests from `Agent`; record a signed v1.1 receipt with `DecidedBy::Protocol`, `rule_id: "O1.observed_operation"`, and `final_outcome: { "outcome": "observed" }`, then return `Ok(Handled::No { message: (req, responder), retry: false })`.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p nexus-acp -p nexus-acp-wire`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add crates/nexus-acp/src/policy.rs crates/nexus-acp-wire/src/proxy.rs crates/nexus-acp-wire/tests/wire_lanes.rs
git commit -m "feat(acp): emit O1.observed_operation receipts for unpermissioned fs and terminal calls"
```

---

### Task 4: Chain Semantics for Subagents, `session/fork`, and `session/load` / `resume` Replay Idempotency

**Files:**
- Modify: `crates/nexus-acp/src/receipt.rs` (or `crates/nexus-acp/src/lib.rs`)
- Modify: `crates/nexus-acp-wire/src/proxy.rs:67-72,104,313-370,513-520`
- Test: `crates/nexus-acp-wire/tests/wire_lanes.rs`

**Interfaces:**
- Produces:
  - `ReplayDedupeKey { session_id: String, tool_call_id: String, request_hash: String }` in `PolicyGate` so `session/load` / `session/resume` replays never emit duplicate receipts or advance `seq`.
  - `register_fork_session(parent_sid: &str, child_sid: &str)` and `register_subagent_session(parent_sid: &str, child_sid: &str)` maintaining isolated, monotonic per-`sessionId` `ChainState` (`seq=0, prev_hash=GENESIS_PREV_HASH` with explicit parent linkage in receipt metadata).

- [ ] **Step 1: Write failing tests for replay deduplication and fork/subagent chains**

In `crates/nexus-acp-wire/tests/wire_lanes.rs`, add:
1. `replay_of_same_session_tool_call_and_hash_does_not_duplicate_receipt`: call `evaluate_and_record` twice with identical `(sessionId, toolCallId, params)` after a `session/load` / `session/resume` marker; assert only 1 receipt is written and `seq` stays at `0`.
2. `fork_and_subagent_sessions_keep_valid_independent_chains`: issue `session/fork` from `sess-1` to `sess-1-fork`, emit receipts on both, and assert `verify_receipt_strict` passes on every receipt in each chain without cross-contamination.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p nexus-acp-wire --test wire_lanes`
Expected: FAIL

- [ ] **Step 3: Implement replay idempotency cache and fork/subagent chain tracking**

1. Add bounded `seen_replays: Arc<Mutex<HashSet<String>>>` keyed by `sha256_hex(&canonical(&json!({ "sessionId": sid, "toolCallId": tcid, "requestHash": req_hash })))` inside `PolicyGate`.
2. Intercept `session/fork` (and `subagent_update` notifications announcing child `sessionId`s) to initialize child `ChainState` cleanly and avoid `TurnCounterStore` collisions.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p nexus-acp -p nexus-acp-wire`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add crates/nexus-acp-wire/src/proxy.rs crates/nexus-acp-wire/tests/wire_lanes.rs
git commit -m "feat(acp): add replay idempotency and subagent/fork chain isolation"
```

---

### Task 5: Optimize `run-acp-tck.ps1` & `fixture_agent.rs` + Pin 3-Way Version Triplet

**Files:**
- Modify: `crates/nexus-acp-wire/examples/fixture_agent.rs`
- Modify: `scripts/run-acp-tck.ps1`

**Interfaces:**
- Produces:
  - Calibrated `Duration::from_secs(3)` fallback in `fixture_agent.rs` (down from 12s).
  - Pinned `$TckTag` (exact commit SHA or release tag, no floating `main`), optional `-Filter` (`-k EXPR`), `-CacheLaneA`, parallel Lane A + B execution with `--startup-timeout 45`, and triplet assertion (`schema_revision` + `tck_version` identical across A/B/C).

- [ ] **Step 1: Calibrate cancel fallback to 3s in `fixture_agent.rs`**

Update `Duration::from_secs(12)` -> `Duration::from_secs(3)` in `crates/nexus-acp-wire/examples/fixture_agent.rs`, rebuild `--release`, and verify with `-k "cancel or ACP-JSONRPC-007"` that `ACP-CANCEL-001`, `ACP-CANCEL-002`, and `ACP-JSONRPC-007` all remain `PASS` (0 `SKIPPED`).

- [ ] **Step 2: Optimize `scripts/run-acp-tck.ps1`**

1. Pin `$TckTag` to the verified commit/tag instead of floating `main`, and prefer `uv tool install` / cached binary when available.
2. Add `-Filter` (`-k`) parameter for fast inner-loop runs and `-CacheLaneA` keyed by `(fixture_hash, TckTag, Cargo.lock SDK version)`.
3. Run Lane A and Lane B in parallel (`Start-Job`) with `--startup-timeout 45`, then run Lane C sequentially to avoid CPU contention on race/cancel tests.
4. Assert `a.schema_revision == b.schema_revision == c.schema_revision` and `a.tck_version == b.tck_version == c.tck_version` in the redacted diff script, plus print top-3 slowest `duration_s` nodeids.

- [ ] **Step 3: Run full 3-lane verification**

Run: `.\scripts\run-acp-tck.ps1 -AgentCommand (Resolve-Path target/release/examples/fixture_agent.exe).Path`
Expected: `conformant=True` in A, B, C; `MANDATORY: PASS=39, FAIL=0, SKIPPED=0`; `B->C regressions: 0`; total wall-time significantly reduced from ~8m50s.

- [ ] **Step 4: Commit**

```bash
git add crates/nexus-acp-wire/examples/fixture_agent.rs scripts/run-acp-tck.ps1
git commit -m "perf(acp): calibrate 3s cancel fallback, pin TCK triplet, and parallelize A/B lanes"
```

---

### Task 6: V3 Customer Discovery & Falsation Kit

**Files:**
- Create: `docs/v3-discovery-script.md`

- [ ] **Step 1: Write `docs/v3-discovery-script.md`**

Capture the exact V3 falsation protocol in structured markdown:
- 3-question Screening gate (production coding agents, audit accountability, governance responsibility).
- 5 Past-Behavior questions (incident history, detection lag, remediation, audit evidence delivery, current tooling).
- Buyer/User Conflict probe (security lead vs developer friction).
- Van Westendorp 4-price questions (annual team license).
- Commitment Test (intro to security lead, 2-week shadow pilot on real repo, LOI).
- Falsation Criteria table (`Kill` vs `Validated` vs `Marginal`).

- [ ] **Step 2: Commit**

```bash
git add docs/v3-discovery-script.md
git commit -m "docs: add V3 customer discovery falsation script and kill criteria"
```
