-- Durable LLM attribution on AI-generated cases (issue #246).
-- Keeps `provider` as git-host provenance for the diff path.

ALTER TABLE case_generation_sources
    ADD COLUMN llm_provider TEXT NOT NULL DEFAULT '',
    ADD COLUMN llm_model TEXT NOT NULL DEFAULT '',
    ADD COLUMN llm_config_id UUID REFERENCES llm_configs (id) ON DELETE SET NULL;

CREATE INDEX case_generation_sources_llm_model_idx
    ON case_generation_sources (llm_model)
    WHERE llm_model <> '';

CREATE INDEX case_generation_sources_source_created_idx
    ON case_generation_sources (source, created_at DESC);
