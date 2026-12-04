-- #429: shared login attempt counter so multi-replica installs share one limit.
CREATE TABLE IF NOT EXISTS login_throttle (
    key TEXT PRIMARY KEY,
    failures INTEGER NOT NULL DEFAULT 0 CHECK (failures >= 0),
    window_started TIMESTAMPTZ,
    locked_until TIMESTAMPTZ,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS login_throttle_locked_until_idx
    ON login_throttle (locked_until)
    WHERE locked_until IS NOT NULL;
