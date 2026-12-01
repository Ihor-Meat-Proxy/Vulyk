-- Tracker adapters foundation (#247): polymorphic external_links + github_issues kind.
-- Existing defects.external_* remain; create/link dual-write into this table.

CREATE TABLE IF NOT EXISTS external_links (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id UUID NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    integration_id UUID REFERENCES integrations (id) ON DELETE SET NULL,
    entity_type TEXT NOT NULL,
    entity_id UUID NOT NULL,
    provider TEXT NOT NULL DEFAULT '',
    external_id TEXT,
    external_key TEXT,
    external_url TEXT NOT NULL DEFAULT '',
    title TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL DEFAULT 'open',
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT external_links_entity_type_check CHECK (
        entity_type IN ('defect', 'case', 'requirement', 'result')
    )
);

CREATE INDEX IF NOT EXISTS external_links_project_id_idx
    ON external_links (project_id);

CREATE INDEX IF NOT EXISTS external_links_entity_idx
    ON external_links (project_id, entity_type, entity_id);

CREATE INDEX IF NOT EXISTS external_links_integration_id_idx
    ON external_links (integration_id)
    WHERE integration_id IS NOT NULL;

CREATE UNIQUE INDEX IF NOT EXISTS external_links_project_integration_external_key_uidx
    ON external_links (project_id, integration_id, external_key)
    WHERE external_key IS NOT NULL AND integration_id IS NOT NULL;

-- Expand ALM kind check (preserve existing rows).
ALTER TABLE integrations DROP CONSTRAINT IF EXISTS integrations_kind_check;
ALTER TABLE integrations ADD CONSTRAINT integrations_kind_check CHECK (
    kind IN (
        'openproject',
        'jira_cloud',
        'jira_dc',
        'github_issues',
        'gitlab_issues',
        'linear',
        'azure_boards'
    )
);

-- Backfill defect links from existing rows (idempotent).
INSERT INTO external_links (
    project_id, integration_id, entity_type, entity_id, provider,
    external_id, external_key, external_url, title, status, metadata, created_at, updated_at
)
SELECT
    d.project_id,
    d.integration_id,
    'defect',
    d.id,
    COALESCE(i.kind, ''),
    d.external_key,
    d.external_key,
    d.external_url,
    d.title,
    d.status,
    COALESCE(d.metadata, '{}'::jsonb),
    d.created_at,
    d.updated_at
FROM defects d
LEFT JOIN integrations i ON i.id = d.integration_id
WHERE (d.external_key IS NOT NULL OR d.external_url <> '')
  AND NOT EXISTS (
      SELECT 1 FROM external_links el
      WHERE el.project_id = d.project_id
        AND el.entity_type = 'defect'
        AND el.entity_id = d.id
  );
