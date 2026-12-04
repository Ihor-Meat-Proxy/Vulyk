-- #316: durable in-run attempts, typed attachments, identity key, run metadata.
-- Existing results backfill as a single final attempt so upgrades keep reports working.
-- No new .env keys. Postgres 15+ (Compose/CI use 16).

-- ── Attachment kinds (keep BYTEA store; do not invent a second store) ───────
ALTER TABLE attachments
    ADD COLUMN IF NOT EXISTS kind TEXT NOT NULL DEFAULT 'other',
    ADD COLUMN IF NOT EXISTS owner_type TEXT,
    ADD COLUMN IF NOT EXISTS owner_id UUID;

ALTER TABLE attachments DROP CONSTRAINT IF EXISTS attachments_kind_check;
ALTER TABLE attachments
    ADD CONSTRAINT attachments_kind_check CHECK (
        kind IN ('screenshot', 'video', 'trace', 'log', 'other')
    );

ALTER TABLE attachments DROP CONSTRAINT IF EXISTS attachments_owner_type_check;
ALTER TABLE attachments
    ADD CONSTRAINT attachments_owner_type_check CHECK (
        owner_type IS NULL
        OR owner_type IN ('result', 'attempt', 'step', 'fixture')
    );

CREATE INDEX IF NOT EXISTS attachments_owner_idx
    ON attachments (owner_type, owner_id)
    WHERE owner_type IS NOT NULL AND owner_id IS NOT NULL;

-- ── Result identity / labels / links (report behaviour details) ────────────
ALTER TABLE test_results
    ADD COLUMN IF NOT EXISTS identity_key TEXT,
    ADD COLUMN IF NOT EXISTS parameters JSONB NOT NULL DEFAULT '[]'::jsonb,
    ADD COLUMN IF NOT EXISTS labels JSONB NOT NULL DEFAULT '{}'::jsonb,
    ADD COLUMN IF NOT EXISTS links JSONB NOT NULL DEFAULT '[]'::jsonb,
    ADD COLUMN IF NOT EXISTS flaky_marker BOOLEAN NOT NULL DEFAULT false;

-- Identity key: case key → automation_id → external_key → title → result id.
-- test_results is append-only (test_results_no_update); disable for backfill only.
ALTER TABLE test_results DISABLE TRIGGER test_results_no_update;

UPDATE test_results tr
SET identity_key = COALESCE(
    NULLIF(btrim(tc.key), ''),
    NULLIF(btrim(tc.automation_id), ''),
    NULLIF(btrim(tc.external_key), ''),
    NULLIF(btrim(tc.title), ''),
    tr.id::text
)
FROM test_cases tc
WHERE tr.case_id = tc.id
  AND (tr.identity_key IS NULL OR btrim(tr.identity_key) = '');

UPDATE test_results
SET identity_key = id::text
WHERE identity_key IS NULL OR btrim(identity_key) = '';

ALTER TABLE test_results
    ALTER COLUMN identity_key SET DEFAULT '',
    ALTER COLUMN identity_key SET NOT NULL;

ALTER TABLE test_results ENABLE TRIGGER test_results_no_update;

-- Fill identity_key on insert when callers omit it (legacy ingest paths).
CREATE OR REPLACE FUNCTION test_results_identity_key_default() RETURNS trigger AS $$
DECLARE
    derived TEXT;
BEGIN
    IF NEW.identity_key IS NULL OR btrim(NEW.identity_key) = '' THEN
        IF NEW.case_id IS NOT NULL THEN
            SELECT COALESCE(
                NULLIF(btrim(tc.key), ''),
                NULLIF(btrim(tc.automation_id), ''),
                NULLIF(btrim(tc.external_key), ''),
                NULLIF(btrim(tc.title), '')
            )
            INTO derived
            FROM test_cases tc
            WHERE tc.id = NEW.case_id;
            NEW.identity_key := derived;
        END IF;
        IF NEW.identity_key IS NULL OR btrim(NEW.identity_key) = '' THEN
            NEW.identity_key := COALESCE(NEW.id::text, gen_random_uuid()::text);
        END IF;
    END IF;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS test_results_identity_key_bi ON test_results;
CREATE TRIGGER test_results_identity_key_bi
    BEFORE INSERT ON test_results
    FOR EACH ROW EXECUTE FUNCTION test_results_identity_key_default();

CREATE INDEX IF NOT EXISTS test_results_identity_key_idx
    ON test_results (run_id, identity_key);

CREATE INDEX IF NOT EXISTS test_results_case_identity_idx
    ON test_results (case_id, identity_key)
    WHERE case_id IS NOT NULL;

-- Allow Broken / Unknown on result rows (attempt-level report statuses).
-- Existing Failed rows stay Failed (old failures → failed).
ALTER TABLE test_results DROP CONSTRAINT IF EXISTS test_results_status_check;
ALTER TABLE test_results
    ADD CONSTRAINT test_results_status_check CHECK (
        status IN (
            'Untested', 'Ready', 'Running', 'Passed', 'Failed', 'Broken',
            'Blocked', 'Skipped', 'Retest', 'Untestable', 'Unknown'
        )
    );

ALTER TABLE result_steps DROP CONSTRAINT IF EXISTS result_steps_status_check;
ALTER TABLE result_steps
    ADD CONSTRAINT result_steps_status_check CHECK (
        status IN (
            'Untested', 'Ready', 'Running', 'Passed', 'Failed', 'Broken',
            'Blocked', 'Skipped', 'Untestable', 'Unknown'
        )
    );

-- ── Attempts (child of test_results; final attempt = highest attempt_index) ─
CREATE TABLE IF NOT EXISTS result_attempts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    result_id UUID NOT NULL REFERENCES test_results (id) ON DELETE CASCADE,
    attempt_index INT NOT NULL,
    status TEXT NOT NULL,
    started_at TIMESTAMPTZ,
    finished_at TIMESTAMPTZ,
    duration_ms INT,
    message TEXT NOT NULL DEFAULT '',
    trace TEXT NOT NULL DEFAULT '',
    host TEXT,
    thread TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT result_attempts_index_nonneg CHECK (attempt_index >= 0),
    CONSTRAINT result_attempts_status_check CHECK (
        status IN (
            'Passed', 'Failed', 'Broken', 'Skipped', 'Unknown',
            'Untested', 'Ready', 'Running', 'Blocked', 'Retest', 'Untestable'
        )
    ),
    UNIQUE (result_id, attempt_index)
);

CREATE INDEX IF NOT EXISTS result_attempts_result_id_idx
    ON result_attempts (result_id, attempt_index);

-- Backfill: each existing result becomes a single final attempt (index 0).
INSERT INTO result_attempts (
    result_id, attempt_index, status, started_at, finished_at, duration_ms, message, trace
)
SELECT
    tr.id,
    0,
    tr.status,
    tr.executed_at,
    tr.executed_at,
    COALESCE(tr.duration_ms, tr.elapsed_ms),
    tr.message,
    COALESCE(tr.raw->>'trace', tr.raw->>'stack', '')
FROM test_results tr
WHERE NOT EXISTS (
    SELECT 1 FROM result_attempts ra WHERE ra.result_id = tr.id
);

-- Dual-write: every new result gets a default attempt so legacy insert paths
-- stay valid. Multi-attempt ingest (#317) replaces via result_attempts service.
CREATE OR REPLACE FUNCTION test_results_default_attempt() RETURNS trigger AS $$
BEGIN
    INSERT INTO result_attempts (
        result_id, attempt_index, status, started_at, finished_at, duration_ms, message
    )
    VALUES (
        NEW.id,
        0,
        NEW.status,
        NEW.executed_at,
        NEW.executed_at,
        COALESCE(NEW.duration_ms, NEW.elapsed_ms),
        NEW.message
    )
    ON CONFLICT (result_id, attempt_index) DO NOTHING;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS test_results_default_attempt_ai ON test_results;
CREATE TRIGGER test_results_default_attempt_ai
    AFTER INSERT ON test_results
    FOR EACH ROW EXECUTE FUNCTION test_results_default_attempt();

-- ── Per-attempt step / fixture tree ────────────────────────────────────────
CREATE TABLE IF NOT EXISTS result_attempt_steps (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    attempt_id UUID NOT NULL REFERENCES result_attempts (id) ON DELETE CASCADE,
    parent_id UUID REFERENCES result_attempt_steps (id) ON DELETE CASCADE,
    position INT NOT NULL DEFAULT 0,
    name TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL DEFAULT 'Unknown',
    started_at TIMESTAMPTZ,
    finished_at TIMESTAMPTZ,
    duration_ms INT,
    message TEXT NOT NULL DEFAULT '',
    trace TEXT NOT NULL DEFAULT '',
    parameters JSONB NOT NULL DEFAULT '[]'::jsonb,
    -- step | setup | teardown (fixtures are named setup/teardown nodes)
    kind TEXT NOT NULL DEFAULT 'step',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT result_attempt_steps_kind_check CHECK (
        kind IN ('step', 'setup', 'teardown')
    ),
    CONSTRAINT result_attempt_steps_status_check CHECK (
        status IN (
            'Passed', 'Failed', 'Broken', 'Skipped', 'Unknown',
            'Untested', 'Ready', 'Running', 'Blocked', 'Untestable'
        )
    )
);

CREATE INDEX IF NOT EXISTS result_attempt_steps_attempt_id_idx
    ON result_attempt_steps (attempt_id, position);
CREATE INDEX IF NOT EXISTS result_attempt_steps_parent_id_idx
    ON result_attempt_steps (parent_id)
    WHERE parent_id IS NOT NULL;

-- ── Run metadata: environment + executor ───────────────────────────────────
ALTER TABLE test_runs
    ADD COLUMN IF NOT EXISTS report_environment JSONB NOT NULL DEFAULT '{}'::jsonb,
    ADD COLUMN IF NOT EXISTS executor JSONB NOT NULL DEFAULT '{}'::jsonb;
