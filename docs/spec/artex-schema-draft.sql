-- ============================================================================
-- ARTEX -> NexusZT : NexusZT-native exploration schema (DRAFT, ART-1-02)
-- ============================================================================
-- Status      : draft for Phase 1 review (untracked until sign-off).
-- Dialect     : PostgreSQL 16+ (primary). A SQLite mirror is a Phase 2 concern
--               (nexus-artex-store SqliteStore); this draft is the PG canonical.
-- Provenance  : CLEAN-ROOM. ARTEX is AGPL-3.0; NO ARTEX SQL is copied, translated,
--               or adapted. This schema is an ORIGINAL design derived from the
--               concept-level sources below. See docs/spec/artex-provenance.md.
-- Sources     : docs/spec/ARTEX-Rust-Native-Integration-Roadmap.md §6 (entity list)
--               and §3 (graph relations); docs/spec/artex-behavioral-contracts.md
--               (C1 planner, C2 worker, C3 MainAgent, C4 finding binding,
--               C5 intercept, C6 budget).
-- Invariants  : each comment block names the contract invariant it enforces.
--               Every invariant maps to at least one TCK lane / unit test (Phase 9).
-- Naming      : snake_case tables/columns; BIGINT identity PKs; TIMESTAMPTZ for all
--               instants; JSONB for open payloads; no ARTEX identifiers reused.
-- ============================================================================

BEGIN;

-- ----------------------------------------------------------------------------
-- 0. Extensions / domains
-- ----------------------------------------------------------------------------
CREATE EXTENSION IF NOT EXISTS pgcrypto;          -- gen_random_uuid(), digest()

-- Budget dimensions are integer micro-units only (C6: "no float drift").
CREATE DOMAIN artex_micros   AS BIGINT CHECK (VALUE >= 0);
CREATE DOMAIN artex_count    AS BIGINT CHECK (VALUE >= 0);
-- "Unlimited" is an explicit sentinel (-1), never an accidental overflow (C6.2).
CREATE DOMAIN artex_budget_qty AS BIGINT
  CHECK (VALUE = -1 OR VALUE >= 0);

-- ----------------------------------------------------------------------------
-- 1. task — root container (roadmap §6)
-- ----------------------------------------------------------------------------
CREATE TABLE artex_task (
  id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  company_id    BIGINT,                          -- owning company (scope anchor)
  goal          TEXT    NOT NULL,                -- operator's final objective
  description   TEXT,                            -- free-form task brief
  status        TEXT    NOT NULL DEFAULT 'created'
                CHECK (status IN ('created','running','paused','completed','archived')),
  scope         JSONB   NOT NULL DEFAULT '{}'::jsonb,  -- registered asset scope (minimal-scope)
  created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
  archived_at   TIMESTAMPTZ
);
CREATE INDEX artex_task_company_idx ON artex_task (company_id);
CREATE INDEX artex_task_status_idx  ON artex_task (status);

-- ----------------------------------------------------------------------------
-- 2. goal — decomposed objective (C3.3; roadmap §6)
--    A goal is a final deliverable, not an attack step. Immutable per task
--    unless a human steers again (C3.4).
-- ----------------------------------------------------------------------------
CREATE TABLE artex_goal (
  id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  task_id       BIGINT NOT NULL REFERENCES artex_task (id) ON DELETE CASCADE,
  ord           INTEGER NOT NULL DEFAULT 0,      -- decomposition order
  text          TEXT    NOT NULL CHECK (length(btrim(text)) > 0),  -- C3.3: non-empty
  vuln_class    TEXT,                            -- optional vulnerability class tag
  created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (task_id, ord)
);
CREATE INDEX artex_goal_task_idx ON artex_goal (task_id);

-- ----------------------------------------------------------------------------
-- 3. exploration — the anchored DAG container for one task's graph (C1/C2)
--    Origin fact is seeded at task creation (every intent traces back to it).
-- ----------------------------------------------------------------------------
CREATE TABLE artex_exploration (
  id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  task_id       BIGINT NOT NULL REFERENCES artex_task (id) ON DELETE CASCADE,
  origin_node_id BIGINT,                         -- seeded origin fact (filled below)
  anchored_root TEXT,                            -- Merkle root of the anchored graph (Phase 3)
  created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (task_id)
);

-- ----------------------------------------------------------------------------
-- 4. node — exploration graph node (roadmap §5.1 NodeKind; §3 relations)
--    kind: goal | intent | fact | finding | hint | digest
--    state: origin | active | confirmed | deleted | superseded | ...
--    subtype: optional fact subtyping (capability, hypothesis, gate_constant,
--             auto_checkpoint, target_fingerprint, discovery_coverage,
--             project_invariant, functional_gadget, network_pivot).
-- ----------------------------------------------------------------------------
CREATE TABLE artex_node (
  id              BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  exploration_id  BIGINT NOT NULL REFERENCES artex_exploration (id) ON DELETE CASCADE,
  kind            TEXT   NOT NULL
                  CHECK (kind IN ('goal','intent','fact','finding','hint','digest')),
  state           TEXT   NOT NULL DEFAULT 'active'
                  CHECK (state IN ('origin','active','confirmed','deleted','superseded')),
  subtype         TEXT,                          -- fact subtyping (see header)
  payload         JSONB  NOT NULL DEFAULT '{}'::jsonb,
  delete_reason   TEXT,                          -- set when state='deleted'
  created_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX artex_node_expl_kind_idx ON artex_node (exploration_id, kind);
CREATE INDEX artex_node_subtype_idx   ON artex_node (exploration_id, subtype);

-- Origin fact back-reference (C2: "an intent must connect to a fact" from the start).
ALTER TABLE artex_exploration
  ADD CONSTRAINT artex_expl_origin_fk
  FOREIGN KEY (origin_node_id) REFERENCES artex_node (id);

-- ----------------------------------------------------------------------------
-- 5. edge — exploration graph edge (roadmap §3: spawns/derived_from/yields/proves/covers)
--    C2.3 / C4: facts and findings carry lineage; an intent connects to a fact.
-- ----------------------------------------------------------------------------
CREATE TABLE artex_edge (
  id              BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  exploration_id  BIGINT NOT NULL REFERENCES artex_exploration (id) ON DELETE CASCADE,
  src_node_id     BIGINT NOT NULL REFERENCES artex_node (id) ON DELETE CASCADE,
  dst_node_id     BIGINT NOT NULL REFERENCES artex_node (id) ON DELETE CASCADE,
  rel             TEXT   NOT NULL
                  CHECK (rel IN ('spawns','derived_from','yields','proves','covers')),
  created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (exploration_id, src_node_id, dst_node_id, rel),
  CHECK (src_node_id <> dst_node_id)            -- no self-edges
);
CREATE INDEX artex_edge_src_idx ON artex_edge (exploration_id, src_node_id);
CREATE INDEX artex_edge_dst_idx ON artex_edge (exploration_id, dst_node_id);

-- ----------------------------------------------------------------------------
-- 6. intent — planner-generated direction (C1 sole generator; C2 one-per-worker)
--    state: admissible | claimed | running | done | released | rejected
--    claim is atomic at the store level (C2.1): a partial unique index on
--    (task_id) WHERE state='claimed' would over-restrict; instead we rely on
--    SELECT ... FOR UPDATE SKIP LOCKED in the store. The state machine is the
--    contract; the DB enforces the allowed states.
-- ----------------------------------------------------------------------------
CREATE TABLE artex_intent (
  id              BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  task_id         BIGINT NOT NULL REFERENCES artex_task (id) ON DELETE CASCADE,
  exploration_id  BIGINT NOT NULL REFERENCES artex_exploration (id) ON DELETE CASCADE,
  node_id         BIGINT NOT NULL REFERENCES artex_node (id) ON DELETE CASCADE,  -- kind='intent'
  state           TEXT   NOT NULL DEFAULT 'admissible'
                  CHECK (state IN ('admissible','claimed','running','done','released','rejected')),
  priority        DOUBLE PRECISION NOT NULL DEFAULT 0,
  rejection_reason TEXT,                          -- budget | scope | frontier | intercept (C1)
  claimed_by      TEXT,                           -- worker lease id (null when unclaimed)
  claimed_at      TIMESTAMPTZ,
  created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX artex_intent_task_state_idx ON artex_intent (task_id, state);
CREATE INDEX artex_intent_node_idx       ON artex_intent (node_id);

-- ----------------------------------------------------------------------------
-- 7. fact — worker conclusion, including negative results (C2.4)
--    Provenance: the intent it answers + optional traffic refs (C2.3).
--    Ledger subtypes (capability/hypothesis/gate_constant/discovery_coverage/
--    project_invariant/functional_gadget/network_pivot/target_fingerprint/
--    auto_checkpoint) live in artex_node.subtype; this table holds fact detail.
-- ----------------------------------------------------------------------------
CREATE TABLE artex_fact (
  id              BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  node_id         BIGINT NOT NULL REFERENCES artex_node (id) ON DELETE CASCADE,  -- kind='fact'
  exploration_id  BIGINT NOT NULL REFERENCES artex_exploration (id) ON DELETE CASCADE,
  intent_id       BIGINT REFERENCES artex_intent (id) ON DELETE SET NULL,        -- C2.3 provenance
  summary         TEXT,                          -- human-readable conclusion
  negative        BOOLEAN NOT NULL DEFAULT FALSE, -- C2.4: negative result is still a fact
  traffic_refs    JSONB  NOT NULL DEFAULT '[]'::jsonb,  -- exchange ids referenced (C2.3)
  created_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX artex_fact_intent_idx ON artex_fact (intent_id);
CREATE INDEX artex_fact_expl_idx   ON artex_fact (exploration_id);

-- ----------------------------------------------------------------------------
-- 8. asset — scope denominator (roadmap §6; minimal-scope principle C1/C3)
--    kind: host | subdomain | root_domain | ip | cidr | app
-- ----------------------------------------------------------------------------
CREATE TABLE artex_asset (
  id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  company_id    BIGINT,
  kind          TEXT   NOT NULL
                CHECK (kind IN ('host','subdomain','root_domain','ip','cidr','app')),
  value         TEXT   NOT NULL,
  approved      BOOLEAN NOT NULL DEFAULT FALSE,   -- operator-approved scope entry
  created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (company_id, kind, value)
);
CREATE INDEX artex_asset_company_idx ON artex_asset (company_id);

-- ----------------------------------------------------------------------------
-- 9. exchange — captured HTTP traffic, immutable + hash-chained (C4.5; §5.12)
--    Tamper-evidence: prev_hash chains exchanges per task; hash commits to the
--    request/response bytes. Evidence is never retro-edited (C4.5).
-- ----------------------------------------------------------------------------
CREATE TABLE artex_exchange (
  id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  task_id       BIGINT NOT NULL REFERENCES artex_task (id) ON DELETE CASCADE,
  direction     TEXT   NOT NULL CHECK (direction IN ('request','response')),
  url           TEXT   NOT NULL,
  method        TEXT,
  headers       JSONB  NOT NULL DEFAULT '{}'::jsonb,
  body          BYTEA,
  status        INTEGER,                          -- response status (when direction='response')
  ts            TIMESTAMPTZ NOT NULL DEFAULT now(),
  hash          TEXT   NOT NULL,                  -- digest of the exchange bytes
  prev_hash     TEXT,                             -- hash-chain link (null for first)
  UNIQUE (task_id, hash)
);
CREATE INDEX artex_exchange_task_ts_idx ON artex_exchange (task_id, ts);
CREATE INDEX artex_exchange_dir_idx     ON artex_exchange (task_id, direction);

-- ----------------------------------------------------------------------------
-- 10. finding — confirmed vulnerability (C4; roadmap §6)
--     Agents never synthesize evidence; only the host FindingRecorder writes
--     this row (C4.1). report_state tracks the reporting lifecycle.
-- ----------------------------------------------------------------------------
CREATE TABLE artex_finding (
  id              BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  task_id         BIGINT NOT NULL REFERENCES artex_task (id) ON DELETE CASCADE,
  node_id         BIGINT REFERENCES artex_node (id) ON DELETE SET NULL,  -- kind='finding'
  name            TEXT   NOT NULL,
  severity        TEXT   NOT NULL
                  CHECK (severity IN ('info','low','medium','high','critical')),
  cvss            TEXT,                           -- CVSS vector string (optional)
  status          TEXT   NOT NULL DEFAULT 'open'
                  CHECK (status IN ('open','confirmed','remediated','rejected','duplicate')),
  report_state    TEXT   NOT NULL DEFAULT 'draft'
                  CHECK (report_state IN ('draft','ready','reported')),
  receipt_id      TEXT,                           -- nx-receipt-format id once sealed (C4.4)
  created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX artex_finding_task_idx  ON artex_finding (task_id);
CREATE INDEX artex_finding_sev_idx   ON artex_finding (task_id, severity);

-- ----------------------------------------------------------------------------
-- 11. finding_traffic — finding <-> exchange binding (C4.2/C4.3)
--     Atomic with the finding row (host-owned). Every ref must resolve at bind
--     time (C4.3): a dangling ref rejects the bind. Retest/better-proof bindings
--     are appended, never mutating prior bindings (C4.6).
-- ----------------------------------------------------------------------------
CREATE TABLE artex_finding_traffic (
  id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  finding_id    BIGINT NOT NULL REFERENCES artex_finding (id) ON DELETE CASCADE,
  exchange_id   BIGINT NOT NULL REFERENCES artex_exchange (id) ON DELETE CASCADE,
  kind          TEXT   NOT NULL DEFAULT 'primary'
                CHECK (kind IN ('primary','retest','better_proof')),  -- C4.6
  bound_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (finding_id, exchange_id, kind)
);
CREATE INDEX artex_finding_traffic_fx_idx ON artex_finding_traffic (finding_id);
CREATE INDEX artex_finding_traffic_ex_idx ON artex_finding_traffic (exchange_id);

-- ----------------------------------------------------------------------------
-- 12. capability — capability ledger (C4 / §5.14; roadmap §6)
--     status: held | required | closed. A held capability without proving refs
--     is unverified and cannot satisfy a goal (§5.14 acceptance).
-- ----------------------------------------------------------------------------
CREATE TABLE artex_capability (
  id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  task_id       BIGINT NOT NULL REFERENCES artex_task (id) ON DELETE CASCADE,
  node_id       BIGINT REFERENCES artex_node (id) ON DELETE SET NULL,  -- subtype='capability'
  status        TEXT   NOT NULL DEFAULT 'held'
                CHECK (status IN ('held','required','closed')),
  holder        TEXT   NOT NULL,                  -- actor/principal
  verb          TEXT   NOT NULL,                  -- action verb
  object        TEXT   NOT NULL,                  -- target object/resource
  precondition  TEXT,
  evidence      TEXT   NOT NULL,                  -- mandatory (C4 / §5.14)
  confidence    TEXT   NOT NULL DEFAULT 'medium'
                CHECK (confidence IN ('low','medium','high')),
  verified      BOOLEAN NOT NULL DEFAULT FALSE,   -- true only with proving refs
  close_reason  TEXT,
  proving_ids   JSONB  NOT NULL DEFAULT '[]'::jsonb,  -- finding/fact ids
  traffic_refs  JSONB  NOT NULL DEFAULT '[]'::jsonb,  -- exchange ids
  created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX artex_capability_task_idx ON artex_capability (task_id);
CREATE INDEX artex_capability_status_idx ON artex_capability (task_id, status);

-- ----------------------------------------------------------------------------
-- 13. intercept_rule — allow/deny/ask rules (C5; roadmap §6)
--     Priority-ordered; highest-priority matching rule decides (C5.1).
--     Default action when nothing matches is DENY (C5.1/C5.4 fail-closed).
-- ----------------------------------------------------------------------------
CREATE TABLE artex_intercept_rule (
  id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  task_id       BIGINT REFERENCES artex_task (id) ON DELETE CASCADE,  -- null = global
  priority      INTEGER NOT NULL DEFAULT 100,     -- lower number = higher priority
  action        TEXT    NOT NULL CHECK (action IN ('allow','deny','ask')),
  pattern       TEXT,                             -- tool/argv pattern
  argv_prefix   TEXT,                             -- argv-prefix rule (compound)
  enabled       BOOLEAN NOT NULL DEFAULT TRUE,
  created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX artex_intercept_rule_task_idx ON artex_intercept_rule (task_id, priority);

-- ----------------------------------------------------------------------------
-- 14. intercept_pending — approval queue (C5.3)
--     Every Ask produces a pending record; resolvable via
--     POST /api/artex/intercept/pending/:id/decide. Expired/undecided stays denied.
-- ----------------------------------------------------------------------------
CREATE TABLE artex_intercept_pending (
  id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  task_id       BIGINT NOT NULL REFERENCES artex_task (id) ON DELETE CASCADE,
  call          JSONB  NOT NULL,                  -- the parked tool call
  action        TEXT   NOT NULL DEFAULT 'ask' CHECK (action = 'ask'),
  state         TEXT   NOT NULL DEFAULT 'pending'
                CHECK (state IN ('pending','approved','denied','expired')),
  decided_by    TEXT,
  decided_at    TIMESTAMPTZ,
  expires_at    TIMESTAMPTZ,
  created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX artex_intercept_pending_task_idx ON artex_intercept_pending (task_id, state);

-- ----------------------------------------------------------------------------
-- 15. budget — hierarchical budgets, ACP dispatch gates (C6; roadmap §6)
--     Levels: task | intent | planner_round. Dimensions: tokens, turns,
--     cost_micros. wrap_up_reserve_pct ~5% with absolute floors (C6.3).
--     Exhaustion = gate denial (C6.4), never a corrupting exception.
-- ----------------------------------------------------------------------------
CREATE TABLE artex_budget (
  id                  BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  task_id             BIGINT NOT NULL REFERENCES artex_task (id) ON DELETE CASCADE,
  level               TEXT   NOT NULL DEFAULT 'task'
                      CHECK (level IN ('task','intent','planner_round')),
  parent_budget_id    BIGINT REFERENCES artex_budget (id) ON DELETE CASCADE,  -- nesting
  tokens              artex_budget_qty NOT NULL DEFAULT -1,   -- -1 = unlimited
  turns               artex_budget_qty NOT NULL DEFAULT -1,
  cost_micros         artex_budget_qty NOT NULL DEFAULT -1,
  spent_tokens        artex_count   NOT NULL DEFAULT 0,
  spent_turns         artex_count   NOT NULL DEFAULT 0,
  spent_cost_micros   artex_micros  NOT NULL DEFAULT 0,
  wrap_up_reserve_pct DOUBLE PRECISION NOT NULL DEFAULT 5.0 CHECK (wrap_up_reserve_pct >= 0),
  wrap_up_floor_micros artex_micros NOT NULL DEFAULT 0,       -- absolute floor (C6.3)
  created_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at          TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX artex_budget_task_idx ON artex_budget (task_id, level);

-- Atomic charge ledger (C6.5: charge + spend commit atomically; no double-charge).
CREATE TABLE artex_budget_charge (
  id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  budget_id     BIGINT NOT NULL REFERENCES artex_budget (id) ON DELETE CASCADE,
  tokens        artex_count NOT NULL DEFAULT 0,
  turns         artex_count NOT NULL DEFAULT 0,
  cost_micros   artex_micros NOT NULL DEFAULT 0,
  reason        TEXT,
  created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX artex_budget_charge_budget_idx ON artex_budget_charge (budget_id);

-- ----------------------------------------------------------------------------
-- 16. lesson — lessons + dreamer (roadmap §6; §5.15)
--     withdrawn flag + evidence history (re-evidence, not mutation).
-- ----------------------------------------------------------------------------
CREATE TABLE artex_lesson (
  id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  task_id       BIGINT REFERENCES artex_task (id) ON DELETE CASCADE,
  text          TEXT   NOT NULL,
  withdrawn     BOOLEAN NOT NULL DEFAULT FALSE,
  evidence_history JSONB NOT NULL DEFAULT '[]'::jsonb,
  created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX artex_lesson_task_idx ON artex_lesson (task_id);

-- ----------------------------------------------------------------------------
-- 17. receipt_anchor — anchored receipts chain-of-custody (C4.4; §5.8/§5.16)
--     finding/evidence receipts sealed through the nexus-acp Anchor SPI; the
--     Merkle root verifies against the RFC 9162 log.
-- ----------------------------------------------------------------------------
CREATE TABLE artex_receipt_anchor (
  id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  task_id       BIGINT NOT NULL REFERENCES artex_task (id) ON DELETE CASCADE,
  finding_id    BIGINT REFERENCES artex_finding (id) ON DELETE SET NULL,
  receipt       JSONB  NOT NULL,                  -- nx-receipt-format payload
  merkle_root   TEXT   NOT NULL,
  anchor_kind   TEXT   NOT NULL DEFAULT 'checkpoint'
                CHECK (anchor_kind IN ('tsa','checkpoint','quorum','doublesign')),
  sealed_at     TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX artex_receipt_anchor_task_idx ON artex_receipt_anchor (task_id);
CREATE INDEX artex_receipt_anchor_root_idx ON artex_receipt_anchor (merkle_root);

-- ----------------------------------------------------------------------------
-- 18. user / session — auth (roadmap §6; concept only, original impl)
--     Mirrors the *concept* of gateway users/sessions; the NexusZT gateway
--     nxs_ session token remains the auth source of truth for the API.
-- ----------------------------------------------------------------------------
CREATE TABLE artex_user (
  id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  username      TEXT   NOT NULL UNIQUE,
  created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE artex_session (
  id            TEXT   PRIMARY KEY,               -- nxs_ session token
  user_id       BIGINT REFERENCES artex_user (id) ON DELETE CASCADE,
  identity      JSONB  NOT NULL DEFAULT '{}'::jsonb,
  created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
  expires_at    TIMESTAMPTZ
);
CREATE INDEX artex_session_user_idx ON artex_session (user_id);

-- ----------------------------------------------------------------------------
-- Trigger: keep updated_at fresh on mutable tables
-- ----------------------------------------------------------------------------
CREATE OR REPLACE FUNCTION artex_touch_updated_at() RETURNS TRIGGER AS $$
BEGIN
  NEW.updated_at := now();
  RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER artex_task_touch        BEFORE UPDATE ON artex_task
  FOR EACH ROW EXECUTE FUNCTION artex_touch_updated_at();
CREATE TRIGGER artex_intent_touch      BEFORE UPDATE ON artex_intent
  FOR EACH ROW EXECUTE FUNCTION artex_touch_updated_at();
CREATE TRIGGER artex_finding_touch     BEFORE UPDATE ON artex_finding
  FOR EACH ROW EXECUTE FUNCTION artex_touch_updated_at();
CREATE TRIGGER artex_budget_touch      BEFORE UPDATE ON artex_budget
  FOR EACH ROW EXECUTE FUNCTION artex_touch_updated_at();

COMMIT;

-- ============================================================================
-- End of draft. Phase 2 (nexus-artex-store) will add: migration up/down tests,
-- a SQLite mirror, and the schema-parity document (roadmap §5.2, ART-2-04).
-- This file is a DRAFT for Phase 1 review; it is untracked until sign-off.
-- ============================================================================