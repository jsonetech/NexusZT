-- 0004_a2a_tasks.sql: Tenant-isolated persistent backing store for nexus-a2a TaskBackingStore.

CREATE TABLE IF NOT EXISTS a2a_tasks (
    tenant_id    TEXT NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    task_id      TEXT NOT NULL,
    version      BIGINT NOT NULL,
    payload_json JSONB NOT NULL,
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (tenant_id, task_id)
);
ALTER TABLE a2a_tasks ENABLE ROW LEVEL SECURITY;
DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_policies WHERE tablename = 'a2a_tasks' AND policyname = 'tenant_isolation') THEN
        CREATE POLICY tenant_isolation ON a2a_tasks
            USING (tenant_id = current_setting('nexus.tenant_id', true));
    END IF;
END $$;
