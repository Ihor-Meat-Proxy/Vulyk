# vulyk CLI

Command-line client for the Vulyk API: manage cases and runs, ingest automated
results, and download exports.

```bash
cargo run -p vulyk-cli -- --help
```

## Global options / env

| Flag / env | Purpose |
|------------|---------|
| `--api-url` / `VULYK_API_URL` | API base (default `http://127.0.0.1:8080`) |
| `--token` / `VULYK_API_TOKEN` | Bearer token (personal, CI, or JWT) |
| `--json` | Compact JSON on stdout |

Project-scoped commands accept `--project` (UUID **or** key), or
`--project-id` / `--project-key` (`VULYK_PROJECT`, `VULYK_PROJECT_ID`,
`VULYK_PROJECT_KEY`).

## Commands

### `cases`

```bash
vulyk cases list --project DEMO
vulyk cases get DEMO-1 --project DEMO
vulyk cases create --project DEMO --title "Login works"
vulyk cases update <case-uuid> --project DEMO --status ready
vulyk cases delete <case-uuid> --project DEMO
vulyk cases search --project DEMO -q login
```

Create/update also accept `--body` / `--body-file` JSON matching the API
`CreateCase` / `UpdateCase` schemas.

### `runs`

```bash
vulyk runs list --project DEMO
vulyk runs get <run-uuid>
vulyk runs create --project DEMO --name "Nightly"
vulyk runs update <run-uuid> --status completed
vulyk runs delete <run-uuid>
```

### `ingest` / `report`

Upload JUnit XML or Vulyk / Playwright / pytest JSON into an existing run, or
create a run first. `--pipeline` uses project pipeline ingest (campaign /
iteration / suite).

```bash
vulyk ingest --file report.xml --create-run --project-key DEMO
vulyk ingest --file playwright.json --format playwright_json \
  --pipeline --project DEMO --provider github --pipeline-url "$CI_URL"
# Compat alias (run ingest only):
vulyk report --file report.xml --create-run --project-key DEMO
```

### `export`

Writes binary API payloads to `--out` (PDF, ZIP of PDFs, CSV/PDF reports, or CTRF JSON).

```bash
vulyk export case DEMO-1 --project DEMO --out case.pdf
vulyk export cases --project DEMO --case-ids "<uuid>,<uuid>" --out cases.zip
vulyk export report --project DEMO --report coverage --format csv --out coverage.csv
vulyk export report --project DEMO --report run --format ctrf --run-id <uuid> --out run.ctrf.json
```

## Docs

See [docs/guides/ingest-and-ci.md](../docs/guides/ingest-and-ci.md) for result
formats and CI helpers, and [docs/user/api.md](../docs/user/api.md) for tokens
and OpenAPI.
