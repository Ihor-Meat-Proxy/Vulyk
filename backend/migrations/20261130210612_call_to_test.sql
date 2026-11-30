-- Call-to-test (#236): a step may reference another case in the same project.
-- Expansion happens at execute time (not at case save), with depth/cycle checks
-- in application code. Deferred NO ACTION mirrors shared_step_id so project
-- cascade delete is not blocked by FK check order.
ALTER TABLE test_steps
  ADD COLUMN called_case_id UUID NULL REFERENCES test_cases (id)
    ON DELETE NO ACTION DEFERRABLE INITIALLY DEFERRED;

CREATE INDEX test_steps_called_case_id_idx ON test_steps (called_case_id);

-- A step is either a normal/shared expansion row or a call-to-test placeholder,
-- never both FKs at once.
ALTER TABLE test_steps
  ADD CONSTRAINT test_steps_shared_or_called_chk
  CHECK (shared_step_id IS NULL OR called_case_id IS NULL);
