-- 0007_login_and_layouts_parity.sql: Additive parity tables/columns for
-- zero-SQLite auth, registration, rate limiting, and UI layout persistence.

ALTER TABLE tenants
    ADD COLUMN IF NOT EXISTS slug TEXT;

CREATE UNIQUE INDEX IF NOT EXISTS idx_tenants_slug
    ON tenants (slug)
    WHERE slug IS NOT NULL;

CREATE TABLE IF NOT EXISTS login_attempts (
    ip           TEXT NOT NULL,
    email        TEXT NOT NULL,
    window_start TIMESTAMPTZ NOT NULL,
    count        BIGINT NOT NULL,
    PRIMARY KEY (ip, email)
);

CREATE TABLE IF NOT EXISTS user_layouts (
    user_id     TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    profile_id  TEXT NOT NULL,
    breakpoint  TEXT NOT NULL,
    layout_json TEXT NOT NULL,
    updated_at  TIMESTAMPTZ NOT NULL,
    PRIMARY KEY (user_id, profile_id, breakpoint)
);

CREATE TABLE IF NOT EXISTS role_layouts (
    tenant_id   TEXT NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    role        TEXT NOT NULL CHECK (role IN ('owner', 'operator', 'verifier', 'auditor')),
    layout_json TEXT NOT NULL,
    PRIMARY KEY (tenant_id, role)
);
