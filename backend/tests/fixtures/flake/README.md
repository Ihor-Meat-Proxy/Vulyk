# Deliberate flake fixtures (#325)

Deterministic CTRF reports for proving flaky detection. **Not** for the default
Playwright gate — see `e2e` project `deliberate-flake` and
`backend/tests/deliberate_flake_fixture.rs`.

Each test sets `extra.case_key` (and `testId`) so `ci_unmatched_policy=create_all`
can draft cases and link results. Keys are stable across run1/run2.

| Identity | Run 1 | Run 2 | Expected |
| --- | --- | --- | --- |
| always pass | Passed | Passed | not flaky |
| always fail | Failed | Failed | not flaky |
| flip cross-run | Passed | Failed | flaky (`cross_run`) |
| retry flake | fail→pass retry | Passed | flaky (`in_run_retry` / marker) |
| broken setup | Broken | Broken | not flaky; category Test defects |
| skipped | Skipped | Skipped | ignored by transitions |
| param chrome | Passed | Failed | separate identity history |
| param firefox | Failed | Passed | separate identity history |
| one-shot fail | _(absent)_ | Failed | not flaky (`new`) |
