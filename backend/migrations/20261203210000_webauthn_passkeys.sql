-- Passkeys (WebAuthn / FIDO2) for passwordless sign-in (Part of #458).
-- Public keys and ceremony state only; private keys never leave the authenticator.
-- Passkeys sit alongside password and OIDC — deleting them cannot lock an admin out.

CREATE TABLE IF NOT EXISTS webauthn_credentials (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    -- Raw credential id (unique across the instance).
    credential_id BYTEA NOT NULL,
    -- Serialized webauthn-rs Passkey (COSE public key, sign count, BE/BS flags, …).
    passkey_json JSONB NOT NULL,
    name TEXT NOT NULL,
    transports TEXT[] NOT NULL DEFAULT '{}',
    backup_eligible BOOLEAN NOT NULL DEFAULT FALSE,
    backup_state BOOLEAN NOT NULL DEFAULT FALSE,
    sign_count BIGINT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_used_at TIMESTAMPTZ,
    CONSTRAINT webauthn_credentials_credential_id_key UNIQUE (credential_id),
    CONSTRAINT webauthn_credentials_name_not_blank CHECK (length(trim(name)) > 0)
);

CREATE INDEX IF NOT EXISTS webauthn_credentials_user_id_idx
    ON webauthn_credentials (user_id);

COMMENT ON TABLE webauthn_credentials IS 'WebAuthn passkeys per user (discoverable and non-discoverable)';
COMMENT ON COLUMN webauthn_credentials.passkey_json IS 'webauthn-rs Passkey JSON (public material + counter/flags)';
COMMENT ON COLUMN webauthn_credentials.backup_eligible IS 'BE flag: credential may be synced/backed up';
COMMENT ON COLUMN webauthn_credentials.backup_state IS 'BS flag: credential is currently backed up';
COMMENT ON COLUMN webauthn_credentials.sign_count IS 'Authenticator counter; synced passkeys often stay 0';

CREATE TABLE IF NOT EXISTS webauthn_challenges (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    -- Set for registration and identified authentication; null for discoverable begin.
    user_id UUID REFERENCES users (id) ON DELETE CASCADE,
    -- register | authenticate | discoverable
    purpose TEXT NOT NULL,
    -- Serialized PasskeyRegistration / PasskeyAuthentication / DiscoverableAuthentication.
    state_json JSONB NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT webauthn_challenges_purpose_check
        CHECK (purpose IN ('register', 'authenticate', 'discoverable'))
);

CREATE INDEX IF NOT EXISTS webauthn_challenges_user_id_idx
    ON webauthn_challenges (user_id);
CREATE INDEX IF NOT EXISTS webauthn_challenges_expires_at_idx
    ON webauthn_challenges (expires_at);

COMMENT ON TABLE webauthn_challenges IS 'Short-lived WebAuthn ceremony state (server-side only; never put in cookies)';
