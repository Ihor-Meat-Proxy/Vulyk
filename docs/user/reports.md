# Reports (run report, flakes, categories)

Open **Reports** at `/reports`. You need **view reports** to read; **export reports**
to download CSV / PDF / CTRF.

Vulyk does **not** depend on any external report product at runtime. Categories
are **rule-based** (ordered matchers), not machine learning.

## Project overview

The Reports home shows KPIs for the selected project: recent runs, pass rate,
coverage shortcuts, and a **flaky** list. Use the lookback control to change how
many recent runs feed flaky detection (default 20).

## Run report

Deep link: `/reports/runs/{runId}`.

| Area | What you see |
|------|----------------|
| Header | Run name, status, source (manual / automated / CI), branch / commit / pipeline when present |
| Results table | Cases with status, duration, comparison to the previous run (`newly_failing`, `fixed`, `flaky`, …) |
| Filters / groups | Status, folder / suite, priority, assignee, free text; group by folder or status |
| Expand a row | Steps, comments, **attempts** (retries), attachments |
| Timeline | Attempt bars across the run (#322) |
| History | Prior results for the same **identity** (case + parameters) |
| Categories | Failure buckets for this run (and clusters when available) |

Export from the run: CSV / PDF of results, or **CTRF JSON**
(`format=ctrf&report=run&run_id=…`). See [CI/CD](cicd.md#ctrf-common-test-report-format).

## Failed vs Broken

| Status | Meaning |
|--------|---------|
| **Failed** | Assertion / expectation failure |
| **Broken** | Setup / infrastructure / unexpected error (CTRF often sends `failed` + `rawStatus: "broken"` or `error`) |
| **Skipped** | Not executed; ignored for flaky transitions |
| **Passed** | Final attempt succeeded |

Retries: the **final** attempt’s status is the result status. Earlier attempts are
stored separately and shown in the expand / timeline views. In CTRF they map to
`retries` / `retryAttempts`.

## Identity key (history continuity)

Flaky history and the History tab key rows by `(case, identity_key)`.

- Base identity = case key, automation id, or external / title fallback.
- When a result has **parameters** (browser, locale, …), a digest is appended so
  each parameter variant keeps its **own** history.
- Changing a parameter value every run (for example a timestamp) **breaks**
  continuity — that identity looks “new” each time. Mark volatile parameters as
  excluded when your reporter supports it.

## Flaky list

An identity is listed when any reason applies:

| Reason | Meaning |
|--------|---------|
| `cross_run` | Both a pass and a fail/broken final in the lookback |
| `in_run_retry` | ≥2 attempts with different statuses (fail→pass in one run) |
| `ingest_marker` | Reporter set `flaky` / `flaky_marker` |
| `history_rule` | Newest significant status is fail/broken and a recent pass sits above an older fail |

Always-pass, always-fail, and always-broken **without** retries or markers are
not flaky. Skipped / unknown finals are ignored for transitions.

Scores:

- **flake_score** — `min(passes, fail_like) / runs_seen` (retry-only flakes get a
  synthetic failure so they still rank).
- **instability_score** — 0.0 stable / 1.0 unstable from significant status
  changes after a long identical streak (see developer note below).

The UI history strip shows up to **20** lookback results; **lifetime_*** counts
are project-wide for that identity. `flake_rate` is the share of lookback runs
that contain at least one flaky identity.

## Failure categories

Categories group failures for a run (or lookback) using **ordered rules**
(message / status / suite matchers). Defaults include buckets such as **Test
defects** (broken / setup errors). Admins can edit rules under project reports
settings; first match wins.

Clusters group similar failure messages across cases when present on the
categories panel.

## CTRF ingest → report path

1. Produce a CTRF file from your runner (or export one from Vulyk).
2. Upload with `format=ctrf` (see [CI/CD](cicd.md#ctrf-common-test-report-format)).
3. Open **Reports →** the new run (or `/reports/runs/{id}`).
4. Expand retries, check History / Timeline, and review Flaky + Categories.

Engineering-only: checked-in deliberate flake fixtures under
`backend/tests/fixtures/flake/` prove detection. They are **not** part of the
default Playwright CI gate (opt-in `RUN_DELIBERATE_FLAKE=1`).

## Further reading

- Formats and export: [Ingest & CI](../guides/ingest-and-ci.md)
- Operator CI flow: [CI integration](../guides/ci-integration.md)
- Scoring details: [Flaky scoring](../dev/flaky-scoring.md)
- Attempts model: [Result attempts](../dev/result-attempts.md)
- Category rules: [Failure categories](../dev/failure-categories.md)
