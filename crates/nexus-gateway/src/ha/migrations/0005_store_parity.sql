-- 0005_store_parity.sql: Additive parity columns for PostgresOpsStore,
-- PostgresPayloadStore, and PostgresAuthStore (never mutates 0001..0004).

-- AuthStore parity (sessions lifecycle + tenant profile selection)
ALTER TABLE sessions
    ADD COLUMN IF NOT EXISTS last_seen_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS revoked_at   TIMESTAMPTZ;

ALTER TABLE tenants
    ADD COLUMN IF NOT EXISTS profile_id TEXT;

-- PayloadStore parity (base64/envelope ciphertext string + DEK handle + ms ts)
ALTER TABLE payloads
    ALTER COLUMN ciphertext DROP NOT NULL,
    ALTER COLUMN nonce      DROP NOT NULL;

ALTER TABLE payloads
    ADD COLUMN IF NOT EXISTS ciphertext_text TEXT,
    ADD COLUMN IF NOT EXISTS dek_id          TEXT,
    ADD COLUMN IF NOT EXISTS created_at_ms   BIGINT;

-- Salted commitment parity (monotonic id + encrypted salt string + ms ts)
ALTER TABLE salted_commitments
    ALTER COLUMN encrypted_salt  DROP NOT NULL,
    ALTER COLUMN created_at_unix DROP NOT NULL;

ALTER TABLE salted_commitments
    ADD COLUMN IF NOT EXISTS id              BIGSERIAL,
    ADD COLUMN IF NOT EXISTS salt_ciphertext TEXT,
    ADD COLUMN IF NOT EXISTS created_at_ms   BIGINT;
