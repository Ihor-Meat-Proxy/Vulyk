# Result attempts, identity keys, and attachment kinds (#316)

Durable model for in-run retries, timings, and typed attachments. Later ingest
(#317/#318), flaky scoring (#319), and report UI (#321+) read this data.

## Identity key

Each `test_results` row stores `identity_key`:

1. Case key, else `automation_id`, else `external_key`, else full title, else the
   result UUID.
2. Plus a SHA-256 of parameters sorted by `name` then `value` as `name:value`
   joined with `|`, when any non-excluded parameters exist (`identity#digest`).

Parameters flagged `excluded` do not change the key. A parameter whose value
changes every run (for example a timestamp) **breaks history** continuity for
that variant — keep such parameters excluded or out of the identity.

`labels` (JSONB object) and `links` (JSONB array) sit on the result for suite /
behaviour hierarchy and issue links. `flaky_marker` records an ingest-declared
flake (for example CTRF `flaky`).

## Statuses

Attempt / report statuses (PascalCase): `Passed`, `Failed`, `Broken`, `Skipped`,
`Unknown`.

| Status | Meaning |
| --- | --- |
| Failed | Assertion / expectation failure (likely product defect) |
| Broken | Any other error, including setup/fixture (likely test or infra) |
| Skipped | Not executed / pending |
| Unknown | Unmapped source status |

Display sort order: Failed, Broken, Passed, Skipped, Unknown.

Existing rows keep `Failed` (old failures → failed). General
`normalize_result_status` still maps JUnit `error` → `Failed` for compatibility;
attempt-level `normalize_attempt_status` maps `error` → `Broken`. Format parsers
(#317) choose Broken explicitly for `<error>` / setup failures.

`run_items` vocabulary is unchanged; Broken on an attempt maps to Failed when
updating the run item current status.

## Attempts

Table `result_attempts` (child of `test_results`):

- `attempt_index` (0-based), `status`, `started_at`, `finished_at`, `duration_ms`
- `message`, `trace`, `host`, `thread`

The **final** attempt is the highest `attempt_index` (conventionally the one that
started last). Earlier attempts are retries. Only the final attempt counts in run
totals and trees.

Every new `test_results` insert gets a default attempt (index 0) via trigger.
Multi-attempt ingest replaces the list through `services::result_attempts`.

Upgrade backfill: each existing result becomes a single final attempt.

## Ingest (#317)

Parsers dual-write attempts (and nested steps when present):

| Format | Attempts | Steps / fixtures | Attachments |
| --- | --- | --- | --- |
| Playwright JSON | every `results[]` entry | nested `steps` tree | path refs in `raw.attachment_refs`; embed via Vulyk JSON / attachments API |
| JUnit | `rerun*` / `flaky*` → earlier attempts; `<error>` → Broken | — | `system-out` / `system-err` as `log` |
| pytest JSON | single attempt when setup/call/teardown present | setup / call / teardown | — |
| Vulyk JSON (`vulyk/results@v1`) | optional `attempts[]` | optional nested `steps` | optional `attachments[]` (base64) |
| CTRF (`ctrf` / `ctrf_json`) | `retryAttempts` + final | `steps[]` | path refs + optional base64 / `screenshot` |

Final result status is the last attempt. Empty `attempts` keeps the trigger default.
Re-ingest with the same `external_id`+status is idempotent (no duplicate attempts).

## Steps and fixtures

`result_attempt_steps`: nested tree (`parent_id`) with `kind` =
`step` | `setup` | `teardown`. Fixtures are named setup/teardown nodes with their
own child steps. Parameters and attachments hang off the owning step via
`attachments.owner_type` / `owner_id`.

## Attachments

Same `attachments` BYTEA store. New columns:

- `kind`: `screenshot` | `video` | `trace` | `log` | `other` (default `other`)
- `owner_type` / `owner_id`: optional `result` | `attempt` | `step` | `fixture`

`entity_type` remains `case` | `result` | `run`.

## Run metadata

On `test_runs`:

- `report_environment` JSONB — environment key/value pairs for the report
- `executor` JSONB — CI name, build name, build order, build URL

(Legacy `test_results.environment` / `environment_vars` TEXT columns are
untouched.)

## API

`GET …/reports/runs/{run_id}/cases/{case_id}` includes `attempts[]` with nested
`steps`. Attachment list/create accept and return `kind` (and optional owner
fields). Bulk / ingest payloads accept `attempts` and `attachments` on
`BulkResultItem`. OpenAPI schemas: `ResultAttempt`, `ResultAttemptDetail`,
`ResultAttemptStep`, `CreateResultAttempt`, `CreateResultAttemptStep`,
`IngestAttachment`, `ResultParameter`.
