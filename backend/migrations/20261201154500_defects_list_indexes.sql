-- Defects page filters / uniqueness (#242). Additive on existing W6/W7 defects table.

CREATE INDEX IF NOT EXISTS defects_project_status_idx
    ON defects (project_id, status);

CREATE INDEX IF NOT EXISTS defects_case_id_idx
    ON defects (case_id)
    WHERE case_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS defects_integration_id_idx
    ON defects (integration_id)
    WHERE integration_id IS NOT NULL;

CREATE UNIQUE INDEX IF NOT EXISTS defects_project_integration_external_key_uidx
    ON defects (project_id, integration_id, external_key)
    WHERE external_key IS NOT NULL AND integration_id IS NOT NULL;
