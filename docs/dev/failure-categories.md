# Failure categories and clustering (#320)

Deterministic, rule-based classification of result failures — not ML.

## Rules

Each rule has:

| Field (JSON) | Meaning |
| --- | --- |
| `name` | Category label |
| `matchedStatuses` | Empty = any status; otherwise canonical PascalCase |
| `messageRegex` / `traceRegex` | Optional; match the **whole** message/trace subject with DOTALL after ANSI strip |
| `flaky` | `true` / `false` / omit (= any) against `flaky_marker` |
| `description` | Optional |

Rules run in order; **first match wins**. When nothing matches:

- `Failed` → **Product defects**
- `Broken` → **Test defects**
- Passed / other → no category (unless a rule matched)

Empty `projects.category_rules` uses the built-in set (Timeout, Assertion, Infrastructure, Skipped/known). `PUT …/reports/category-rules` with `{"rules":[]}` restores built-ins.

## Clustering

`normalize_error_signature` strips ANSI, then replaces UUIDs, ISO timestamps, line numbers, and hex literals so two “same bug” traces with different ids land in one cluster.

## API

- `GET …/reports/categories` — category → distinct message → recent results (+ top 10)
- `GET …/reports/clusters` — clusters by signature
- `GET` / `PUT …/reports/category-rules` — export / import rules (`ViewReports` / `UpdateProject`)
- `GET …/reports/runs/{run_id}/groups?group_by=error_signature` — same normalisation as clusters, with expandable `members` on each group (#525)
- `POST …/reports/runs/{run_id}/classify-by-signature` — apply a per-result category override to every result in the run whose normalised message matches (`ExecuteRuns`; #525). Overrides live in `result_category_overrides` and win over rules.

When `run_id` is set on categories, per-category counts are written to `test_runs.category_counts` for later trends.
