-- Optional TOTP MFA for password login (Part of #250).
-- Secrets at rest use VULYK_SECRETS_KEY envelope (ciphertext + nonce columns).

ALTER TABLE users
    ADD COLUMN IF NOT EXISTS mfa_totp_enabled BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS mfa_totp_secret_ct BYTEA,
    ADD COLUMN IF NOT EXISTS mfa_totp_secret_nonce BYTEA,
    ADD COLUMN IF NOT EXISTS mfa_totp_pending_ct BYTEA,
    ADD COLUMN IF NOT EXISTS mfa_totp_pending_nonce BYTEA;

COMMENT ON COLUMN users.mfa_totp_enabled IS 'When true, password login requires a TOTP (or recovery) code';
COMMENT ON COLUMN users.mfa_totp_secret_ct IS 'AES-GCM ciphertext of base32 TOTP secret (enabled)';
COMMENT ON COLUMN users.mfa_totp_pending_ct IS 'AES-GCM ciphertext of pending secret during enrollment';

CREATE TABLE IF NOT EXISTS user_mfa_recovery_codes (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    -- Argon2id PHC string (same hasher as passwords); salted, not lookup-by-hash.
    code_hash TEXT NOT NULL,
    used_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS user_mfa_recovery_codes_user_id_idx
    ON user_mfa_recovery_codes (user_id);

CREATE TABLE IF NOT EXISTS mfa_login_challenges (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    -- Argon2id PHC of the secret segment of vulyk_mfa_{id}_{secret}.
    token_hash TEXT NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS mfa_login_challenges_user_id_idx
    ON mfa_login_challenges (user_id);
CREATE INDEX IF NOT EXISTS mfa_login_challenges_expires_at_idx
    ON mfa_login_challenges (expires_at);
