# Vulyk API

Interactive OpenAPI docs are served by the API process (self-hosted Scalar —
no CDN; works offline / air-gapped):

| Environment | URL |
|-------------|-----|
| Local / Compose | http://localhost:8080/api/docs |
| Behind the UI proxy | http://localhost:5173/api/docs (dev) or same-origin `/api/docs` |
| OpenAPI JSON | http://localhost:8080/api/openapi.json |

The machine-readable OpenAPI document is generated via **utoipa** (`ApiDoc` in
`backend/src/openapi.rs`) and exposed at **`GET /api/openapi.json`**. A committed
copy lives at [`docs/api/openapi.json`](./api/openapi.json) for drift CI
(`./scripts/generate-openapi.sh`, `./scripts/check-openapi-drift.sh` — fails on
diff, and on `oasdiff` breaking changes unless `VERSION` is bumped). Generated
TypeScript / Python / Java clients are generated from that document on demand
(`./scripts/generate-clients.sh`, CI smoke via `./scripts/check-clients-generate.sh`;
see [`clients/README.md`](../clients/README.md) — generated trees are gitignored).
The docs UI loads a vendored
`@scalar/api-reference` bundle from `/api/docs/assets/scalar.js` under a
path-scoped CSP (`script-src 'self'`, `connect-src 'self'`,
`withDefaultFonts: false` — no `fonts.scalar.com`).

### Using Scalar (search, Try it, Auth)

- **Search** — sidebar search box, or Ctrl/⌘+K.
- **Test Request (Try it)** — runs against the **same-origin** server (`/` in
  OpenAPI `servers`). No Scalar proxy / CDN; requests stay on this host.
- **Auth**
  1. Open **Auth** and select `bearer_auth`. Paste a JWT from
     `POST /api/v1/auth/login` (`token`) or a personal API token
     (Settings → Tokens). Scalar sends `Authorization: Bearer …`.
  2. **Session cookie** — if you are already signed in on this origin, the
     browser sends HttpOnly `vulyk_session` with Test Request automatically
     (nothing to paste). Prefer Bearer when calling from curl / another host.

## Conventions

- Base path: `/api/v1`
- Auth: session cookie (`vulyk_session`) or `Authorization: Bearer <jwt|api_token>`
- Errors: `{ "error": { "code": "...", "message": "..." } }` (English messages; UI shows them in any locale without crashing — seed content may be localized via bilingual fields)
- Locales: instance `default_locale` and `PATCH /api/v1/auth/me` `locale` accept `en` / `uk` / `fr` / `es` / `de`
- Health: `GET /health`, `GET /ready`

## Major surfaces

| Area | Paths |
|------|-------|
| Auth | `/api/v1/auth/*` |
| Projects / folders (suites) / cases | `/api/v1/projects…` — project `key` is optional on create (derived from name like `case_key_prefix`); projects expose `case_key_prefix` + `next_case_number`; case create omits `key` (auto `PREFIX-N`); suites list returns recursive `case_count` + `direct_case_count`; cases list accepts `suite_id`, `direct_only`, `unfiled_only`, server-side `sort`/`order`/`cf_ids`, and returns enriched list rows; suite delete accepts `on_nonempty`; `GET /api/v1/cases/by-key/{key}` resolves a case by human-readable key (case-insensitive; `410 case_deleted` when the key is retired) |
| Case list column prefs | `GET/PUT/DELETE /api/v1/projects/{id}/preferences/case-list-columns` — per-user layout (order/visibility + optional sort); Title cannot be hidden |
| Automation repos | `/api/v1/automation-repos` (+ project links); legacy `/api/v1/projects/{id}/automation-repo` — [automation-repo.md](automation-repo.md) |
| CI reporting | `/api/v1/projects/{id}/ci/runs` (open / results / ingest / close), project CI tokens — [guides/ci-integration.md](guides/ci-integration.md) |
| CI configs / webhooks | `/api/v1/projects/{id}/ci-configs`; `POST …/ci-configs/{id}/test` (Jenkins crumb/whoAmI/job); `POST …/dispatch` (GitHub / GitLab / Jenkins); `/api/v1/webhooks/github|gitlab[/{config_id}]` — webhook secret **required** (fail-closed); responses redact secrets (`has_webhook_secret` / `has_token`) |
| LLM generate | `config_id` optional; generate-cases accepts context selection (`case_ids` / repo paths / `document_ids` / `token_budget`); `…/llm/context-preview` + `…/llm/context-presets`; generate-code returns `context_files` from the automation repo index; `…/llm/review-queue` (+ `/bulk`) and `…/cases/{id}/similar` for AI draft triage (#246) |
| Project documents | `/api/v1/projects/{id}/documents` — text/markdown MVP for LLM context (not attachments) |
| Plans / runs / results | `/api/v1/projects/{id}/plans`, `/runs` — run path params accept **UUID, `display_id` (`PREFIX-R-n`), or URL `slug`**; responses include `display_id`, `slug`, `seq_number` |
| Cycles (campaigns / iterations / runs; API `/executions/…`) | `/api/v1/projects/{id}/executions/tree`, `/campaigns`, `/iterations`, `/suites-runs` — campaign/iteration path params accept **UUID or `display_id`** (`PREFIX-C-n` / `PREFIX-IT-n`); see [guides/executions.md](guides/executions.md) |
| Ingest | `POST /api/v1/projects/{id}/ingest` (pipeline), `POST /api/v1/runs/{id}/ingest` (`junit` / `vulyk_json` / `playwright_json` / `pytest_json` / `cucumber_json` / `ctrf`; `{id}` = UUID\|display_id\|slug), `…/results:bulk` |
| Reports | `/api/v1/projects/{id}/reports/*` |
| Requirements / ALM | `/requirements`, `/integrations`, `/defects` |
| Importers | `/api/v1/importers`, `/imports` |
| LLM | `/api/v1/projects/{id}/llm/*` (incl. `chat`, `chat/confirm`) |
| Chat tools | `GET /api/v1/llm/chat-tools` |
| Requirement folders | `/api/v1/projects/{id}/requirement-folders` (list/create) and `…/requirement-folders/{folder_id}` (get/update/delete); list returns recursive `requirement_count` + `direct_requirement_count`; delete accepts `on_nonempty=move_to_parent` (default) or `delete_requirements` |
| Option lists | `/api/v1/admin/option-lists` (system admin) |
| Custom fields | `/api/v1/admin/custom-fields` (+ project field APIs for values / available-to-add) |
| Config export / import | `POST /api/v1/admin/config/export`, `/import/preview`, `/import` — also `vulyk-api config export|import` |
| Content backups | `/api/v1/admin/backups/*` — destinations, policies, run, history, download, restore |
| Updates / rollback | `/api/v1/admin/updates*` — check GitHub Releases, trigger Compose updater, list version backups |
| Tokens | `/api/v1/tokens` |
| Admin sample data | `GET/DELETE /api/v1/admin/sample-data`, `POST /api/v1/admin/sample-data/reseed` (system admin) — list / remove / re-seed `is_sample` projects |

## Reports endpoints

Permission: `view_reports` for reads; `export_reports` for export.

- `GET …/reports/dashboard` — project dashboard
- `GET …/reports/runs/{run_id}/summary` — run summary counts
- `GET …/reports/runs/{run_id}` — run report header (source kind, env, branch/commit, pipeline, KPIs)
- `GET …/reports/runs/{run_id}/results` — paginated case results (`status`, `folder`, `suite_id`, `priority`, `assignee`, `q`, `sort`, `limit`, `offset`); includes previous status + `newly_failing` / `fixed` / `flaky` comparison
- `GET …/reports/runs/{run_id}/cases/{case_id}` — expandable steps + comment history for one case in the run
- `GET …/reports/runs/{run_id}/groups` — group by `folder` or `status` with counts and pass %
- `GET …/reports/trends` — pass/fail trends (`granularity=run|day`)
- `GET …/reports/coverage` — requirement coverage summary
- `GET …/reports/coverage/detail` — covered / uncovered requirements with linked cases and latest status
- `GET …/reports/flaky` — flaky case detection
- `GET …/reports/export?format=csv|pdf|ctrf&report=dashboard|coverage|trends|flaky|run|run_results` — file export (`run_results` respects the same filters as `/results`; row cap `PAGE_MAX_LIMIT` = 500). `format=ctrf` requires `report=run` and `run_id` (CTRF JSON of that run; attempts → `retryAttempts`, Broken → `failed` + `rawStatus`)
- `GET /api/v1/projects/{id}/runs/{run_id}/results` and `GET /api/v1/runs/{id}/results` — paginated result history (`limit`/`offset`, max 500; response `Page<TestResult>`)
- `GET /api/v1/projects/{id}/runs/{run_id}/items` — paginated run items (`limit`/`offset`, max 500; response `Page<RunItemView>`)

UI routes: `/reports`, `/reports/runs/{runId}` (deep-linkable; query `status` pre-filters), `/reports/coverage`.

## Case PDF export

Requires `export_reports`. Labels follow `locale` query (or `Accept-Language`): `en`, `uk`, `fr`, `es`, `de`. PDFs embed DejaVu fonts (Unicode / Cyrillic). `results` defaults to **5** (max 50) and mixes manual + automated `test_results` newest first.

- `GET /api/v1/projects/{project_id}/cases/{id_or_key}/export.pdf?results=5&locale=uk` — single case by UUID or key
- `GET /api/v1/cases/{id_or_key}/export.pdf?results=5` — same, resolves project from the case
- `POST /api/v1/projects/{project_id}/cases/export` — body `{ "case_ids": ["…"], "results": 5, "locale": "en" }`; one id → PDF, multiple → ZIP of PDFs. **`case_ids` max 100** (400 if exceeded) to bound memory

Further reading: [README.md](README.md) (index), [architecture.md](dev/architecture.md), [auth-and-rbac.md](auth-and-rbac.md), [guides/ci-integration.md](guides/ci-integration.md), [guides/ingest-and-ci.md](guides/ingest-and-ci.md), [user-guide.md](user-guide.md), [admin-guide.md](admin-guide.md).
