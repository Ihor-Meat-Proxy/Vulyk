-- Configurations / matrix runs (#238).
-- Postgres 15+ required for UNIQUE … NULLS NOT DISTINCT (Compose/CI use postgres:16).
--
-- Library: configuration_groups → configurations → configuration_variables.
-- Run-scoped matrix cells live in run_configurations (+ members). The run_items
-- column named configuration_id points at run_configurations (the matrix cell),
-- NOT at the library configurations table.

CREATE TABLE configuration_groups (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id UUID NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    position INT NOT NULL DEFAULT 0,
    UNIQUE (project_id, name)
);
CREATE INDEX configuration_groups_project_id_idx ON configuration_groups (project_id);

CREATE TABLE configurations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    group_id UUID NOT NULL REFERENCES configuration_groups (id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    position INT NOT NULL DEFAULT 0,
    UNIQUE (group_id, name)
);
CREATE INDEX configurations_group_id_idx ON configurations (group_id);

CREATE TABLE configuration_variables (
    configuration_id UUID NOT NULL REFERENCES configurations (id) ON DELETE CASCADE,
    key TEXT NOT NULL,
    value TEXT NOT NULL DEFAULT '',
    PRIMARY KEY (configuration_id, key)
);

-- One row per cartesian-product combo selected at create-run.
CREATE TABLE run_configurations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    run_id UUID NOT NULL REFERENCES test_runs (id) ON DELETE CASCADE,
    label TEXT NOT NULL,
    values JSONB NOT NULL DEFAULT '{}'::jsonb
);
CREATE INDEX run_configurations_run_id_idx ON run_configurations (run_id);

CREATE TABLE run_configuration_members (
    run_configuration_id UUID NOT NULL REFERENCES run_configurations (id) ON DELETE CASCADE,
    -- RESTRICT: deleting a library configuration that is still referenced by a
    -- historical matrix cell returns 409 from the API rather than cascading.
    configuration_id UUID NOT NULL REFERENCES configurations (id) ON DELETE RESTRICT,
    PRIMARY KEY (run_configuration_id, configuration_id)
);
CREATE INDEX run_configuration_members_configuration_id_idx
    ON run_configuration_members (configuration_id);

-- Matrix cell FK on run_items (name configuration_id → run_configurations).
ALTER TABLE run_items
    ADD COLUMN IF NOT EXISTS configuration_id UUID
        REFERENCES run_configurations (id) ON DELETE RESTRICT;
CREATE INDEX IF NOT EXISTS run_items_configuration_id_idx ON run_items (configuration_id);

-- BREAKING uniqueness: extend (#237) key with optional matrix cell.
-- NULL configuration_id remains valid when CreateRun omits configuration_ids
-- (NULLS NOT DISTINCT).
ALTER TABLE run_items
    DROP CONSTRAINT IF EXISTS run_items_run_id_case_id_dataset_row_id_key;
ALTER TABLE run_items
    ADD CONSTRAINT run_items_run_id_case_id_dataset_row_id_configuration_id_key
    UNIQUE NULLS NOT DISTINCT (run_id, case_id, dataset_row_id, configuration_id);

-- Snapshot of matrix cell + variable values at execute time.
-- Keep legacy test_results.environment / environment_vars / dataset TEXT untouched.
ALTER TABLE test_results
    ADD COLUMN IF NOT EXISTS configuration_id UUID
        REFERENCES run_configurations (id) ON DELETE RESTRICT,
    ADD COLUMN IF NOT EXISTS configuration_values JSONB;
CREATE INDEX IF NOT EXISTS test_results_configuration_id_idx
    ON test_results (configuration_id)
    WHERE configuration_id IS NOT NULL;
