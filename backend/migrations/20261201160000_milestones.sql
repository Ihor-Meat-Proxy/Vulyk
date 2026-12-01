-- Project milestones / releases (#241).
-- Link plans, runs, and campaigns; deleting a milestone nulls FKs.

CREATE TABLE milestones (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id UUID NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    kind TEXT NOT NULL DEFAULT 'milestone'
        CHECK (kind IN ('milestone', 'release')),
    status TEXT NOT NULL DEFAULT 'open'
        CHECK (status IN ('open', 'closed')),
    start_date DATE,
    end_date DATE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (project_id, name)
);
CREATE INDEX milestones_project_id_idx ON milestones (project_id);
CREATE INDEX milestones_project_status_idx ON milestones (project_id, status);

ALTER TABLE test_plans
    ADD COLUMN IF NOT EXISTS milestone_id UUID REFERENCES milestones (id) ON DELETE SET NULL;
CREATE INDEX IF NOT EXISTS test_plans_milestone_id_idx ON test_plans (milestone_id);

ALTER TABLE test_runs
    ADD COLUMN IF NOT EXISTS milestone_id UUID REFERENCES milestones (id) ON DELETE SET NULL;
CREATE INDEX IF NOT EXISTS test_runs_milestone_id_idx ON test_runs (milestone_id);

ALTER TABLE campaigns
    ADD COLUMN IF NOT EXISTS milestone_id UUID REFERENCES milestones (id) ON DELETE SET NULL;
CREATE INDEX IF NOT EXISTS campaigns_milestone_id_idx ON campaigns (milestone_id);
