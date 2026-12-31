# ARTEX → NexusZT Provenance Log

**Status:** active — binding discipline document for every `nexus-artex-*` crate.
**Authority:** `docs/spec/ARTEX-Rust-Native-Integration-Roadmap.md` §2.4 (Option A clean-room rewrite, decided 2026-12-31, task ART-0-01).
**Companion artifacts:** `docs/spec/artex-behavioral-contracts.md`, `docs/spec/artex-schema-draft.sql`, `docs/spec/artex-openapi-draft.yaml`.

---

## 1. Purpose

ARTEX (`github.com/BaaRai/ARTEX`, Go module `github.com/Autumn-27/artex`, AGPL-3.0) cannot be copied, linked, or vendored into the NexusZT workspace (Apache-2.0; `deny.toml` bans AGPL). The maintainer authorized **Option A: clean-room rewrite** — NexusZT re-implements the ARTEX agent platform from behavioral specifications and the data model, never from ARTEX source text.

This document records, for every planned NexusZT artifact, *which ARTEX concept inspired it* (concept name only — never file:line), the original design decision behind the NexusZT implementation, and whether any ARTEX source was ever consulted. It exists to answer a "substantial similarity" challenge with evidence of independent authorship.

## 2. Clean-room discipline rules (binding; roadmap §2.4)

1. **No ARTEX source file is ever opened as a copy source.** The rewrite is driven by behavioral specifications — the roadmap (§5 crate specs, §6 data model, §7 API, §9 phase contracts) — not by transcribing Go.
2. **Concept-level provenance only.** Every NexusZT type, trait, table, and endpoint records here the ARTEX *concept* that inspired it and the original design decision. File names and line numbers of ARTEX source are never used as provenance.
3. **Implement standards, not ARTEX's expression.** Where an interface is functionally forced (Merkle inclusion, receipt canonicalization, timestamping), the NexusZT implementation follows the published standard (RFC 9162, the `nx-receipt-format` spec) and existing NexusZT crates (`nexus-acp`, `nexus-verify`), never ARTEX's rendering of the same idea.
4. **License gates before every merge.** `cargo deny check bans sources licenses` plus a license/NOTICE audit must pass before any change touching `nexus-artex-*` is merged. AGPL must never appear in the workspace.
5. **Automated contamination guard.** `cargo run -p xtask -- arch` runs the license guard (ART-0-03): it fails if any file under `crates/nexus-artex-*/` contains an ARTEX copyright header, the `Autumn-27` holder token, an upstream-repository reference (`github.com/BaaRai`), an AGPL SPDX identifier, or the ARTEX Go import path. The guard passes trivially while no `nexus-artex-*` crate exists and activates automatically as soon as one is created.
6. **Consultation log below.** If a behavioral detail is genuinely ambiguous and ARTEX source must be read read-only for understanding, the consultation is logged in §4 before the artifact is written. Reading never licenses copying; artifacts are written from the spec in the author's own structure.

## 3. Provenance table (seeded from roadmap §12)

Every row: the design decision is an **original NexusZT decision** recorded at spec time. "ARTEX source consulted?" is `no` unless a §4 log entry covers it.

| ARTEX concept | NexusZT crate | Design decision (original) | ARTEX source consulted? |
|---|---|---|---|
| `db` node/edge/fact/budget/capability types | `nexus-artex-core` | Dependency-light shared domain types (serde-only plus `nexus-acp` interop) designed from roadmap §5.1/§6; enums (`NodeKind`, `FactSubtype`, `EdgeRel`, `CapStatus`) are NexusZT declarations with serde round-trip tests; `forbid(unsafe_code)` per NexusZT crate discipline. | no |
| `db` persistence layer | `nexus-artex-store` | Original `Store` trait (`TaskStore`/`AssetStore`/`ExplorationStore`/`FindingStore`/`TrafficStore`/`InterceptStore`/`UserStore`) with PostgreSQL and SQLite implementations; schema designed from the roadmap §6 entity list (`docs/spec/artex-schema-draft.sql`), never from ARTEX SQL. Workspace `rusqlite 0.31` pin respected. | no |
| exploration/AD/cloud/code graph concepts | `nexus-artex-graph` | Anchored exploration DAG: graph root committed as a receipt through the `nexus-acp` Anchor SPI; Merkle semantics implemented per RFC 9162 via existing `nexus-acp`, not ARTEX's expression. Asset graphs are NexusZT builders over the same DAG primitives. | no |
| LLM pooling/policy/recording concepts | `nexus-artex-llm` | `LlmProvider` trait (`complete`/`stream`) with provider config, affinity pool, rate limiting, and replayable recording designed from roadmap §5.4; contract-tested against a mock provider. | no |
| main-agent/session/goal-decomposition concepts | `nexus-artex-agent` | MainAgent as observe-and-steer orchestrator (hints/intents), goal decomposition with structured-tool contract and exactly one strict retry; explicitly **no autonomous loop** (roadmap §5.5, §9 Phase 1 contract). | no |
| planner/frontier/gap-chain concepts | `nexus-artex-planner` | Event-driven planner: sole intent generator, emits 0..N intents on graph change; deterministic, model-free gap-chain rules; frontier admission gated by budget and scope (roadmap §5.6). | no |
| worker/tool-registry concepts | `nexus-artex-worker` | One-intent-per-worker invariant: claim → execute through the sandbox port → write FACTs with traffic refs → stop (roadmap §5.7). | no |
| hierarchical budget concepts | `nexus-artex-budget` | Task → intent → planner-round budget hierarchy enforced as ACP dispatch gates; 5% wrap-up reserve with floors; exhaustion surfaces as a gate denial (roadmap §5.9). | no |
| finding-recorder/evidence concepts | `nexus-artex-finding` | FindingRecorder trait whose output is an `nx-receipt-format` receipt sealed through the Anchor SPI; host owns the atomic finding→traffic→receipt write; agents never synthesize evidence (roadmap §5.8). | no |
| intercept/guard/hardening concepts | `nexus-artex-intercept` | Priority-ordered allow/deny/ask evaluation compiled to `nexus-sentinel` policy (port only); pending-approval queue; scope/deny gates fail closed (roadmap §5.10). | no |
| traffic-capture concepts | `nexus-artex-traffic` | Recording proxy with immutable, hash-chained exchange store; findings reference exact request/response pairs (roadmap §5.12). | no |
| sandbox/Landlock concepts | `nexus-artex-sandbox` | Execution isolation implemented exclusively through the `nx-platform` port; no direct process spawn inside artex crates (enforced by `xtask arch`); egress enforcement via platform policy. | no |
| raw-HTTP/WAF-evasion/H2-race concepts | `nexus-artex-wire` | **License caution (roadmap §5.11, R1):** most distinctive subsystem; deterministic, echo-server-tested builders in the clean-room design, with an explicit Option B (process separation) fallback decision reserved for this crate before implementation. | no |
| capability-ledger concept | `nexus-artex-capability` | Capability ledger mapping to an ACP `Capability` node; held capabilities without proving refs + traffic refs remain unverified and cannot satisfy a goal (roadmap §5.14). | no |
| coverage/frontier/stagnation concepts | `nexus-artex-coverage` | Coverage ledger and frontier with stagnation detection and a `discovery_coverage` quality artifact; property-tested (roadmap §5.15). | no |
| lessons/dreamer concepts | `nexus-artex-lessons` | Lessons with withdrawal and evidence history; background hypothesis generation (dreamer) as a bounded, non-blocking service (roadmap §5.15). | no |
| report-generation concept | `nexus-artex-report` | Reports generated from findings/evidence records; rendering is a NexusZT design over `nx-receipt-format` outputs. | no |
| server/routes/OpenAPI concepts | `nexus-artex-api` | Task-centric HTTP+SSE surface registered into `nexus-gateway`; all routes under `/api/artex/` authenticated with gateway `nxs_` session tokens; original OpenAPI draft (`docs/spec/artex-openapi-draft.yaml`) designed from roadmap §7. | no |
| Next.js dashboard | **discarded** → `ui/widgets/artex.*` | No UI embedding, no React/Next.js: NexusZT vanilla-JS widgets on the existing `kk-*` design system and `gwRequest()` (roadmap §8); widget registry regenerated by `scripts/ui/build-registry.mjs`. | no |
| (new — no ARTEX counterpart) | `nexus-artex-eval` | Adversarial evaluations and TCK lanes (budget bypass, capability spoof, intercept escape, evidence forgery) in the NexusZT Anexo-C style; original work (roadmap §5.17, Phase 9). | no |

## 4. Consultation log

Any read-only ARTEX source contact for disambiguation must be logged here **before** the derived artifact is written. This table is currently empty: as of ART-0-02/ART-1-04 (2026-12-31), **no ARTEX source has been consulted**.

| Date | Task | Topic consulted | Nature of contact | Effect on artifact |
|---|---|---|---|---|
| — | — | — | — | — |

## 5. Enforcement

- **CI/arch gate:** `cargo run -p xtask -- arch` → `assert_no_artex_license_contamination` (xtask/src/arch.rs, ART-0-03). Fails on ARTEX copyright headers, `autumn-27` tokens, `github.com/BaaRai` references, AGPL SPDX identifiers, or the ARTEX import path under any `crates/nexus-artex-*/` tree; passes trivially while no such crate exists.
- **Dependency policy:** `cargo deny check bans sources licenses` (workspace `deny.toml` bans AGPL); run before every merge touching artex crates (Phase 9 gate ART-9-03).
- **Audit trail:** this file is updated in the same commit as any artifact it covers; the §4 log makes zero-consultation status falsifiable.
