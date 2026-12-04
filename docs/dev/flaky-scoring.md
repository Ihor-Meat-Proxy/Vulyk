# Flaky scoring (#319)

`GET /api/v1/projects/{id}/reports/flaky` (and the dashboard flaky block) lists
identities that look intermittent inside a lookback window of recent runs
(`lookback_runs`, default 20, clamp 2–100).

## Identity

Rows are keyed by `(case_id, identity_key)`. `identity_key` comes from #316
(case key / automation id / title, plus a parameter digest when parameters
exist). Parameter variants therefore get separate flaky rows and histories.

## When is an identity flaky?

Any of:

| Reason | Meaning |
| --- | --- |
| `cross_run` | At least one Passed **and** one Failed/Broken final status in the lookback |
| `in_run_retry` | A result had ≥2 attempts whose statuses differ (fail→pass retry) |
| `ingest_marker` | A result has `flaky_marker` (for example CTRF `flaky`) |
| `history_rule` | Newest significant status is Failed/Broken **and** within the previous 5 significant runs there is a Passed more recent than a Failed |

Always-pass, always-fail, and always-broken without retries / markers are **not**
flaky. Skipped / Unknown finals are ignored for transitions and the history rule.

## Scores

### `flake_score` (legacy, still sorted on)

```
min(passes, failures_or_broken) / runs_seen
```

If the identity is flaky **only** because of in-run retries (all finals Passed),
`failures_or_broken` is treated as `max(retry_runs, 1)` so the case still ranks
above zero. This preserves the old cross-run formula while making retry flakes
visible.

### `instability_score`

Over significant statuses (Passed / Failed / Broken), newest first:

1. Find the last streak of ≥5 identical statuses (oldest→newest).
2. Count status changes **after** that streak.
3. 0–1 changes → `0.0` (stable); 2+ → `1.0` (unstable).
4. Exception: a lone fail-then-recover `Passed→Failed→Passed` is stable (`0.0`).

## History strip

`history` is newest-first, capped at 20 lookback results. Each entry includes
`retries_count`, `retries_status_change`, `flaky_marker`, and a `transition`
(`new` / `new_failed` / `new_broken` / `fixed`) versus the previous significant
status (Skipped/Unknown ignored).

`lifetime_*` counts are project-wide for that identity (not limited to the
lookback strip). UI success rate = `lifetime_passed / lifetime_total`.

## `flake_rate`

On the report: share of lookback runs that contain at least one flaky identity
(0–1). Not ML — just a run coverage ratio.
