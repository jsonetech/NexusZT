# ARTEX → NexusZT Behavioral Contracts (Phase 1 freeze)

**Status:** draft for review — Phase 1 (ART-1-01) contract freeze; zero ARTEX source in the build.
**Derived from:** `docs/spec/ARTEX-Rust-Native-Integration-Roadmap.md` §5 (crate specs) and §9 (phase acceptance criteria). Concept-level prose only; no code transcription.
**Companions:** `docs/spec/artex-provenance.md` (discipline), `docs/spec/artex-schema-draft.sql` (ART-1-02), `docs/spec/artex-openapi-draft.yaml` (ART-1-03).

Each contract below states **Purpose**, numbered **Invariants** (each must map to at least one test), and **Failure semantics**. Invariants are written so a TCK lane or unit test can assert them directly.

---

## C1. Planner loop (`nexus-artex-planner`)

**Purpose.** The planner is the sole generator of intents. It is event-driven: it reacts to graph changes rather than polling or running on a timer.

**Invariants.**

1. **Event-driven activation.** A planning cycle runs only in response to a graph-change event (new fact, new intent, new finding, digest compaction). No autonomous background loop exists.
2. **Bounded emission.** Each cycle emits **0..N** intents. Emitting zero is a normal outcome (nothing admissible, frontier saturated, or budget-gated); the planner never blocks the graph waiting to emit exactly one.
3. **Frontier gate.** An intent is admitted only if it lands on the current frontier: it advances unexplored coverage, is within task scope, and passes the intercept/scope gates. Off-frontier intents are rejected at admission, not at execution.
4. **Deterministic gap-chain rules are model-free.** The gap-chain planner derives candidate intents from graph gaps using deterministic rules; it requires no LLM. Given the same graph state it produces the same candidate set (testable without any provider mock).
5. **Budget admission.** A cycle admits intents only while the task/intent budget hierarchy (C6) allows it; a budget denial yields zero intents, never a partially-admitted over-budget batch.
6. **Sole generator.** No other component (worker, MainAgent, dreamer) creates planner intents; hints from MainAgent (C3) enter the graph as steer inputs, and only the planner converts them into intents.

**Failure semantics.** Provider unavailability degrades the cycle to the model-free gap-chain rules (rule 4), never to a crash or a stall. A rejected admission is recorded with its rejection reason (budget / scope / frontier / intercept) so the frontier view (roadmap §7) can explain stagnation.

---

## C2. Worker loop (`nexus-artex-worker`)

**Purpose.** A worker is a short-lived executor: it claims exactly one intent, runs it with real tools, records conclusions, and stops.

**Invariants.**

1. **One intent per worker.** `claim_intent()` hands out at most one intent; the worker executes it and terminates. No worker ever holds two intents concurrently (the claim is atomic at the store level).
2. **Sandbox-only execution.** Every tool invocation (Bash/Kali, wire, file, cloud, code tools) executes through the `nx-platform` sandbox port. No direct process spawn exists inside artex crates (enforced by `xtask arch`).
3. **Facts with traffic refs.** Every FACT the worker writes carries its provenance: the intent it answers, and — for any claim grounded in observed HTTP traffic — references to the exact captured exchanges (C4 binding rules apply to findings; facts carry traffic refs for traceability).
4. **Negative results are facts.** A failed or inconclusive execution writes a FACT (negative conclusion), not a silent stop; the graph must be able to record "tried X, learned Y".
5. **Budget-aware charging.** Model turns and tool executions charge the intent-level and task-level budgets (C6); a charge exhaustion aborts the worker with a gate denial, and the intent is released back to the frontier in a claimable state.
6. **Intercept compliance.** Every tool call passes the intercept engine (C5) before execution; a Deny aborts the intent, an Ask parks it in the pending queue.

**Failure semantics.** Worker crash ⇒ the claimed intent reverts to unclaimed (no orphaned "running" intents); partial facts already written remain (they are evidence of what was learned). Timeouts kill through the platform port's cancel path.

---

## C3. MainAgent (`nexus-artex-agent`)

**Purpose.** The human-interface orchestrator. It observes the run and steers it; it does not plan or execute.

**Invariants.**

1. **Observe + steer only.** MainAgent exposes `observe()`, `steer_hint()`, `steer_intent()` (a human-authored intent), and `decompose_goals()`. It has **no autonomous loop**: it never schedules itself, never polls, never acts without a human or session event.
2. **Hints and intents enter the graph, not the planner's queue.** A steer produces a graph node (hint) that the planner consumes on its next event-driven cycle (C1 rule 6); MainAgent never calls the planner directly.
3. **Goal decomposition contract.** `decompose_goals()` demands a structured-tool call from the provider: the goal set must arrive as a conforming tool invocation. A non-conforming response triggers **exactly one strict retry**; a second non-conforming response fails the decomposition with an error — there is no free-form fallback and no retry loop.
4. **Session lifecycle.** MainAgent state lives in `nexus-runtime` session/turn lifecycle; a decomposed goal set is immutable per task unless a human steers again.

**Failure semantics.** Provider errors surface to the session as errors (never swallowed); a failed decomposition leaves prior goals untouched.

---

## C4. Finding binding (`nexus-artex-finding`, `nexus-artex-traffic`)

**Purpose.** A finding is only as trustworthy as the traffic that proves it. The binding from finding to evidence to anchored receipt is owned entirely by the host.

**Invariants.**

1. **Agents never synthesize evidence.** A worker/planner can *request* a finding and *reference* traffic; it cannot create exchange records, cannot forge traffic refs, and cannot write the finding row itself. Only `FindingRecorder` (host-side) writes findings.
2. **Host owns the atomic write.** Finding row + finding→traffic bindings are committed atomically by the host store; a partially-bound finding (finding without its referenced exchanges) cannot exist.
3. **Refs must resolve.** Every `TrafficRef` on a finding is validated (`traffic_exists_for_task`) against the task's captured exchanges at bind time; a dangling ref rejects the bind.
4. **Finding → traffic → receipt chain.** `finding_to_receipt()` produces an `nx-receipt-format` receipt whose payload commits to the finding identity and its traffic refs; `seal()` commits it through the `nexus-acp` Anchor SPI. Every finding receipt verifies against the Merkle log (RFC 9162 via `nexus-acp`), giving chain of custody.
5. **Immutability of evidence.** Captured exchanges are immutable and hash-chained (`nexus-artex-traffic`); a finding's evidence cannot be retro-edited — re-evidence goes through retest binding (new receipts, superseding old ones).
6. **Retests and better proofs.** `bind_for_task` / `bind_better_for_task` attach retest evidence to an existing finding without mutating prior bindings; the receipt history shows both.

**Failure semantics.** Any violation (agent-written finding, dangling ref, missing traffic) is a hard error surfaced to the caller and recorded as an audit event; it never degrades to a warning.

---

## C5. Intercept evaluation (`nexus-artex-intercept` → Sentinel)

**Purpose.** Every tool call is evaluated against allow/deny/ask rules and scope/deny gates before execution; the rule set compiles to `nexus-sentinel` policy.

**Invariants.**

1. **Priority-ordered evaluation.** Rules carry priorities; the highest-priority matching rule decides. Evaluation is total: a call with no matching rule receives the default action (deny), never "allow by absence".
2. **Three actions only.** `Allow` (execute), `Deny` (abort, record reason), `Ask` (park in the pending-approval queue; the call does not execute until a human decides via the API — approve or deny).
3. **Ask is resolvable and auditable.** Every Ask produces a pending record (call, action, decider, timestamp) resolvable through `POST /api/artex/intercept/pending/:id/decide`; decisions are recorded, and an expired/undecided ask stays denied.
4. **Scope/deny gates fail closed.** Task scope checks and hard deny gates are evaluated *before* the rule table; any error in gate evaluation (missing scope data, store failure, rule-compile failure) yields **Deny**. Fail-open is impossible by construction: the default when in doubt is no execution.
5. **Sentinel compilation is lossless or blocking.** Compiling the rule set to Sentinel policy must preserve decision semantics; if compilation cannot prove equivalence, the engine refuses to activate the rule set (stays fail-closed) rather than run a lossy mapping.

**Failure semantics.** Engine unavailability ⇒ all calls denied. A pending-approval store failure ⇒ asks cannot be created ⇒ the corresponding calls are denied (rule 4).

---

## C6. Budget accounting (`nexus-artex-budget`)

**Purpose.** Hierarchical budgets bound what an autonomous run may spend, enforced as ACP dispatch gates rather than post-hoc accounting.

**Invariants.**

1. **Three levels.** Budgets nest **task → intent → planner round**. A charge is applied to the level that incurred it and rolls up to ancestors; any level's exhaustion blocks further dispatch at or below that level.
2. **Three dimensions.** Each level tracks tokens, turns, and cost (micro-units); exhaustion in any dimension is exhaustion of the level. Unlimited is an explicit sentinel value, never an accidental overflow.
3. **5% wrap-up reserve with floors.** Each task budget reserves ~5% for wrap-up (final facts, finding binds, receipt seals); the reserve has absolute floors so tiny budgets still reserve something meaningful. Normal dispatch may consume at most (budget − reserve); only wrap-up-class operations may dip into the reserve.
4. **Exhaustion = gate denial.** A dispatch that would exceed budget is *denied at the gate* (ACP-style): the intent is not claimed, the planner cycle emits zero (C1 rule 5), the worker stops (C2 rule 5). Exhaustion is a normal, recorded outcome — never an exception that corrupts state.
5. **Charges are atomic and durable.** A charge (and the corresponding spend record) commits atomically; a crash between execution and charging cannot double-charge or lose spend silently.
6. **Surfaces are queryable.** Current budget and spend per level are readable via `GET /api/artex/tasks/:id/budget` (roadmap §7) for UI gauges and stagnation analysis.

**Failure semantics.** Store failure while charging ⇒ the dispatch fails closed (no execution without a charge). Reserve arithmetic is pure and property-tested (no float drift: integer micro-units only).

---

## Cross-contract notes

- C1↔C6: planner admission consults budgets before emitting (roadmap Phase 4 gate: "budget exhaustion surfaces").
- C2↔C5: no tool executes without an intercept decision; no Ask executes without a human.
- C2↔C4: facts carry traffic refs; findings carry validated bindings; only the host writes either evidence chain.
- C4↔Anchor: every finding receipt verifies against the `nexus-acp` Merkle log — the Phase 5 gate ("every finding receipt verifies").
- These contracts are the freeze target for Phase 1 sign-off and the specification source for the Phase 9 TCK lanes (`nexus-artex-eval`: budget bypass, capability spoof, intercept escape, evidence forgery).
