-- #320: project category rules + per-run category count cache for reports.
ALTER TABLE projects
    ADD COLUMN IF NOT EXISTS category_rules JSONB NOT NULL DEFAULT '[]'::jsonb;

ALTER TABLE test_runs
    ADD COLUMN IF NOT EXISTS category_counts JSONB NOT NULL DEFAULT '{}'::jsonb;

COMMENT ON COLUMN projects.category_rules IS
    'Ordered failure-category rules (JSON array). Empty array means use built-in defaults.';
COMMENT ON COLUMN test_runs.category_counts IS
    'Cached per-category status counts from the last categories report for this run.';
