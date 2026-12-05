# Import

Bring cases into a Vulyk project from other test tools or a generic CSV / Gherkin file. Open **Import** at `/import`. You need the **import cases** permission (project Admin or Test Architect).

## Supported importers

| Id | Name | Formats | Notes |
|----|------|---------|-------|
| `csv` | Generic CSV | csv | Column mapping |
| `gherkin` | Gherkin / Cucumber feature | feature, gherkin | One `.feature` file → scenarios |
| `xray` | Jira Xray | csv, json | Prefer CSV export; JSON is API-shaped paste |
| `zephyr` | Zephyr Scale / Squad | csv, json | Prefer CSV export; JSON is API-shaped paste |
| `squash` | Squash TM | xls, xlsx | Real multi-sheet workbook |
| `testlink` | TestLink | xml | Nested suites → folders; HTML → Markdown |
| `testrail` | TestRail | csv, xml, json, api | Prefer CSV export; JSON/API is paste |
| `qase` | Qase | csv, json | Prefer CSV export; JSON is API-shaped paste |
| `qtest` | qTest | csv, json | Prefer CSV export; JSON is API-shaped paste |
| `kiwi` | Kiwi TCMS | json, csv, xlsx | Prefer JSON-RPC / `TestCase.filter` (or dumpdata); UI CSV/XLSX is titles-only |

The Import page loads this registry from the API (`GET /api/v1/importers`) and shows only adapters your server exposes. Each descriptor includes `accepted_extensions` and `max_bytes` (32 MiB soft ceiling, shared with large CI ingest bodies).

**File exports:** Squash XLS/XLSX (HTML→Markdown, nested `TC_PATH` folders), TestLink XML (nested `<testsuite>`), TestRail / Xray / Zephyr / Qase / qTest CSV (folder paths + multiline steps), Generic CSV, Gherkin `.feature`, and Kiwi JSON (filter array / JSON-RPC envelope / assembled bundle / `dumpdata`) with UI CSV/XLSX as a no-steps fallback. Fixtures under `backend/tests/fixtures/importers/` are synthetic only.

### Kiwi TCMS JSON (recommended)

Kiwi has no official case export. Pull cases via the API (JSON-RPC) with [`tcms-api`](https://tcms-api.readthedocs.io/), then import the saved JSON:

```python
# pip install tcms-api
from tcms_api import TCMS

rpc = TCMS().exec
cases = rpc.TestCase.filter({})  # or filter by product/plan
# Optional: enrich with Tag.filter({"case": id}) / Component.filter({"cases": id})
# and TestPlan.filter / TestPlan.tree for folder paths.
import json
json.dump(cases, open("kiwi-cases.json", "w"), indent=2)
```

Also accepted: a raw `{"jsonrpc","result",…}` envelope, an assembled `{ "test_cases": [...], "test_plans": [...] }` bundle, or `manage.py dumpdata testcases testplans …` (only `testcases.testcase` rows become cases; tags/components/plans are joined). UI search CSV/XLSX imports metadata only and warns that steps are missing.

## How import works

1. Choose the **importer** and **format** (format can be omitted on multipart upload when the filename or file bytes identify it).
2. On the Import page, **drop or choose a file**, or paste UTF-8 text for CSV/XML/JSON. Binary workbooks (XLS/XLSX) must use the file picker — they are not UTF-8 text. Scripts / CLI can still POST multipart (`file`) or JSON `content`.
3. Review the **field mapping** (`title`, `key`, `description`, `precondition`, `priority`, `status`, `suite`, `steps`). Defaults come from the importer; edit them to match your export columns or keys.
4. Call **Preview** (`POST …/imports:preview`). The API parses and maps without writing. Review the preview list (first rows), total count, and any warnings.
5. When the mapping looks correct, run the real import (`POST …/imports`). Vulyk creates folders/suites, cases, and steps as needed.

Limits: uploads over **32 MiB**, pathological ZIP/XLSX archives, more than **20 000** cases, or cells longer than **32 767** characters are rejected (413 / 400). Wrong `Content-Type` or extension/content mismatches return **415**.

Imported case **keys** are allocated from the project counter (`PREFIX-N`). Original vendor IDs are stored as `external_key` when provided.

## Field mapping tips

- Map the source title column/key to `title` (required for useful cases).
- Map suite/folder paths to `suite` so the folder tree mirrors the source tool.
- Map step structures when the format includes them; otherwise add steps after import.
- Custom fields defined in Vulyk can be targeted when the importer/UI mapping exposes them — align names carefully before the final import.

## Dry-run vs commit

| Action | Effect |
|--------|--------|
| Preview / `dry_run: true` | Parse + map only; no database writes |
| Import / `dry_run: false` | Persist suites, cases, and steps |

Always preview large exports first. Fix mapping warnings before committing.

## After import

- Find cases under **Cases** by folder or search.
- Link requirements and set tags/custom fields as needed.
- For automation, put Vulyk keys into your tests (title, annotation, or JUnit `test_key`) before CI ingest — see [CI/CD](cicd.md).

## Config export / import (not case import)

**Admin → Export / import** is a different feature: versioned JSON/YAML **configuration** bundles (fields, lists, settings; secrets redacted), optionally with case/requirement/run data. That path is for operators moving instance config, not day-to-day case migration from other tools. See [Admin](admin.md).
