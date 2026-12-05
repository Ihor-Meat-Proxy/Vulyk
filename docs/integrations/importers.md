# Case importers (W7)

Pluggable `Importer` trait (`backend/src/importers`) with a static registry.

| Id | Name | Formats | Notes |
|----|------|---------|-------|
| `csv` | Generic CSV | csv | Column mapping |
| `gherkin` | Gherkin / Cucumber feature | feature, gherkin | Single `.feature` file |
| `xray` | Jira Xray | csv, json | Prefer CSV; JSON is API-shaped paste |
| `zephyr` | Zephyr Scale / Squad | csv, json | Prefer CSV; JSON is API-shaped paste |
| `squash` | Squash TM | xls, xlsx | Real multi-sheet workbook |
| `testlink` | TestLink | xml | Nested suites; HTML → Markdown |
| `testrail` | TestRail | csv, xml, json, api | Prefer CSV export |
| `qase` | Qase | csv, json | Prefer CSV; JSON is API-shaped paste |
| `qtest` | qTest | csv, json | Prefer CSV; JSON is API-shaped paste |
| `kiwi` | Kiwi TCMS | json, csv, xlsx | Prefer `TestCase.filter` / JSON-RPC / dumpdata; UI CSV/XLSX is no-steps |

`GET /api/v1/importers` also returns `accepted_extensions`, `max_bytes` (32 MiB), `multi_file`, and optional `sample_url`. Preview/import accept **JSON** (paste / CLI) or **`multipart/form-data`** (`file` plus `importer_id`). Fixtures under `backend/tests/fixtures/importers/` are synthetic only.

## Field mapping

Clients send a `field_mapping` object (`title`, `key`, `description`, `precondition`, `priority`, `status`, `suite`, `steps`) mapping source columns/keys to Vulyk fields. Defaults are importer-specific (`default_mapping_for`).

## Dry-run preview

1. `GET /api/v1/importers` — list adapters  
2. `POST /api/v1/projects/{id}/imports:preview` — parse + map, no writes  
3. `POST /api/v1/projects/{id}/imports` with `dry_run: true` — same as preview  
4. `POST /api/v1/projects/{id}/imports` with `dry_run: false` — persist suites/cases/steps  

UI: **Import** page (`/import`) — choose importer, paste text or upload a file (multipart), edit mapping, preview, then import.

## Fixtures

Parser tests load files under `backend/tests/fixtures/importers/` (no live vendor APIs).
