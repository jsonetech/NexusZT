-- 0003_receipt_log_and_payloads.sql: Fork-proof linear receipt chain & encrypted payloads.

CREATE TABLE IF NOT EXISTS receipt_log (
    tenant_id      TEXT NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    seq            BIGINT NOT NULL,
    prev_hash      TEXT NOT NULL,
    payload_sha256 TEXT NOT NULL,
    signed_json    JSONB NOT NULL,
    fencing_epoch  BIGINT NOT NULL,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (tenant_id, seq),
    -- Database-enforced linear chain invariant: two writers can never fork prev_hash.
    UNIQUE (tenant_id, prev_hash)
);
CREATE INDEX IF NOT EXISTS idx_receipt_log_sha ON receipt_log(tenant_id, payload_sha256);
ALTER TABLE receipt_log ENABLE ROW LEVEL SECURITY;
DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_policies WHERE tablename = 'receipt_log' AND policyname = 'tenant_isolation') THEN
        CREATE POLICY tenant_isolation ON receipt_log
            USING (tenant_id = current_setting('nexus.tenant_id', true));
    END IF;
END $$;

CREATE TABLE IF NOT EXISTS payloads (
    tenant_id      TEXT NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    receipt_id     TEXT NOT NULL,
    ciphertext     BYTEA NOT NULL,
    nonce          BYTEA NOT NULL,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (tenant_id, receipt_id)
);
ALTER TABLE payloads ENABLE ROW LEVEL SECURITY;
DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_policies WHERE tablename = 'payloads' AND policyname = 'tenant_isolation') THEN
        CREATE POLICY tenant_isolation ON payloads
            USING (tenant_id = current_setting('nexus.tenant_id', true));
    END IF;
END $$;

CREATE TABLE IF NOT EXISTS salted_commitments (
    tenant_id       TEXT NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    commitment_hex  TEXT NOT NULL,
    encrypted_salt  BYTEA NOT NULL,
    receipt_id      TEXT,
    created_at_unix BIGINT NOT NULL,
    PRIMARY KEY (tenant_id, commitment_hex)
);
ALTER TABLE salted_commitments ENABLE ROW LEVEL SECURITY;
DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_policies WHERE tablename = 'salted_commitments' AND policyname = 'tenant_isolation') THEN
        CREATE POLICY tenant_isolation ON salted_commitments
            USING (tenant_id = current_setting('nexus.tenant_id', true));
    END IF;
END $$;
