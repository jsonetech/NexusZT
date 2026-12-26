-- 0002_evidence_plane.sql: Tenant-isolated Evidence Plane tables with RLS.
-- All metrics/deltas use integer basis points (zero floats).

CREATE TABLE IF NOT EXISTS ai_systems (
    tenant_id          TEXT NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    system_id          TEXT NOT NULL,
    version            TEXT NOT NULL,
    name               TEXT NOT NULL,
    role               TEXT NOT NULL,
    risk_tier          TEXT NOT NULL,
    annex_iii_point    TEXT,
    performs_profiling BOOLEAN NOT NULL,
    retention_class    TEXT NOT NULL,
    blocked_deploy     BOOLEAN NOT NULL DEFAULT FALSE,
    receipt_id         TEXT,
    body_json          JSONB NOT NULL,
    updated_at_unix    BIGINT NOT NULL,
    PRIMARY KEY (tenant_id, system_id, version)
);
ALTER TABLE ai_systems ENABLE ROW LEVEL SECURITY;
DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_policies WHERE tablename = 'ai_systems' AND policyname = 'tenant_isolation') THEN
        CREATE POLICY tenant_isolation ON ai_systems
            USING (tenant_id = current_setting('nexus.tenant_id', true));
    END IF;
END $$;

CREATE TABLE IF NOT EXISTS protocol_events_idx (
    tenant_id        TEXT NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    receipt_id       TEXT NOT NULL,
    system_id        TEXT NOT NULL,
    system_version   TEXT NOT NULL,
    correlation_id   TEXT NOT NULL,
    trace_id         TEXT,
    parent_event_id  TEXT,
    protocol         TEXT NOT NULL,
    event_type       TEXT NOT NULL,
    outcome          TEXT NOT NULL,
    seq              BIGINT NOT NULL,
    occurred_at_unix BIGINT NOT NULL,
    PRIMARY KEY (tenant_id, receipt_id)
);
CREATE INDEX IF NOT EXISTS idx_pg_proto_corr ON protocol_events_idx(tenant_id, correlation_id, occurred_at_unix);
CREATE INDEX IF NOT EXISTS idx_pg_proto_sys  ON protocol_events_idx(tenant_id, system_id, occurred_at_unix);
ALTER TABLE protocol_events_idx ENABLE ROW LEVEL SECURITY;
DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_policies WHERE tablename = 'protocol_events_idx' AND policyname = 'tenant_isolation') THEN
        CREATE POLICY tenant_isolation ON protocol_events_idx
            USING (tenant_id = current_setting('nexus.tenant_id', true));
    END IF;
END $$;

CREATE TABLE IF NOT EXISTS oversight_queue (
    tenant_id           TEXT NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    interrupt_id        TEXT NOT NULL,
    thread_id           TEXT NOT NULL,
    system_id           TEXT NOT NULL,
    correlation_id      TEXT NOT NULL,
    trigger_receipt_id  TEXT,
    requires_dual_ctrl  BOOLEAN NOT NULL DEFAULT FALSE,
    state               TEXT NOT NULL,
    tool_kind           TEXT NOT NULL,
    target_rel          TEXT NOT NULL,
    params_hash_hex     TEXT NOT NULL,
    dissent             TEXT,
    policy_verdict      TEXT NOT NULL,
    rule_id             TEXT NOT NULL,
    agent_rationale     TEXT,
    reviewer_note       TEXT,
    first_reviewer      TEXT,
    second_reviewer     TEXT,
    decision_kind       TEXT,
    justification       TEXT,
    expires_at_unix     BIGINT NOT NULL,
    created_at_unix     BIGINT NOT NULL,
    decided_at_unix     BIGINT,
    receipt_id          TEXT,
    PRIMARY KEY (tenant_id, interrupt_id)
);
CREATE INDEX IF NOT EXISTS idx_pg_oversight_thread ON oversight_queue(tenant_id, thread_id, state);
CREATE INDEX IF NOT EXISTS idx_pg_oversight_state  ON oversight_queue(tenant_id, state, expires_at_unix);
ALTER TABLE oversight_queue ENABLE ROW LEVEL SECURITY;
DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_policies WHERE tablename = 'oversight_queue' AND policyname = 'tenant_isolation') THEN
        CREATE POLICY tenant_isolation ON oversight_queue
            USING (tenant_id = current_setting('nexus.tenant_id', true));
    END IF;
END $$;

CREATE TABLE IF NOT EXISTS change_envelopes (
    tenant_id         TEXT NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    envelope_id       TEXT NOT NULL,
    system_id         TEXT NOT NULL,
    system_version    TEXT NOT NULL,
    baseline_bps      INTEGER NOT NULL,
    allowed_delta_bps INTEGER NOT NULL,
    receipt_id        TEXT NOT NULL,
    body_json         JSONB NOT NULL,
    created_at_unix   BIGINT NOT NULL,
    PRIMARY KEY (tenant_id, envelope_id)
);
ALTER TABLE change_envelopes ENABLE ROW LEVEL SECURITY;
DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_policies WHERE tablename = 'change_envelopes' AND policyname = 'tenant_isolation') THEN
        CREATE POLICY tenant_isolation ON change_envelopes
            USING (tenant_id = current_setting('nexus.tenant_id', true));
    END IF;
END $$;

CREATE TABLE IF NOT EXISTS test_reports (
    tenant_id        TEXT NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    receipt_id       TEXT NOT NULL,
    system_id        TEXT NOT NULL,
    system_version   TEXT NOT NULL,
    envelope_id      TEXT,
    within_envelope  BOOLEAN,
    bias_passed      BOOLEAN NOT NULL,
    robust_passed    BOOLEAN NOT NULL,
    executed_at_unix BIGINT NOT NULL,
    body_json        JSONB NOT NULL,
    PRIMARY KEY (tenant_id, receipt_id)
);
ALTER TABLE test_reports ENABLE ROW LEVEL SECURITY;
DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_policies WHERE tablename = 'test_reports' AND policyname = 'tenant_isolation') THEN
        CREATE POLICY tenant_isolation ON test_reports
            USING (tenant_id = current_setting('nexus.tenant_id', true));
    END IF;
END $$;

CREATE TABLE IF NOT EXISTS retention_policies (
    tenant_id        TEXT NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    system_id        TEXT NOT NULL,
    retention_class  TEXT NOT NULL,
    min_retain_until BIGINT NOT NULL,
    worm_bucket_uri  TEXT,
    updated_at_unix  BIGINT NOT NULL,
    PRIMARY KEY (tenant_id, system_id)
);
ALTER TABLE retention_policies ENABLE ROW LEVEL SECURITY;
DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_policies WHERE tablename = 'retention_policies' AND policyname = 'tenant_isolation') THEN
        CREATE POLICY tenant_isolation ON retention_policies
            USING (tenant_id = current_setting('nexus.tenant_id', true));
    END IF;
END $$;
