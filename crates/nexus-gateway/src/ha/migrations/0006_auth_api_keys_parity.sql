-- 0006_auth_api_keys_parity.sql: Additive parity columns for API keys and
-- invitations matching SQLite AuthStore semantics (leaves 0001..0005 intact).

ALTER TABLE api_keys
    ALTER COLUMN label DROP NOT NULL;

ALTER TABLE api_keys
    ADD COLUMN IF NOT EXISTS name TEXT;

UPDATE api_keys SET name = label WHERE name IS NULL AND label IS NOT NULL;

ALTER TABLE invitations
    ADD COLUMN IF NOT EXISTS created_at  TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS consumed_at TIMESTAMPTZ;

UPDATE invitations
SET consumed_at = used_at
WHERE consumed_at IS NULL AND used_at IS NOT NULL;
