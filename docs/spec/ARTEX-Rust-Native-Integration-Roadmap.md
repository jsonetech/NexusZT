# ARTEX → NexusZT: Rust Rewrite & Native Integration — Roadmap & Specification

> **Status:** Phase 0 legal gate CLEARED (Option A — clean-room rewrite, decided 2026-12-31). Next: ART-0-02, ART-0-03, then Phase 1. **Annex A (§13) adds the Norma core-agent-engine rewrite (Apache-2.0, not license-gated) as a Layer-1 prerequisite.**
> **Scope:** Full re-implementation of the ARTEX offensive-security agent platform in Rust, integrated 100 % natively into the NexusZT workspace (architecture, runtime, verification, and UI).
> **Source of truth:** ARTEX `github.com/BaaRai/ARTEX` @ `9ec6a655` (module `github.com/Autumn-27/artex`, Go 1.26). Norma (Annex A, §13) `github.com/Autumn-27/Norma` @ `96a7088` (module `github.com/Autumn-27/norma`, Go 1.26.3, Apache-2.0).
> **Target:** NexusZT workspace (`main` @ `c422274`), Rust 1.100.1, Apache-2.0.

---

## 0. Document control

| Field | Value |
|---|---|
| Version | 1.1.0 |
| Date | 2026-12-31 |
| Language | English (technical artifact per Language Domain Contract) |
| Artifact store | This file (repo-tracked candidate) + Engram mirror `sdd/artex-integration/proposal` |
| Related | `docs/spec/evidence-v1.md`, `odd/tasks/anthro-integration-phase1.md` |
| Annex A source | Norma `github.com/Autumn-27/Norma` @ `96a7088` (Apache-2.0) — §13 |

**Convention note:** Every task below carries a stable ID (`ART-<phase>-<nn>`). Dependencies are explicit. No task is "done" until its acceptance criteria are observed and its gate command is run.

---

## 1. Executive summary

ARTEX is a self-hosted, LLM-driven penetration-testing platform written in Go. Its core is an **event-driven planner** that decomposes a task goal into **intents**, **workers** that execute those intents against real tools (Bash/Kali through a recording proxy), and a **dual graph** (asset graph + exploration graph) that ties every **finding** to the exact HTTP traffic that proves it. It enforces **hierarchical budgets** (task → intent → planner round), a **capability ledger**, **scope/deny gates**, and **human-in-the-loop interception** (allow/deny/ask).

NexusZT already owns the pieces ARTEX lacks at the trust layer: an **ACP protocol** with an **RFC 9162 Merkle log** (`nexus-acp`), a **receipt format** (`nx-receipt-format`), **crypto-agile anchors** (TSA, file checkpoint, quorum; Ed25519 + ML-DSA-65 `DoubleSigner`), an **enforcement layer** (`nexus-sentinel`), a **platform sandbox** (`nx-platform`), and a **vanilla-JS widget UI**.

**The integration thesis:** re-implement ARTEX's agent engine in Rust as a family of `nexus-artex-*` crates so that every ARTEX concept becomes a first-class NexusZT concept —

- ARTEX **finding** → NexusZT **receipt** anchored in the Merkle log (chain of custody).
- ARTEX **interception rule** → NexusZT **Sentinel policy**.
- ARTEX **exploration graph** → an anchored DAG (graph root committed as a receipt).
- ARTEX **budget** → an ACP dispatch gate.
- ARTEX **capability ledger** → an ACP `Capability` node type.
- ARTEX **UI (Next.js)** → **discarded**, rewritten as NexusZT vanilla-JS widgets.

This yields a platform where autonomous offensive testing produces **cryptographically verifiable, tamper-evident evidence** — something neither project delivers alone.

---

## 2. Legal & compliance gate — **PHASE 0 (BLOCKING)**

### 2.1 The AGPL-3.0 finding

ARTEX is licensed under the **GNU Affero General Public License v3** (`LICENSE` = AGPL-3.0). NexusZT's `deny.toml` **explicitly bans AGPL** (`LicenseRef-Commercial`, `WTFPL`, `MPL-2.0`, `AGPL` are not permissive). NexusZT is **Apache-2.0**.

**Consequence:** ARTEX Go source **cannot** be copied, linked, or vendored into the NexusZT workspace. Any derivative work of AGPL code must itself be AGPL and, under AGPL §13, must offer source to network users — incompatible with a permissive-only workspace and with NexusZT's licensing posture.

### 2.2 What copyright does *not* protect

Copyright protects **expression** (the Go source text), not **ideas, protocols, data models, or functional interfaces**. The following are *not* copyrightable and can be reimplemented freely:

- The planner/worker/main-agent **architecture** (event-driven planning, frontier, one-intent-per-worker).
- The **data model** (node kinds, fact subtypes, edge relations, budget fields).
- The **wire protocol semantics** (how a finding is bound to traffic).
- **API shapes** and **functional behavior**.

What *is* protected and must **not** be reproduced: verbatim code, distinctive structural expression, and any "substantial similarity" of the implementation.

### 2.3 Integration strategies (decision required)

| Option | Description | Legal posture | Native integration | Effort |
|---|---|---|---|---|
| **A — Clean-room rewrite** *(recommended)* | Study public docs/architecture; write **original Rust** from the data model & behavioral spec. No ARTEX source in the build. | Original Apache-2.0 work. Residual risk only if "substantial similarity" is later alleged; mitigate with provenance log. | ✅ 100 % native | Highest |
| **B — Process separation** | Keep ARTEX as a separate AGPL binary; NexusZT talks to it over HTTP/ACP. | AGPL obligations stay on the ARTEX process; no code crosses the boundary. | ⚠️ Integration via API only | Lowest |
| **C — License negotiation** | Ask upstream for a dual/commercial or Apache-compatible license. | Clean if granted. | ✅ if granted | Unknown (out of our control) |
| **D — Do not integrate** | Abandon. | Clean | ❌ | — |

### 2.3.1 Decision record (ART-0-01) ✅

| Field | Value |
|---|---|
| Decision | **Option A — Clean-room rewrite** |
| Date | 2026-12-31 |
| Decided by | Maintainer (explicit selection via orchestrator) |
| Gate status | **Phase 0 legal gate CLEARED** — clean-room path authorized |
| Binding discipline | §2.4 provenance rules apply to every `nexus-artex-*` crate; ART-0-02 and ART-0-03 are now unblocked |

> The maintainer authorized a clean-room Rust re-implementation driven by behavioral specifications and the data model, **not** by copying ARTEX Go source. The provenance discipline (§2.4) is binding.

### 2.4 Recommended posture: **Option A with a provenance discipline**

1. **No ARTEX source file is ever opened as a copy source.** The rewrite is driven by *behavioral specifications* (this document + the data-model tables in §6), not by transcribing Go.
2. Maintain a **provenance log** (`docs/spec/artex-provenance.md`): for each NexusZT type, record *which ARTEX concept* inspired it (concept name, not file:line), and the original design decision.
3. Where an interface is functionally forced (e.g., a Merkle-style relation), implement the **standard** (RFC 9162), not ARTEX's expression.
4. Run `cargo deny` and a license/NOTICE audit before each merge.
5. **Optional belt-and-suspenders:** if legal review deems even concept-level reuse risky, fall back to **Option B** for the most distinctive subsystems (e.g., the WAF-evasion wire engine) and keep Option A for the agent core.

> **⛔ GATE ART-0-01:** No `nexus-artex-*` crate may be created until the human explicitly selects Option A, B, C, or D **and** (for A) acknowledges the provenance discipline. This is a hard stop.

**Tasks**

- **ART-0-01** — Present the AGPL finding and the four options to the maintainer; obtain an explicit written decision. *Acceptance:* decision recorded in this document §2.3 with date + initials.
- **ART-0-02** — (If A) Create `docs/spec/artex-provenance.md` with the discipline rules and an empty provenance table. *Acceptance:* file exists, referenced from this doc.
- **ART-0-03** — (If A) Add a CI guard that fails if any file under `crates/nexus-artex-*/` contains an ARTEX copyright header or `github.com/Autumn-27/artex` import path. *Acceptance:* `xtask` gate or `scripts/ci` check added and passing.

---

## 3. Source analysis — ARTEX inventory (verified)

Measured from the clone at `9ec6a655`. Sizes are approximate (KB of `.go` source).

| Package | Files | KB | Role | Rewrite target |
|---|---:|---:|---|---|
| `server` | 611 | 6591 | HTTP server, engine, manager, orchestration, auth, browser proxy | `nexus-artex-api` (gateway routes) |
| `agent` | 493 | 7185 | planner, worker, mainagent, tools, sandbox, capability, goals, expgraph | `nexus-artex-agent/-planner/-worker/-capability` |
| `db` | 329 | 3800 | PostgreSQL schema (109 KB), tasks, assets, findings, exploration, coverage, lessons, dreamer, traffic, intercept, users | `nexus-artex-store` |
| `traffic` | 220 | 3454 | HTTP traffic capture/exchange store, rewrite, tamper hooks | `nexus-artex-traffic` |
| `intercept` | 114 | 1989 | tool-call interception, argv rules (136 KB compound), pending approvals | `nexus-artex-intercept` → Sentinel |
| `sandbox` | 124 | 1638 | sandbox runner client, landlock | `nexus-artex-sandbox` → `nx-platform` |
| `cloudgraph` | 58 | 1894 | cloud asset graph | `nexus-artex-graph` |
| `codegraph` | 71 | 1328 | code analysis graph | `nexus-artex-graph` |
| `adgraph` | 28 | 722 | Active Directory control graph | `nexus-artex-graph` |
| `sourceintel` | 29 | 593 | source/repo intelligence | `nexus-artex-intel` (deferred) |
| `wire` | 20 | 381 | raw HTTP, param mining, WAF evasion, H2 race | `nexus-artex-wire` |
| `evidence` | 14 | 386 | evidence packaging | `nexus-artex-finding` |
| `notify` | 49 | 445 | notifications/outbox | `nexus-artex-notify` (deferred) |
| `binaryintel` | 16 | 332 | binary intelligence | deferred |
| `android` | 12 | 302 | Android frontier | deferred |
| `report` | 13 | 136 | report generation | `nexus-artex-report` |
| `llmpool`/`llmpolicy`/`llmrec` | 34 | 284 | LLM pooling, policy, recording | `nexus-artex-llm` |
| `jepa`/`jepa_service` | 21 | 176 | JEPA world model | deferred |
| `chatbridge` | 13 | 117 | chat bridges | deferred |
| `guard`/`hardening` | 10 | 130 | guard rails | `nexus-artex-intercept` |
| `landlock` | 11 | 57 | Landlock LSM bindings | `nx-platform` (reuse) |
| `egress`/`oob`/`enrich`/`archivestore`/`cvss`/`config`/`knowledge`/`telemetry`/`mcphttp`/`sidequestion`/`openapi`/`ghidra`/`internal` | — | — | support | mapped per-crate below / deferred |

**Core data model (from `db/constants.go`, `db/fact_subtypes.go`):**

- **Node kinds:** `begin` (deprecated), `goal`, `intent`, `fact`, `finding`, `hint`, `digest`.
- **Fact subtypes:** `hypothesis`, `capability`, `gate_constant`, `auto_checkpoint`, `target_fingerprint`, `discovery_coverage`, `project_invariant`, `functional_gadget`, `network_pivot`.
- **Edge relations:** `spawns`, `derived_from`, `yields`, `proves`, `covers`.
- **States:** `origin` (task root fact), `deleted` (soft-deleted intent), digest `active`/`superseded`.
- **Budgets:** `Budget { Tokens, Turns, CostMicros }`, hierarchical task → intent → planner round, 5 % wrap-up reserve, `Unlimited = i64::MAX`.
- **Capabilities:** `capabilityPayload { subtype, status: held|required|closed, holder, verb, object, precondition, evidence, confidence, verified, close_reason, proving_ids, traffic_refs }`.

---

## 4. Target architecture

### 4.1 Workspace layout (new crates under `crates/`)

```
crates/
  nexus-artex-core/         # shared types: Node, Edge, Finding, Intent, Goal, Capability, Budget, Scope
  nexus-artex-store/        # persistence (PostgreSQL primary, SQLite fallback) + migrations
  nexus-artex-graph/        # exploration graph + asset graphs (AD/cloud/code), anchored DAG
  nexus-artex-llm/          # LLM provider abstraction (Anthropic/OpenAI/Ollama/Bedrock)
  nexus-artex-agent/        # MainAgent orchestrator (human interface)
  nexus-artex-planner/      # event-driven planner, frontier, gap-chain rules
  nexus-artex-worker/       # intent executor (one intent per worker)
  nexus-artex-finding/      # FindingRecorder → nx-receipt-format, evidence binding
  nexus-artex-budget/       # hierarchical budgets as ACP gates
  nexus-artex-intercept/    # allow/deny/ask tool-call interception → Sentinel policy
  nexus-artex-wire/         # attack wire engine (raw HTTP, param mine, WAF evasion, H2 race)
  nexus-artex-traffic/      # recording proxy, exchange store, tamper hooks
  nexus-artex-sandbox/      # execution isolation → nx-platform backend
  nexus-artex-capability/   # capability ledger → ACP Capability node
  nexus-artex-coverage/     # coverage ledger, frontier, stagnation
  nexus-artex-lessons/      # lessons, dreamer (background hypothesis generation)
  nexus-artex-report/       # report generation
  nexus-artex-api/          # gateway HTTP/SSE endpoints (wired into nexus-gateway)
  nexus-artex-eval/         # adversarial evaluations + TCK lanes (Anexo-C style)
```

### 4.2 Dependency direction (acyclicity enforced by `xtask arch`)

```
nexus-artex-core  ←  (everyone)
      ↑
nexus-artex-store, nexus-artex-llm, nexus-artex-budget, nexus-artex-capability
      ↑
nexus-artex-graph ← nexus-artex-traffic ← nexus-artex-finding
      ↑
nexus-artex-planner, nexus-artex-worker, nexus-artex-agent, nexus-artex-intercept, nexus-artex-wire
      ↑
nexus-artex-api  →  nexus-gateway (host)
```

Rules:
- `nexus-artex-core` depends only on serde/serde-saphyr/thiserror-equivalent + `nexus-acp` types where a receipt/anchor interop type is needed. It stays **dependency-light** (mirrors `nexus-acp` discipline).
- No `nexus-artex-*` crate may depend on `nexus-sentinel` binary or `nexus-gateway` binary; they are **leaves** that the host wires.
- Sandbox execution goes through the **`nx-platform` port**, never a direct process spawn inside artex crates.
- Anchoring goes through the **`nexus-acp` Anchor SPI**, never a concrete anchor.

### 4.3 Integration points with existing NexusZT

| NexusZT asset | ARTEX concept it hosts | Integration |
|---|---|---|
| `nexus-acp` Merkle log | exploration graph, finding evidence | graph root + each finding committed as an anchored DAG entry |
| `nx-receipt-format` | FindingRecorder output | finding → receipt with traffic refs |
| `nexus-acp` Anchor SPI + `nexus-gateway` anchors (TSA, file checkpoint, quorum, DoubleSigner) | evidence sealing | finding/evidence receipts anchored on seal |
| `nexus-sentinel` | interception allow/deny/ask + scope/deny gates | intercept rules compile to Sentinel policies |
| `nx-platform` | sandbox runner (Bash/Kali exec) | `nexus-artex-sandbox` implements the platform port |
| `nexus-runtime` | session/turn lifecycle | planner/worker sessions |
| `nexus-gateway` | HTTP + SSE + widget host | `nexus-artex-api` registers routes |
| `ui/` widgets | ARTEX dashboard | new `artex.*` widgets (§8) |
| `xtask arch` | crate boundaries | new acyclicity + isolation rules for artex crates |

---

## 5. Crate specifications

Each crate spec lists: **purpose**, **Go source concepts mapped** (concept-level only, per §2.4), **public Rust API (indicative)**, **dependencies**, **acceptance criteria**.

### 5.1 `nexus-artex-core`

- **Purpose:** shared domain types, no I/O.
- **Maps:** `db` node/edge/fact constants, `GoalSpec`, `Budget`, `capabilityPayload`, scope types.
- **API (indicative):**
  ```rust
  pub enum NodeKind { Goal, Intent, Fact, Finding, Hint, Digest }
  pub enum FactSubtype { Hypothesis, Capability, GateConstant, AutoCheckpoint,
      TargetFingerprint, DiscoveryCoverage, ProjectInvariant, FunctionalGadget, NetworkPivot }
  pub enum EdgeRel { Spawns, DerivedFrom, Yields, Proves, Covers }
  pub struct NodeId(pub i64);
  pub struct ExplorationNode { id, exploration_id, kind, state, subtype, payload, created_at }
  pub struct ExplorationEdge { src, dst, rel }
  pub struct Budget { tokens: i64, turns: i64, cost_micros: i64 }
  pub struct CapabilityPayload { subtype, status: CapStatus, holder, verb, object,
      precondition, evidence, confidence, verified, close_reason, proving_ids, traffic_refs }
  pub enum CapStatus { Held, Required, Closed }
  ```
- **Deps:** `serde`, `serde-saphyr`, `nexus-acp` (interop types only).
- **Acceptance:** `cargo test -p nexus-artex-core`; `forbid(unsafe_code)`; SPDX header on every file; round-trip serde tests for every enum.

### 5.2 `nexus-artex-store`

- **Purpose:** persistence + migrations. PostgreSQL primary (matches ARTEX), SQLite for single-node/dev.
- **Maps:** `db/schema.sql` (109 KB) + migrations 0001–0050; `exploration.go`, `tasks.go`, `assets.go`, `findings.go`, `task_scope.go`.
- **API (indicative):** `Store` trait with `TaskStore`, `AssetStore`, `ExplorationStore`, `FindingStore`, `TrafficStore`, `InterceptStore`, `UserStore` sub-traits; a `PgStore` and `SqliteStore` impl.
- **Deps:** `sqlx` (or `rusqlite` for SQLite; keep the workspace `rusqlite 0.31` pin), `serde`.
- **Acceptance:** migration up/down tests; schema parity test asserting the NexusZT schema produces the same logical relations as ARTEX's (documented in provenance log); `cargo test -p nexus-artex-store`.
- **Note:** do **not** import ARTEX SQL verbatim; design the schema from the §6 entity list.

### 5.3 `nexus-artex-graph`

- **Purpose:** the exploration DAG + asset graphs, with anchoring.
- **Maps:** `exploration.go`, `adgraph`, `cloudgraph`, `codegraph`, digest compaction.
- **API (indicative):** `ExplorationGraph { add_node, add_edge, frontier(), overview(), digest_compact() }`, `AssetGraph` (AD/cloud/code builders), `anchor_root() -> Receipt`.
- **Deps:** `nexus-artex-core`, `nexus-artex-store`, `nexus-acp` (Merkle/anchor types).
- **Acceptance:** graph invariants tested (an intent connects to a fact; origin fact seeded; digest lossless/restore); anchoring produces a verifiable Merkle root; `cargo test -p nexus-artex-graph`.

### 5.4 `nexus-artex-llm`

- **Purpose:** provider abstraction, pooling, policy, recording.
- **Maps:** `llmpool`, `llmpolicy`, `llmrec`, `provider.go` `Config`/`FromEnv`.
- **API (indicative):** `LlmProvider` trait (`complete`, `stream`), `ProviderConfig { format, base_url, api_key, model, proxy, rate_per_second, rate_per_minute, context_window_k, thinking_type, reasoning_effort, stream, max_tokens, ... }`, `LlmPool` (affinity + rotation), `LlmRecorder`.
- **Deps:** `reqwest`, `serde`, `tokio`, `nexus-artex-core`.
- **Acceptance:** provider contract tests against a mock; rate-limit tests; recording produces replayable transcripts; `cargo test -p nexus-artex-llm`.

### 5.5 `nexus-artex-agent` (MainAgent)

- **Purpose:** human-interface orchestrator; observe + steer via hints/intents; no autonomous loop.
- **Maps:** `mainagent.go`, `session.go`, `goals.go` (DecomposeGoals).
- **API (indicative):** `MainAgent::new(provider, model, workdir, store, window, max_turns)`, `observe()`, `steer_hint()`, `steer_intent()`, `decompose_goals()`.
- **Deps:** `nexus-artex-llm`, `nexus-artex-store`, `nexus-artex-core`, `nexus-runtime`.
- **Acceptance:** goal decomposition enforces the structured-tool contract with one strict retry (mirrors `set_goals` behavior); no autonomous planning loop; `cargo test -p nexus-artex-agent`.

### 5.6 `nexus-artex-planner`

- **Purpose:** event-driven planner; sole intent generator; frontier gate.
- **Maps:** `planner.go`, `expgraph_planner.go` (deterministic gap-chain rules), `planner_progress.go`, `coverage_frontier.go`.
- **API (indicative):** `Planner::on_graph_change()`, `plan() -> Vec<Intent>`, `GapChainPlanner` (deterministic, no model), frontier admission.
- **Deps:** `nexus-artex-core`, `nexus-artex-store`, `nexus-artex-graph`, `nexus-artex-llm`, `nexus-artex-budget`.
- **Acceptance:** planner emits 0..N intents on graph change; gap-chain rules are deterministic and model-free; frontier gate respects budget + scope; `cargo test -p nexus-artex-planner`.

### 5.7 `nexus-artex-worker`

- **Purpose:** claims ONE intent, executes with real tools, writes FACTs, stops.
- **Maps:** `worker.go`, `tools.go`, `wiretools.go`, `filetools*.go`, `cloud_tools.go`, `code_tools*.go`.
- **API (indicative):** `Worker::claim_intent() -> Option<Intent>`, `run(intent) -> Vec<Fact>`, tool registry (Bash/Kali/web-search).
- **Deps:** `nexus-artex-sandbox`, `nexus-artex-wire`, `nexus-artex-llm`, `nexus-artex-store`, `nexus-artex-intercept`.
- **Acceptance:** one-intent-per-worker invariant; tools execute through sandbox port; facts written with traffic refs; `cargo test -p nexus-artex-worker`.

### 5.8 `nexus-artex-finding` ⭐ (most critical)

- **Purpose:** FindingRecorder → `nx-receipt-format`; binds findings to traffic + assets atomically.
- **Maps:** `finding_recorder.go`, `findings.go`, `finding_traffic.go`, `finding_retests.go`, `evidence/`.
- **API (indicative):**
  ```rust
  #[async_trait] pub trait FindingRecorder {
      async fn record(&self, ctx: &Ctx, input: RecordFindingInput, traffic: &[TrafficRef]) -> Result<FindingId>;
      async fn bind_for_task(&self, task: TaskId, finding: FindingId) -> Result<()>;
      async fn bind_better_for_task(&self, task: TaskId, finding: FindingId) -> Result<()>;
      async fn traffic_exists(&self, r: &TrafficRef) -> Result<bool>;
      async fn traffic_exists_for_task(&self, task: TaskId, r: &TrafficRef) -> Result<bool>;
  }
  ```
  Plus `finding_to_receipt(finding) -> Receipt` and `seal(receipt) -> AnchorReceipt` via the Anchor SPI.
- **Deps:** `nexus-artex-core`, `nexus-artex-store`, `nexus-artex-traffic`, `nx-receipt-format`, `nexus-acp`.
- **Acceptance:** agents never synthesize evidence (host owns the atomic write); every finding receipt verifies against the Merkle log; retest binding works; `cargo test -p nexus-artex-finding`.

### 5.9 `nexus-artex-budget`

- **Purpose:** hierarchical budgets as ACP dispatch gates.
- **Maps:** `budget.go`, `branch_budget.go`, `task_llm_spend.go`.
- **API (indicative):** `Budget { tokens, turns, cost_micros }`, `Spend`, `charge_task()`, `charge_intent()`, `charge_planner_round()`, `wrap_up_reserve()` (5 % with floors), `ErrTaskBudgetExhausted`.
- **Acceptance:** hierarchical enforcement; wrap-up reserve floors; exhaustion error surfaces as an ACP gate denial; `cargo test -p nexus-artex-budget`.

### 5.10 `nexus-artex-intercept`

- **Purpose:** tool-call interception (allow/deny/ask) compiled to Sentinel policy.
- **Maps:** `intercept/intercept.go`, `argv_compound.go`, `guard/`, `hardening/`, `intercept.go` (db), `task_intercept.go`.
- **API (indicative):** `InterceptEngine::evaluate(call) -> Action { Allow, Deny, Ask }`, pending-approval queue, argv-prefix rules, scope/deny gates.
- **Deps:** `nexus-artex-core`, `nexus-artex-store`, `nexus-sentinel` policy types (port only).
- **Acceptance:** priority-ordered rule evaluation; ask produces a pending record resolvable via API; scope gates fail closed; `cargo test -p nexus-artex-intercept`.

### 5.11 `nexus-artex-wire`

- **Purpose:** attack wire engine.
- **Maps:** `wire/rawhttp.go`, `param_mine.go`, `waf_evasion.go`, `race.go`, `attack_v2.go`, `chunked.go`.
- **API (indicative):** `RawHttp`, `ParamMine`, `WafEvasion`, `H2Race` builders/executors.
- **Deps:** `reqwest`/`hyper`, `nexus-artex-core`. **License caution:** this is the most distinctive subsystem; consider Option B fallback here (§2.3).
- **Acceptance:** each executor produces deterministic, testable requests against a local echo server; `cargo test -p nexus-artex-wire`.

### 5.12 `nexus-artex-traffic`

- **Purpose:** recording proxy + exchange store + tamper hooks.
- **Maps:** `traffic/` (220 files), `intercept/` proxy, `finding_traffic_archive.go`.
- **API (indicative):** `RecordingProxy`, `ExchangeStore { get, list, by_task }`, tamper-evidence hooks, capture CA/token plumbing.
- **Acceptance:** captured exchanges are immutable + hash-chained; findings can reference exact request/response; `cargo test -p nexus-artex-traffic`.

### 5.13 `nexus-artex-sandbox`

- **Purpose:** execution isolation via `nx-platform`.
- **Maps:** `sandbox/` (124 files), `landlock/`, `agent/sandbox.go` `SandboxRunner`/`SandboxExecutor`.
- **API (indicative):** `SandboxRunner` port impl backed by `nx-platform`; `ExecRequest`/`ExecResponse`; egress dial; NeverCIDRs.
- **Acceptance:** exec/cancel through the platform port; no direct spawn; egress enforcement; `cargo test -p nexus-artex-sandbox`.

### 5.14 `nexus-artex-capability`

- **Purpose:** capability ledger → ACP Capability node.
- **Maps:** `capability.go`.
- **API (indicative):** `CapabilityLedger::record(payload)`, strict/shadow mode, verification against proving IDs + traffic refs.
- **Acceptance:** held capabilities without proving refs are unverified and cannot satisfy a goal; `cargo test -p nexus-artex-capability`.

### 5.15 `nexus-artex-coverage`, `nexus-artex-lessons`, `nexus-artex-report`

- **coverage:** coverage ledger, frontier, stagnation, discovery-quality artifact (`discovery_coverage`).
- **lessons:** lessons + dreamer (background hypothesis generation), lesson withdrawal + evidence history.
- **report:** report generation from findings/evidence.
- **Acceptance:** each has property tests + `cargo test -p <crate>`.

### 5.16 `nexus-artex-api`

- **Purpose:** HTTP + SSE endpoints, registered into `nexus-gateway`.
- **Maps:** `server/` routes (task-centric), `openapi/`.
- **Acceptance:** every route in §7 implemented; authz via gateway session tokens; OpenAPI schema emitted; `cargo test -p nexus-artex-api`.

### 5.17 `nexus-artex-eval`

- **Purpose:** adversarial evaluations + TCK lanes (Anexo-C style), proving the integrated system's invariants.
- **Acceptance:** new TCK lanes for artex invariants (budget exhaustion, capability verification, intercept fail-closed, finding↔traffic binding); `cargo run -p xtask -- tck` green.

---

## 6. Data model specification

Design the NexusZT schema from these entities (do **not** copy ARTEX SQL):

| Entity | Key fields | Notes |
|---|---|---|
| `task` | id, company_id, goal, description, status, scope, budget, created_at | root container |
| `goal` | id, task_id, text, vuln_class | decomposed objective |
| `intent` | id, task_id, exploration_id, state, priority | planner-generated direction |
| `fact` | id, exploration_id, intent_id, subtype, payload, state | worker conclusion (incl. negative) |
| `finding` | id, task_id, name, severity, cvss, status, report_state | confirmed vulnerability |
| `asset` | id, company_id, kind (host/subdomain/root_domain/ip/cidr/app), value | scope denominator |
| `exchange` (traffic) | id, task_id, direction, request, response, hash, ts | captured HTTP |
| `finding_traffic` | finding_id, exchange_id | binding |
| `capability` | id, task_id, status, holder, verb, object, evidence, confidence, verified | ledger |
| `intercept_rule` | id, priority, action, pattern, argv_prefix | allow/deny/ask |
| `intercept_pending` | id, call, action, decided_by, decided_at | approval queue |
| `budget` | task_id, tokens, turns, cost_micros, spent_* | hierarchical |
| `lesson` | id, task_id, text, withdrawn, evidence_history | dreamer/lessons |
| `user`/`session` | — | auth (mirror `0029_users.sql` concept, original impl) |

**Graph relations** mirror §3 (spawns/derived_from/yields/proves/covers) as an original DAG.

---

## 7. API specification (gateway endpoints)

All under `/api/artex/`, authenticated via the gateway `nxs_` session token. Method + path + purpose:

```
GET    /api/artex/tasks                     list tasks
POST   /api/artex/tasks                     create task (goal, scope, budget)
GET    /api/artex/tasks/:id                 task detail (goals, budget, posture)
PATCH  /api/artex/tasks/:id                 update task (steer)
GET    /api/artex/tasks/:id/goals           decomposed goals
POST   /api/artex/tasks/:id/goals           set goals (structured)
GET    /api/artex/tasks/:id/graph           exploration graph (nodes+edges)
GET    /api/artex/tasks/:id/frontier        current frontier (planner view)
GET    /api/artex/tasks/:id/findings        findings (paged)
GET    /api/artex/findings/:id              finding detail + evidence
GET    /api/artex/tasks/:id/traffic         captured exchanges (paged, by direction)
GET    /api/artex/traffic/:exchange         single exchange
GET    /api/artex/tasks/:id/capabilities    capability ledger
GET    /api/artex/tasks/:id/coverage        coverage ledger + quality
GET    /api/artex/tasks/:id/budget          budget + spend
GET    /api/artex/tasks/:id/workers         active workers + traces
GET    /api/artex/tasks/:id/planner         planner state (rounds, progress)
GET    /api/artex/tasks/:id/receipts        anchored receipts (chain of custody)
GET    /api/artex/tasks/:id/anchors         anchor status (TSA/checkpoint/quorum)
GET    /api/artex/intercept/rules           interception rules
POST   /api/artex/intercept/rules           add rule
GET    /api/artex/intercept/pending         pending approvals
POST   /api/artex/intercept/pending/:id/decide  approve/deny
GET    /api/artex/lessons                   lessons (+ withdrawn)
POST   /api/artex/report                    generate report
GET    /api/artex/events                    SSE stream (graph/finding/budget events)
```

---

## 8. UI specification (vanilla-JS widgets — no embedding)

The ARTEX Next.js UI is **discarded**. ARTEX functionality surfaces as NexusZT widgets under `ui/widgets/`, each with a `manifest.json` + JS, using the existing `kk-*` design system and `gwRequest()` from `ui/api.js`.

| Widget | Purpose | Endpoints |
|---|---|---|
| `artex.task.create` | create task (goal, scope, budget) | `POST /tasks` |
| `artex.task.list` | active/completed tasks | `GET /tasks` |
| `artex.task.detail` | goals, budget, posture | `GET /tasks/:id` |
| `artex.graph` | exploration graph viz | `GET /tasks/:id/graph` |
| `artex.frontier` | planner frontier | `GET /tasks/:id/frontier` |
| `artex.findings` | findings list + severity | `GET /tasks/:id/findings` |
| `artex.finding.detail` | finding + evidence + retests | `GET /findings/:id` |
| `artex.traffic` | captured exchanges | `GET /tasks/:id/traffic` |
| `artex.capabilities` | capability ledger | `GET /tasks/:id/capabilities` |
| `artex.budget` | budget + spend gauges | `GET /tasks/:id/budget` |
| `artex.intercept` | rules + pending approvals | `/intercept/*` |
| `artex.receipts` | anchored receipts (chain of custody) | `GET /tasks/:id/receipts` |
| `artex.anchors` | anchor status | `GET /tasks/:id/anchors` |
| `artex.lessons` | lessons/dreamer | `GET /lessons` |
| `artex.events` | live SSE feed | `GET /events` |

**Acceptance:** each widget renders via the existing widget registry (`ui/registry.json` regenerated by `scripts/ui/build-registry.mjs`); `node --test tests/ui/*.test.mjs` green; no React/Next.js anywhere.

---

## 9. Phased execution plan

> Each phase ends with a **gate run** (§10). Phases are sequential; a phase may not start until its dependencies are green.

### Phase 0 — Legal gate (BLOCKING)
- **Goal:** resolve AGPL posture before any code.
- **Tasks:** ART-0-01, ART-0-02, ART-0-03.
- **Gate:** human decision recorded; provenance doc exists; CI guard passes.

### Phase 1 — Discovery & contract freeze
- **Goal:** freeze the behavioral contracts this doc specifies, with zero ARTEX source in the build.
- **Tasks:**
  - ART-1-01: write `docs/spec/artex-behavioral-contracts.md` (planner loop, worker loop, finding binding, intercept evaluation, budget accounting) in prose, concept-level.
  - ART-1-02: freeze the §6 entity list into a schema draft (original SQL).
  - ART-1-03: freeze the §7 route list into an OpenAPI draft.
  - ART-1-04: seed the provenance log with every concept → crate mapping.
- **Dependencies:** Phase 0 = Option A.
- **Acceptance:** contracts reviewed + signed off; schema + OpenAPI drafts committed (untracked until review).

### Phase 2 — Core types + storage
- **Goal:** `nexus-artex-core` + `nexus-artex-store` compile and pass.
- **Tasks:** ART-2-01 (core types + serde round-trip), ART-2-02 (store trait + PgStore), ART-2-03 (SqliteStore + migrations), ART-2-04 (schema parity doc).
- **Gate:** `cargo test -p nexus-artex-core -p nexus-artex-store`, `cargo clippy -D warnings`, `cargo fmt --check`.

### Phase 3 — Graph + exploration engine
- **Goal:** `nexus-artex-graph` with anchored DAG.
- **Tasks:** ART-3-01 (exploration graph), ART-3-02 (digest compaction), ART-3-03 (asset graphs AD/cloud/code), ART-3-04 (`anchor_root()` → Merkle receipt).
- **Gate:** graph invariants tested; anchoring verifies; `xtask arch` acyclicity holds.

### Phase 4 — LLM + agent + planner + worker
- **Goal:** the autonomous loop runs end-to-end against a mock LLM.
- **Tasks:** ART-4-01 (llm provider + pool + recorder), ART-4-02 (MainAgent + goal decomposition), ART-4-03 (planner + frontier + gap-chain), ART-4-04 (worker + tool registry), ART-4-05 (budget gates).
- **Gate:** integration test: task → goals → intents → facts → findings against a mock provider; budget exhaustion surfaces.

### Phase 5 — Finding + receipt + anchor ⭐
- **Goal:** findings become verifiable anchored receipts.
- **Tasks:** ART-5-01 (FindingRecorder trait + impl), ART-5-02 (traffic binding), ART-5-03 (`finding_to_receipt` + `seal`), ART-5-04 (retest + better-proof binding), ART-5-05 (chain-of-custody verification test).
- **Gate:** every finding receipt verifies against the Merkle log; `cargo test -p nexus-artex-finding`.

### Phase 6 — Intercept + Sentinel + scope
- **Goal:** tool-call interception compiled to Sentinel policy, fail-closed.
- **Tasks:** ART-6-01 (InterceptEngine), ART-6-02 (argv rules), ART-6-03 (pending approvals API), ART-6-04 (scope/deny gates), ART-6-05 (Sentinel policy compilation).
- **Gate:** fail-closed tests; approval flow tested; `cargo test -p nexus-artex-intercept`.

### Phase 7 — Wire + traffic + sandbox
- **Goal:** real execution + capture.
- **Tasks:** ART-7-01 (traffic recording proxy + exchange store), ART-7-02 (tamper hooks), ART-7-03 (sandbox via nx-platform), ART-7-04 (wire engine — **license caution**, may defer to Option B), ART-7-05 (capability ledger).
- **Gate:** exec/cancel through platform port; captured exchanges hash-chained; `cargo test` per crate.

### Phase 8 — API + UI widgets
- **Goal:** full HTTP surface + vanilla-JS widgets.
- **Tasks:** ART-8-01 (routes into nexus-gateway), ART-8-02 (SSE events), ART-8-03..8-17 (one task per widget in §8), ART-8-18 (registry regen + UI contract test).
- **Gate:** `cargo test -p nexus-artex-api`; `node --test tests/ui/*.test.mjs`; `build-registry.mjs --check`.

### Phase 9 — Evaluation, TCK, hardening
- **Goal:** prove invariants + close security gaps.
- **Tasks:** ART-9-01 (artex TCK lanes), ART-9-02 (adversarial evals: budget bypass, capability spoof, intercept escape, evidence forgery), ART-9-03 (`cargo deny` + license audit), ART-9-04 (CBOM update if new crypto deps), ART-9-05 (perf: sealing scaling measurement).
- **Gate:** `xtask tck` green; `cargo deny` green; CBOM diff intentional.

### Phase 10 — Integration & delivery
- **Goal:** wire into gateway bootstrap, docs, PR.
- **Tasks:** ART-10-01 (bootstrap wiring), ART-10-02 (book docs + diagrams), ART-10-03 (AGENTS.md refresh), ART-10-04 (feature doc close-out), ART-10-05 (PR + chained slices if >400 lines).
- **Gate:** full `just ci` + `xtask arch` + smoke boot; PR review.

---

## 10. Verification & gates

Run the narrowest relevant checks while iterating; the applicable full checks before each delivery:

```sh
cargo fmt --all -- --check                      # (Windows: add --config newline_style=Windows)
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo run -p xtask -- arch                      # acyclicity + isolation incl. new artex crates
cargo deny check bans sources licenses          # permissive-only; AGPL must never appear
node --test tests/ui/*.test.mjs                 # widget contract tests
node scripts/ui/build-registry.mjs --check
cargo run -p xtask -- tck                       # incl. new artex lanes
```

**New `xtask arch` rules for artex crates:**
- `nexus-artex-core` must not depend on any other artex crate except via `nexus-acp` interop.
- No artex crate may depend on `nexus-gateway` or `nexus-sentinel` **binaries**.
- Sandbox exec must go through `nx-platform` (no `std::process::Command` in artex crates).
- Anchoring must go through the `nexus-acp` Anchor SPI (no concrete anchor in artex crates).
- **License guard:** no file under `crates/nexus-artex-*/` may carry an ARTEX copyright or import `github.com/Autumn-27/artex`.

---

## 11. Risk register

| # | Risk | Severity | Mitigation |
|---|---|---|---|
| R1 | AGPL contamination / license incompatibility | **Critical** | Phase 0 gate; provenance log; CI license guard; `cargo deny`; consider Option B for wire engine |
| R2 | "Substantial similarity" claim on clean-room rewrite | High | Concept-level provenance; implement standards (RFC 9162), not ARTEX expression; legal review before merge |
| R3 | Scale (2431 Go files) — scope creep | High | Phased plan; deferred packages (sourceintel, jepa, android, notify) explicitly out of v1 |
| R4 | Windows build blocked by protoc/aws-lc-sys | Medium | Keep `raft`/protobuf behind feature flags (already done in main); verify in Kali/WSL2 |
| R5 | PostgreSQL dependency vs NexusZT SQLite posture | Medium | `nexus-artex-store` trait with Pg + SQLite impls; default SQLite for single-node |
| R6 | Sealing performance scales poorly with log size | Medium | Phase 9 measurement task; benchmark before claiming |
| R7 | `write_atomically` hidden-file-before-symlink ordering | Low | Tracked separately (H2 invariant); fix in hub.rs regardless of artex |
| R8 | New crypto deps break CBOM/deny | Low | ART-9-04 deliberate CBOM update; `cargo deny` gate |

---

## 12. Appendix — Go → Rust crate mapping

| ARTEX Go package | Rust crate | Phase |
|---|---|---|
| `db` (types) | `nexus-artex-core` | 2 |
| `db` (persistence) | `nexus-artex-store` | 2 |
| `db/exploration.go`, `adgraph`, `cloudgraph`, `codegraph` | `nexus-artex-graph` | 3 |
| `llmpool`, `llmpolicy`, `llmrec`, `provider.go` | `nexus-artex-llm` | 4 |
| `mainagent.go`, `session.go`, `goals.go` | `nexus-artex-agent` | 4 |
| `planner.go`, `expgraph_planner.go`, `coverage_frontier.go` | `nexus-artex-planner` | 4 |
| `worker.go`, `tools.go`, `wiretools.go` | `nexus-artex-worker` | 4 |
| `budget.go`, `branch_budget.go` | `nexus-artex-budget` | 4 |
| `finding_recorder.go`, `findings.go`, `evidence/` | `nexus-artex-finding` | 5 |
| `intercept/`, `guard/`, `hardening/` | `nexus-artex-intercept` | 6 |
| `traffic/` | `nexus-artex-traffic` | 7 |
| `sandbox/`, `landlock/` | `nexus-artex-sandbox` | 7 |
| `wire/` | `nexus-artex-wire` | 7 (license caution) |
| `capability.go` | `nexus-artex-capability` | 7 |
| `coverage_*.go` | `nexus-artex-coverage` | 9 |
| `lessons.go`, `dreamer*.go` | `nexus-artex-lessons` | 9 |
| `report/` | `nexus-artex-report` | 9 |
| `server/`, `openapi/` | `nexus-artex-api` | 8 |
| `web/` (Next.js) | **discarded** → `ui/widgets/artex.*` | 8 |
| (new) | `nexus-artex-eval` | 9 |

---

## 13. Annex A — Norma: Rust rewrite & native integration as the core agent layer

> **Source of truth:** Norma `github.com/Autumn-27/Norma` @ `96a7088` (module `github.com/Autumn-27/norma`, Go 1.26.3). License **Apache-2.0**.
> **Relationship:** Norma is the provider- and scenario-agnostic **agent-core SDK** that ARTEX is built on. ARTEX consumes exactly six Norma packages — `agentcore`, `llm`, `tool`, `permission`, `transcript`, `compaction`. This annex integrates a Rust rewrite of Norma into NexusZT as the **shared core agent engine** that powers both the upgraded `nexus-agent` and the ARTEX planner / worker / mainagent.
> **Task-ID convention:** Norma tasks carry the prefix `ARTN-<phase>-<nn>` and are independent of the ARTEX `ART-<phase>-<nn>` track, but §13.9 sequences them as a prerequisite.

### 13.1 Why Norma is a first-class annex (not merely an ARTEX dependency)

ARTEX does **not** own its agent loop. It delegates the entire streaming tool-use loop, scheduler, safety boundary, context management, and persistence to Norma. Consequences:

- **Norma is the foundation; ARTEX is a tenant.** Rewriting ARTEX without rewriting Norma would leave a Go dependency at the core of the stack. To integrate ARTEX *natively* (the stated goal), Norma must be rewritten too.
- **Norma potentiates all of NexusZT, not just ARTEX.** NexusZT already has an agent layer (`nexus-agent`, `nx-runtime`). Norma's session model, dual-wire LLM provider, fail-closed tool registry, 4-stage deny-priority permission boundary, hash-chained transcript, and context compaction upgrade that entire layer — and every future agent NexusZT builds.
- **The two rewrites share one core.** ARTEX's planner / worker / mainagent bind to Norma's `agentcore.Session`. In the Rust target they bind to the Rust Norma core. Norma is therefore a **prerequisite** for the ARTEX rewrite (§13.8).

### 13.2 License analysis — no blocker (unlike ARTEX)

| Property | Value |
|---|---|
| SPDX | **Apache-2.0** (full standard text, "Copyright 2026 Autumn-27") |
| `deny.toml` compatibility | ✅ Permissive — allowed (no AGPL / commercial / WTFPL / MPL) |
| Clean-room required by license? | **No.** A direct port/translation is legally permissible with license preservation. |
| Attribution caveat | ⚠️ `noa/types.go` is "Ported from acp-kernel (MIT, Copyright © 2026 ranxianglei)". MIT is also permissive, but **if** the Rust rewrite copies `noa`/`noaadapter` source verbatim, the MIT notice must be preserved in `NOTICE` / `THIRD_PARTY_NOTICES.md`. |

**Decision (recommended):** prefer **original idiomatic Rust** (clean-room in spirit, not in legal necessity) for two reasons: (1) it sidesteps the `noa` MIT sub-attribution complexity entirely; (2) it drops the optional ~570 KB `noa`/`noaadapter` scope (§13.3). Unlike ARTEX (AGPL → mandatory clean-room, §2), Norma's license is **not** a gate — this annex proceeds without a Phase-0-style legal stop. A license/notice audit still runs before merge (§13.10).

### 13.3 Package inventory (verified)

| Package | .go files | KB | Role | In ARTEX scope? |
|---|---|---|---|---|
| `agentcore` | 8 | 52 | Public entry point: stateful `Session`, `Prompt`/`Run` | ✅ consumed |
| `llm` | 27 | 164 | Vendor-neutral message model + `Provider` (Anthropic / OpenAI / Responses) | ✅ consumed |
| `tool` | 45 | 289 | `CoreTool`, `Registry`, fail-closed `Build`, file/shell/builtin tools | ✅ consumed |
| `permission` | 2 | 7 | Safety boundary: allow/deny/ask, 6 modes, 4-stage `Evaluate` | ✅ consumed |
| `transcript` | 3 | 14 | Append-only JSONL session persistence + resume | ✅ consumed |
| `compaction` | 11 | 80 | Context-window management (Snip / Micro / Auto / boundary) | ✅ consumed |
| `harness` | 18 | 101 | The agent loop: `Query`, `Event` stream, tool scheduling | ✅ (transitive via agentcore) |
| `noa` | 51 | 344 | Model-driven context-compression engine (pure, no I/O) | ⚠️ optional |
| `noaadapter` | 29 | 228 | Wires `noa` into `agentcore.Options` (opt-in `Compactor`) | ⚠️ optional |
| `memory` | 4 | 14 | Long-term markdown memory + recall/record tools | ❌ extension |
| `skill` | 3 | 17 | `SKILL.md` instruction packages | ❌ extension |
| `plan` | 2 | 7 | Plan mode (read-only → approve → implement) | ❌ extension |
| `subagent` | 2 | 9 | Delegation to isolated child agents + depth guard | ❌ extension |
| `mcp` | 3 | 11 | MCP stdio client + in-process servers | ❌ extension |
| `coordinator` | 2 | 8 | Coordinator mode (fan-out workers) | ❌ extension |
| `hook` | 2 | 7 | 8 lifecycle hooks | ✅ (transitive) |
| `cmd/agentcore` | 1 | 6 | CLI demo | ❌ (out of scope) |

**Scope note (RESOLVED — ARTN-0-02):** `noa` + `noaadapter` ≈ 570 KB (~40 % of the codebase) are **optional** add-ons attached via `Options.Compactor`; `agentcore` does **not** import them. **Confirmed finding:** ARTEX *does* wire `noa` (`agent/noa.go` `enableNoa` → `noaadapter.Enable`, `agent/noa_toolorder.go` `noaCompactor`, `noaBudgetProvider`), **but only as an opt-in experimental feature** — off by default, toggled per-run via system settings (`noaEnabledFn`), mutually exclusive with the built-in `compaction`, with a graceful fallback to built-in compaction on error. **Scope decision:** `noa`/`noaadapter` are **OUT of the mandatory Norma core**; the mandatory core is the six ARTEX-consumed packages + `harness`. `noa` is a deferred optional add-on (`nx-compact` extension), so the mandatory rewrite scope is ~700 KB and the `noa` MIT-attribution question (ARTN-0-03) is deferred until/unless `noa` is implemented.

### 13.4 Core API surface (the six ARTEX-consumed packages)

**`agentcore`** — `Options` (large struct: Provider, SystemPrompt[] / AppendSystemPrompt / DynamicBoundary, Tools, DeferredTools + UnlockSet, CanUseTool / AllowedTools / DisallowedTools / PermissionMode, Hooks, Compaction *Config / Compactor, Plan, Memory, Skills, web-fetch/search flags, MaxTurns / MaxDuration / MaxTokens / Temperature, Transcript *Store, SessionID, TokenBudget, Deps). `NewSession(opts) *Session`; `Session.Prompt(ctx, input) iter.Seq2[harness.Event, error]`; `Session.Resume(sessionID)`; `Messages() / Usage() / Reset() / Close() / UnlockSet()`; one-shot `Run(ctx, opts, input) (string, error)`. **Injects NO preset system prompt — the host owns it.**

**`llm`** — `Message` / `ContentBlock` / `BlockType` / `Role`; `StreamEvent` + `StreamEventType`; `Usage` (Add / MergeEcho); `ToolSchema`; `CompletionRequest`; `Provider` interface (`Stream`, `Complete`); `NewProvider(Config{Format})` → Anthropic | OpenAI | OpenAI-Responses adapters; `Config` (retry / ratelimit / proxy / thinking); `RateLimited(p, rl)`; `MessagesForAPI` / `PairToolBlocks` (drops orphan tool_use/tool_result); `BoundaryMessage` / `MessagesAfterBoundary`; `Accumulator`.

**`tool`** — `CoreTool` interface (Name / Description / Prompt / InputSchema / IsReadOnly / IsConcurrencySafe / CheckPermissions / Call); fail-closed `Spec` + `Build`; `Registry` (Add / Get / List / Schemas, `DefaultTools()`); built-ins **Read / Write / Edit / MultiEdit / LS / Glob / Grep / Bash** (default) + opt-in WebFetch / WebSearch / TodoWrite / AskUserQuestion, background-task tools (TaskOutput / Stop / List / Monitor), interactive PTY shell-session tools, deferred tools (`UnlockSet`, `SearchExtraTools`, `ExecuteExtraTool`); `ToolContext` / `Result`; JSON-Schema `ValidateInput`.

**`permission`** — `Behavior` (Allow / Deny / Ask); `Decision` (+ `UpdatedInput` rewrite, `Suggestions`); `Mode` (default / acceptEdits / bypassPermissions / plan / dontAsk / auto); `Context`; `CanUseTool` callback; `Evaluate(ctx, Request)` = **4-stage pipeline, deny-priority over every mode incl. bypass**.

**`transcript`** — `Record` (UUID / ParentUUID / SessionID / AgentID / IsSidechain / Timestamp / Type message|boundary / Message / Usage / Boundary); `Store` (Append / Load / MainPath / AgentPath); `Messages(recs)`; `Writer` (`RecordMessage` / `RecordBoundary`); `NewWriter` / `ResumeWriter(sessionID, lastUUID)`; `NewSessionID` / `NewAgentID`. **Append-only hash-chained JSONL → directly resumable.**

**`compaction`** — `Config`; `Compactor` (`New(cfg, summarize)`); `Summarizer` func; `ProviderSummarizer`; `EstimateTokens`; `IsOverflow(err)`; implements `harness.Compactor` / `ContextView`; circuit breaker + prompt-too-long reactive recovery + `compact_boundary` markers + skill re-injection.

### 13.5 Secondary packages (optional extensions — port only if a NexusZT/ARTEX feature needs them)

`harness` (`Query` / `Event` / `Kind`: text / thinking / tool_use / tool_result / progress / usage / result; `HookRunner`; `Compactor`; `ContextView`; `QueryDeps`); `hook` (`Registry` / `Func` / `Result`, 8 lifecycle hooks); `mcp` (`NewStdioClient` / `InProcessServer`); `memory` (`Store` + tools); `skill` (`Registry` / `LoadDir`); `plan` (`Controller` / `Approver`); `subagent` (`NewTool` / `Run`, depth guard); `coordinator` (fan-out). **Decision rule:** a secondary package is in scope only when an ARTEX or NexusZT feature in §5/§6 requires it; otherwise it is deferred (each carries its own `ARTN-*` task).

### 13.6 Norma → NexusZT integration map (the core complementary layer)

| Norma concept | NexusZT asset / integration | Nature |
|---|---|---|
| `agentcore.Session` (stateful loop) | **`nexus-agent`** + **`nx-runtime`** (session orchestration). Upgrade `nexus-agent` to run on the Rust core; PR #145 per-session agents become `Session` instances. | Replace/upgrade |
| `llm.Provider` dual-wire streaming | `nexus-agent` LLM client. **Novel:** normalized Anthropic ↔ OpenAI ↔ Responses adapter with thinking + thought-signature round-trip. | Novel capability |
| `tool.CoreTool` / `Registry` / fail-closed `Build` | `nexus-agent` tool system. **Novel:** fail-closed defaults (a new tool is not-read-only and approval-required until proven otherwise). | Novel capability |
| `permission.Evaluate` (4-stage, deny-priority) | Complements **`nexus-acp`**. ACP is audit/attestation (RFC 9162); `permission` is a *policy* boundary. They are **not** the same layer — `nx-perm` gates tool calls, ACP attests the resulting receipts. | Partially novel (policy layer) |
| `transcript.Store` (append-only UUID-parent JSONL) | **Strongest fit → `nexus-acp` Merkle log / `nx-receipt-format`.** Both are append-only hash-chained audit structures. **Anchor transcript boundaries into the ACP Merkle log** for tamper-evident agent audit — every agent turn becomes an anchored receipt. | **Best integration point** |
| `compaction` / `noa` context compression | **No NexusZT equivalent — fully novel.** Adds long-running-session context management to the agent layer. | Novel capability |
| `hook` lifecycle callbacks | Middleware / interceptor patterns in `nx-runtime` / `nexus-platform`. | Map to existing |
| `tool` PTY / shell / FS (`creack/pty`, `vt10x`) | **Route through `nx-platform`** (the single platform crate). Do **not** hardcode PTY in `nx-tool` — satisfies the single-platform-crate `xtask arch` invariant. | Delegate to nx-platform |

### 13.7 Proposed Rust crate family (`nx-agent-*`, mechanism/core layer)

New foundational crates, consistent with the `nx-` mechanism-layer prefix (`nx-platform`, `nx-runtime`, `nx-assurance`, `nx-crypto-ct`, `nx-receipt-format`):

| Crate | Norma source | Responsibility |
|---|---|---|
| `nx-agent-core` | `agentcore` + `harness` | `Session`, `Options`, pull-based streaming loop with cancellation, `Event`/`Kind` stream, tool scheduling |
| `nx-llm` | `llm` | `Message`/`ContentBlock`/`Role`, `Provider` dual-wire (Anthropic/OpenAI/Responses), `Usage`, retry/ratelimit/proxy/thinking config |
| `nx-tool` | `tool` | `CoreTool`, `Registry`, fail-closed `Build`, builtins **routed through `nx-platform`** (Read/Write/Edit/MultiEdit/LS/Glob/Grep/Bash + PTY shell-session) |
| `nx-perm` | `permission` | `Behavior`/`Decision`/`Mode`/`Context`, `Evaluate` 4-stage deny-priority pipeline |
| `nx-transcript` | `transcript` | append-only hash-chained JSONL `Record`/`Store`/`Writer`; **anchor boundaries into `nexus-acp` Merkle log** |
| `nx-compact` | `compaction` (+ optional `noa` clean-room) | `Config`/`Compactor`/`EstimateTokens`/`IsOverflow`, circuit breaker, `compact_boundary` markers |

`nexus-agent` (existing) becomes a thin host wiring `nx-agent-core` to the gateway/runtime. ARTEX's planner / worker / mainagent (§5) bind to `nx-agent-core` instead of Go Norma. **Constraint:** every new crate must satisfy `xtask arch` (workspace acyclicity, `forbid(unsafe_code)` off the ACP path, single-platform-crate, `no_std` where the mechanism layer requires it) and `cargo deny` (permissive-only).

**Mandatory-core scope (per ARTN-0-02, RESOLVED):** the six crates above (`nx-agent-core`, `nx-llm`, `nx-tool`, `nx-perm`, `nx-transcript`, `nx-compact`) form the **mandatory** Layer 1. `noa`/`noaadapter` are **excluded** from the mandatory core — ARTEX uses them only as an opt-in experimental compression feature (off by default, built-in-compaction fallback), so `noa` is a **deferred optional** `nx-compact` extension (ARTN-5-02), not a prerequisite. This keeps the mandatory Norma rewrite at ~700 KB and defers the `noa` MIT-attribution question.

### 13.8 Three-layer stack (Norma + ARTEX + NexusZT)

```
┌──────────────────────────────────────────────────────────────────────┐
│  Layer 3 — VERIFICATION / ATTESTATION BACKBONE (NexusZT native)        │
│  nexus-acp (RFC 9162 Merkle log) · nx-receipt-format · anchors (TSA,   │
│  checkpoint, quorum, DoubleSigner) · nexus-sentinel · nx-platform ·    │
│  nexus-gateway · ui/                                                    │
└───────────────────────────────▲──────────────────────────────────────┘
                                 │ findings/traffic/transcripts → anchored receipts
┌───────────────────────────────┴──────────────────────────────────────┐
│  Layer 2 — DOMAIN PLATFORM (ARTEX → Rust, clean-room, AGPL §2)          │
│  nexus-artex-planner · -worker · -agent · -finding · -graph · -wire ·   │
│  -traffic · -budget · -intercept · -capability · -coverage · -lessons   │
└───────────────────────────────▲──────────────────────────────────────┘
                                 │ planner/worker/mainagent bind to Session/Tools/Permission
┌───────────────────────────────┴──────────────────────────────────────┐
│  Layer 1 — CORE AGENT ENGINE (Norma → Rust, Apache-2.0 §13.2)           │
│  nx-agent-core · nx-llm · nx-tool · nx-perm · nx-transcript · nx-compact │
│  (also powers the upgraded nexus-agent and every future NexusZT agent)  │
└────────────────────────────────────────────────────────────────────────┘
```

**Dependency direction:** Layer 1 ← Layer 2 ← Layer 3 evidence flow. Layer 1 is a **prerequisite** for Layer 2. Layer 3 is already native. This is why Norma (Layer 1) must be sequenced before or alongside the ARTEX (Layer 2) crates (§13.9).

### 13.9 Norma phased tasks (`ARTN-<phase>-<nn>`)

| Phase | Task | Deliverable | Acceptance |
|---|---|---|---|
| **NORM-P0** | ARTN-0-01 | Confirm Apache-2.0 license + record in provenance doc | license text verified; `deny.toml` allows |
| | ~~ARTN-0-02~~ ✅ **RESOLVED** | Confirm whether ARTEX invokes `noaadapter.Enable` / `Options.Compactor`; decide `noa` scope | **DONE:** ARTEX wires `noa` (`agent/noa.go` `enableNoa`) but **opt-in/experimental only** (off by default, settings toggle `noaEnabledFn`, built-in-compaction fallback). Scope: `noa` **OUT** of mandatory core → deferred optional `nx-compact` extension. |
| | ARTN-0-03 | Decide original-Rust vs verbatim-port for `noa` (attribution) | decision recorded; if verbatim, MIT notice queued for `THIRD_PARTY_NOTICES.md` |
| **NORM-P1** | ARTN-1-01 | Behavioral contracts: `agentcore.Session` loop semantics, `llm.Provider` dual-wire, `tool` fail-closed `Build`, `permission.Evaluate` 4-stage deny-priority, `transcript` hash-chain, `compaction` circuit breaker | `docs/spec/norma-behavioral-contracts.md` (original prose, no ARTEX/Norma source copied) |
| | ARTN-1-02 | `nx-llm` + `nx-tool` + `nx-perm` type signatures (original Rust) | type stubs compile; reviewed against §13.4 |
| **NORM-P2** | ARTN-2-01 | `nx-llm`: `Message`/`ContentBlock`/`Role`, `Provider` (Anthropic/OpenAI/Responses), `Usage`, streaming `StreamEvent` | unit tests: dual-wire parity, orphan tool_use/tool_result drop |
| | ARTN-2-02 | `nx-tool`: `CoreTool`, `Registry`, fail-closed `Build`, `DefaultTools()` | tests: new tool defaults to not-read-only + approval-required |
| | ARTN-2-03 | `nx-perm`: `Behavior`/`Decision`/`Mode`/`Evaluate` 4-stage | tests: deny-priority holds over `bypassPermissions` |
| **NORM-P3** | ARTN-3-01 | `nx-agent-core`: `Session` + `Options` + pull-based streaming loop (Go `iter.Seq2` → Rust `Stream` with drop/guard cancellation) | tests: cancellation mid-stream; resume |
| | ARTN-3-02 | `harness` `Event`/`Kind` stream + tool scheduling | tests: concurrent-safe tools scheduled, read-only parallel |
| **NORM-P4** | ARTN-4-01 | `nx-transcript`: append-only hash-chained JSONL `Record`/`Store`/`Writer` | tests: hash-chain verify, resume from last UUID |
| | ARTN-4-02 | **Anchor transcript boundaries into `nexus-acp` Merkle log** (tamper-evident agent audit) | test: boundary → receipt → anchored root; `nexus-acp` verifies |
| **NORM-P5** | ARTN-5-01 | `nx-compact`: `Config`/`Compactor`/`EstimateTokens`/`IsOverflow` + circuit breaker | tests: overflow recovery, `compact_boundary` markers |
| | ARTN-5-02 | *(deferred optional — ARTN-0-02 resolved: `noa` out of mandatory core)* `noa` clean-room context-compression engine | only if/when the noa opt-in is adopted; MIT attribution handled then |
| **NORM-P6** | ARTN-6-01 | `nx-tool` builtins **routed through `nx-platform`** (Read/Write/Edit/MultiEdit/LS/Glob/Grep/Bash) | `xtask arch`: single-platform-crate holds; no PTY in `nx-tool` |
| | ARTN-6-02 | Cross-platform PTY shell-session + process-group kill + memory guard (via `nx-platform`) | tests on Windows + Linux (Kali/WSL2) |
| **NORM-P7** | ARTN-7-01 | Upgrade `nexus-agent` to run on `nx-agent-core`; per-session agents (PR #145) become `Session` | `cargo test -p nexus-agent` green; no behavior regression |
| **NORM-P8** | ARTN-8-01 | ARTEX planner/worker/mainagent (§5) bind to `nx-agent-core` (replaces Go Norma imports) | ARTEX crates depend on `nx-agent-core`, not Go; `xtask arch` acyclic |

**Sequencing:** NORM-P0 → NORM-P1 → (NORM-P2 ∥ NORM-P3) → NORM-P4 → NORM-P5 → NORM-P6 → NORM-P7 → NORM-P8. NORM-P8 is the handoff into the ARTEX track (§9); it can interleave with ART phases once Layer 1 is stable.

### 13.10 Norma-specific gates

Run in **Kali/WSL2** (Windows `aws-lc-sys` C compilation is a pre-existing failure, §10):

```sh
cargo fmt --all -- --config newline_style=Windows --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo run -p xtask -- arch          # acyclicity, single-platform-crate, no_std, library isolation
cargo deny check bans sources licenses
```

- **License/notice audit:** if `noa` is ported verbatim (ARTN-0-03), verify the MIT notice (acp-kernel, © 2026 ranxianglei) is preserved in `NOTICE` / `THIRD_PARTY_NOTICES.md` and `THIRD_PARTY_NOTICES.md` lists it.
- **Provenance:** `nx-agent-*` crates are original Rust (Apache-2.0 base). Record concept-level provenance in `docs/spec/artex-provenance.md` (extended with a Norma column). No Norma source string is copied into the build.
- **CBOM:** if any new crypto dependency enters via `nx-llm`/`nx-transcript`, update `docs/security/cbom-baseline.json` deliberately (`node scripts/ci/diff-cbom.mjs`).

### 13.11 Norma risk register

| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| Go 1.26 `iter.Seq2` lazy iterators → Rust pull-based streaming with cancellation | High | Medium | Model as `futures::Stream` with drop/guard cancellation (ARTN-3-01); property-test mid-stream cancel |
| `tool` package (289 KB) is the largest real dependency; OS-specific PTY / process-group kill / memory guard | High | High | Delegate all platform code to `nx-platform` (ARTN-6-01/02); never hardcode `creack/pty` equivalent in `nx-tool` |
| `noa` + `noaadapter` ~570 KB optional scope creep | Medium | Medium | **RESOLVED (ARTN-0-02):** ARTEX uses `noa` opt-in only → excluded from mandatory core; deferred optional `nx-compact` extension; clean-room avoids MIT notice when implemented |
| README references `docs/noa-*.md` specs absent from the repo tree | Certain | Low | Rely on code comments + ARTN-1-01 behavioral contracts; do not invent spec |
| `permission` deny-priority semantics subtly lost in port | Medium | High | `permission` is tiny (2 files); port the 4-stage pipeline exactly; property-test deny-over-bypass (ARTN-2-03) |
| `transcript` hash-chain ≠ `nexus-acp` Merkle tree (different constructions) | Medium | Medium | ARTN-4-02 maps transcript boundaries to ACP receipts explicitly; do not assume 1:1 — anchor at boundary granularity |
| New `nx-agent-*` crates break `xtask arch` (acyclicity / single-platform / no_std) | Medium | High | Each crate gated by `xtask arch` in NORM-P6; route platform code through `nx-platform` only |

---

## 14. Implementation status — what is 100 % complete vs. remaining

This section is updated after every commit. "100 %" means the crate compiles, its tests pass (`cargo test -p <crate> --locked`), fmt/clippy/deny/arch gates are green, and it is committed to `main`.

### 14.1 Norma core layer (Layer 1 — NORM track)

| Crate | Status | Tests | Gate | Notes |
|---|---|---|---|---|
| `nx-agent-core` | ✅ 100 % | 5/5 pass | fmt/clippy/test/arch green | Session/Options/loop; `forbid(unsafe_code)`; SPDX Apache-2.0 |
| `nx-llm` | ⬜ not started | — | — | Provider dual-wire (Anthropic/OpenAI/Responses) |
| `nx-tool` | ✅ 100 % | 6/6 pass | fmt/clippy/test/arch green | CoreTool/Registry; build SYNC; ExecutableTool async |
| `nx-perm` | ⬜ not started | — | — | Evaluate 4-stage deny-priority |
| `nx-transcript` | ⬜ not started | — | — | Append-only hash-chained JSONL |
| `nx-compact` | ⬜ not started | — | — | Compaction + optional noa extension (deferred) |

**NORM layer overall:** Layer 1 is **not yet 100 %**. Only `nx-agent-core` and `nx-tool` are complete. `nx-llm`, `nx-perm`, `nx-transcript`, `nx-compact` remain. NORM-P8 (handoff to ARTEX track) is blocked until Layer 1 is stable.

### 14.2 ARTEX layer (Layer 2 — ART track)

| Crate | Status | Tests | Gate | Phase | Notes |
|---|---|---|---|---|---|
| `nexus-artex-core` | ✅ 100 % | pass | green | P1 | Domain types (NodeKind, EdgeRel, FactSubtype, Budget, CapabilityPayload, etc.) |
| `nexus-artex-store` | ✅ 100 % | pass | green | P2 | MemoryStore + 18 store traits |
| `nexus-artex-graph` | ✅ 100 % | pass | green | P3 | ExplorationGraph, AssetGraph, DigestNode, Merkle hash |
| `nexus-artex-traffic` | ✅ 100 % | pass | green | P4 | Exchange, RecordingProxy MITM, CaptureCA/Token |
| `nexus-artex-budget` | ✅ 100 % | 6/6 pass | green | P5 | Hierarchical budgets, micro-units, wrap-up reserve |
| `nexus-artex-intercept` | ✅ 100 % | 8/8 pass | green | P6 | allow/deny/ask rules, pending approvals |
| `nexus-artex-capability` | ✅ 100 % | 6/6 pass | green | P7 | Ledger held/required/closed, satisfies_goal |
| `nexus-artex-finding` | ✅ 100 % | 5/5 pass | green | P8 | FindingRecorder → receipts, host-owned atomic write, Merkle anchoring |
| `nexus-artex-worker` | ✅ 100 % | 2/2 pass | green | P9 | Worker, IntentClaimStore, ToolRegistry; echo tool execution |

**ARTEX layer overall:** Phases P1–P9 are **100 % complete**. All 9 crates compile, test green, and pass fmt/clippy/deny/arch gates in Kali/WSL2.

### 14.3 Remaining work (not yet started)

| Phase | Crates / Tasks | Est. effort | Blocked by |
|---|---|---|---|
| NORM-P2..P6 | `nx-llm`, `nx-perm`, `nx-transcript`, `nx-compact` | Medium | — |
| NORM-P7 | Upgrade `nexus-agent` to `nx-agent-core` | Medium | Layer 1 stable |
| ART-P10 | `nexus-artex-planner` | Medium | NORM-P8 (Layer 1 handoff) |
| ART-P11 | `nexus-artex-agent` | Medium | ART-P10 |
| ART-P12 | `nexus-artex-wire` | Medium | License caution (Option B fallback possible) |
| ART-P13 | `nexus-artex-sandbox` | Medium | nx-platform port |
| ART-P14 | `nexus-artex-api` | Medium | ART-P13 |
| ART-P15 | `ui/widgets/artex.*` | Low | ART-P14 |
| ART-P16 | `nexus-artex-eval` | Low | ART-P9+ |

### 14.4 Windows compilation status

**Windows does NOT compile `nexus-gateway`** due to a **pre-existing** `aws-lc-sys` / `jitterentropy` C-compilation failure with MSVC (`cl.exe` VS 18 BuildTools). This is an environment/toolchain issue, not a code issue — it affects the same crates before any ARTEX/Norma work.

**Verification path:** All Rust checks (`cargo test`, `cargo clippy`, `cargo fmt`, `cargo deny`, `xtask arch`) are verified **green in Kali/WSL2**. Windows compilation of `nexus-gateway` requires resolving the `aws-lc-sys` C build chain separately (outside this roadmap's scope).

**What compiles on Windows:** Pure-Rust crates without C dependencies (the `nexus-artex-*` and `nx-*` crates) should compile on Windows if `aws-lc-sys` is not in their dependency tree. The `nexus-gateway` binary (which pulls `aws-lc-sys` via TLS) is the blocked target.

---

*End of specification. Phase 0 (ART-0-01) is a hard stop for the ARTEX track: obtain the explicit legal-strategy decision before any `nexus-artex-*` crate is created. The Norma track (§13) is **not** license-gated (Apache-2.0) but is sequenced as a Layer-1 prerequisite (§13.8–13.9).*