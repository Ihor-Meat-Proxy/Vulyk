-- #525: per-result failure category overrides (bulk classify by error signature).
-- Keeps test_results append-only; overrides win over rule-based classification.
CREATE TABLE IF NOT EXISTS result_category_overrides (
    result_id UUID PRIMARY KEY REFERENCES test_results (id) ON DELETE CASCADE,
    category TEXT NOT NULL,
    set_by UUID REFERENCES users (id) ON DELETE SET NULL,
    set_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT result_category_overrides_category_nonempty CHECK (length(trim(category)) > 0)
);

CREATE INDEX IF NOT EXISTS idx_result_category_overrides_set_at
    ON result_category_overrides (set_at DESC);

COMMENT ON TABLE result_category_overrides IS
    'Manual failure-category overrides for triage; wins over projects.category_rules.';
