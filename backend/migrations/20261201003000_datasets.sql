-- Parameters and datasets / data-driven tests (#237).
-- Postgres 15+ required for UNIQUE … NULLS NOT DISTINCT (Compose/CI use postgres:16).
-- Uniqueness on run_items is (run_id, case_id, dataset_row_id). Issue #238
-- (configurations) may extend this uniqueness further; no configuration_id
-- column in this migration.

CREATE TABLE datasets (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id UUID NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (project_id, name)
);
CREATE INDEX datasets_project_id_idx ON datasets (project_id);

CREATE TABLE dataset_parameters (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    dataset_id UUID NOT NULL REFERENCES datasets (id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    position INT NOT NULL,
    UNIQUE (dataset_id, name),
    UNIQUE (dataset_id, position)
);
CREATE INDEX dataset_parameters_dataset_id_idx ON dataset_parameters (dataset_id);

CREATE TABLE dataset_rows (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    dataset_id UUID NOT NULL REFERENCES datasets (id) ON DELETE CASCADE,
    position INT NOT NULL,
    label TEXT,
    UNIQUE (dataset_id, position)
);
CREATE INDEX dataset_rows_dataset_id_idx ON dataset_rows (dataset_id);

CREATE TABLE dataset_row_values (
    row_id UUID NOT NULL REFERENCES dataset_rows (id) ON DELETE CASCADE,
    parameter_id UUID NOT NULL REFERENCES dataset_parameters (id) ON DELETE CASCADE,
    value TEXT NOT NULL DEFAULT '',
    PRIMARY KEY (row_id, parameter_id)
);
CREATE INDEX dataset_row_values_parameter_id_idx ON dataset_row_values (parameter_id);

-- One dataset binding per case for v1.
CREATE TABLE case_datasets (
    case_id UUID PRIMARY KEY REFERENCES test_cases (id) ON DELETE CASCADE,
    dataset_id UUID NOT NULL REFERENCES datasets (id) ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED
);
CREATE INDEX case_datasets_dataset_id_idx ON case_datasets (dataset_id);

-- Optional plan-level dataset override (falls back to case_datasets).
ALTER TABLE test_plan_cases
    ADD COLUMN IF NOT EXISTS dataset_id UUID REFERENCES datasets (id) ON DELETE SET NULL;
CREATE INDEX IF NOT EXISTS test_plan_cases_dataset_id_idx ON test_plan_cases (dataset_id);

-- RESTRICT (not SET NULL): nulling multiple row FKs for the same case would
-- collide with UNIQUE NULLS NOT DISTINCT (run_id, case_id, dataset_row_id).
ALTER TABLE run_items
    ADD COLUMN IF NOT EXISTS dataset_row_id UUID REFERENCES dataset_rows (id) ON DELETE RESTRICT;
CREATE INDEX IF NOT EXISTS run_items_dataset_row_id_idx ON run_items (dataset_row_id);

-- BREAKING: one run_item per (run, case, dataset row); NULL dataset_row_id
-- remains valid for cases without a dataset (NULLS NOT DISTINCT).
ALTER TABLE run_items DROP CONSTRAINT IF EXISTS run_items_run_id_case_id_key;
ALTER TABLE run_items
    ADD CONSTRAINT run_items_run_id_case_id_dataset_row_id_key
    UNIQUE NULLS NOT DISTINCT (run_id, case_id, dataset_row_id);

-- Snapshot of which dataset row was used; keep legacy CI `dataset` TEXT column.
ALTER TABLE test_results
    ADD COLUMN IF NOT EXISTS dataset_row_id UUID REFERENCES dataset_rows (id) ON DELETE RESTRICT,
    ADD COLUMN IF NOT EXISTS dataset_values JSONB;
CREATE INDEX IF NOT EXISTS test_results_dataset_row_id_idx
    ON test_results (dataset_row_id)
    WHERE dataset_row_id IS NOT NULL;
