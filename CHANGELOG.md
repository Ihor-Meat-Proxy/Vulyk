# Changelog

All notable changes to Vulyk are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- **API clients are generated in CI, not committed** — remove tracked
  `clients/{typescript,python,java}` trees; keep generator config/pin/README.
  Fast gate **API clients drift** now runs `./scripts/check-clients-generate.sh`
  (generate + smoke) and uploads a `vulyk-api-clients` artifact (Part of #239).

### Added

- **SAML 2.0 SP + SSO admin config** — SP-initiated login (`/api/v1/auth/sso/saml/start`),
  ACS HTTP-POST, SP metadata XML; Admin → SSO Configure for OIDC/SAML IdP fields
  (entity IDs, ACS/metadata URLs, PEM cert, attribute map, group→role JSON,
  optional `jit_project_id` membership upsert). Guide: `docs/guides/sso.md` (Closes #250).

- **TOTP MFA (optional + enforce-per-role)** — password accounts enroll TOTP
  (`/api/v1/auth/mfa/totp/*`), recovery codes (including
  `POST /api/v1/auth/mfa/totp/recovery/regenerate`), login via `202` +
  `POST /api/v1/auth/mfa/verify`. Secrets encrypted with `VULYK_SECRETS_KEY`.
  Migration `20261201091400_user_mfa_totp.sql`. Admins set `mfa_required_roles`
  (system admin + project roles) under Admin → Settings; gated users must enroll
  before using the app (API/CI tokens exempt). Settings enroll/disable/regenerate +
  login challenge UI; in-app help `docs/user/mfa.md` (Part of #250).

- **Production VPS TLS overlay (Caddy)** — optional `docker-compose.caddy.yml` +
  `deploy/caddy/Caddyfile` (Let's Encrypt), `VULYK_CADDY` / `VULYK_DOMAIN` /
  `VULYK_ACME_EMAIL` env sync, and `install.sh` prod/upgrade detection so the
  front proxy is not dropped. Runbook: off-box `rsync` of `./backups/` and
  `/health` probes (`docs/guides/production-hosting.md`) (Part of #249).

- **Public marketing website** — static `website/` (brand hero + CTAs) and
  GitHub Pages workflow; linked from the production hosting guide (Part of #249).

- **Slack / Teams outbound webhook Settings UI** — format picker (generic / Slack /
  Teams), chat-format hint (no signing secret), list shows format; Playwright
  coverage (Closes #248).

- **Slack / Teams outbound webhook formats** — `outbound_webhook_endpoints.format`
  (`generic`|`slack`|`teams`); Slack Incoming Webhook + Teams MessageCard
  renderers (no HMAC for chat formats); events `run.failed` and `defect.created`.
  Migration `20261201080300_outbound_webhook_formats.sql` (Part of #248).

- **Tracker adapters (GitLab / Linear / Azure Boards)** — ALM adapters for
  `gitlab_issues`, `linear`, and `azure_boards` (fixture + live create), Admin
  Integrations kind picker options, and integration docs (Part of #247).

- **Tracker adapters foundation (GitHub Issues)** — polymorphic `external_links`
  table (defect/case/requirement/result), `github_issues` ALM adapter (Issues
  REST + `fixture_defect`), reserved DB kinds for GitLab/Linear/Azure Boards,
  and defect create/link dual-write into `external_links`. Migration
  `20261201171500_external_links_github_issues.sql` (Part of #247).

- **BDD UI** — Runs upload format picker (JUnit / Cucumber JSON), Case Detail
  Gherkin keyword helpers, and Playwright coverage for upload + Gherkin importer
  (Closes #243).

- **Cucumber JSON ingest + Gherkin importer** — `cucumber_json` format on run/project
  ingest (CLI/`vulyk-upload.sh` auto-detect), scenario→result mapping with `@KEY`
  tags, and `gherkin` importer for `.feature` → cases (Part of #243).

- **Defects page + create-from-failure** — nav/route for Defects library
  (list/filters, link existing, close/reopen), shared file-defect dialog, and
  Run execution “File defect” CTA on failed/blocked/error results (Closes #242).

- **Defects API (page-ready)** — enriched `DefectView` list/get with filters
  (`status`, `case_id`, `result_id`, `integration_id`, `q`),
  `POST …/defects:link` for existing remote issues, local `PUT` status/title
  update, and hardened create-from-failure (`result_id` must belong to the
  project; auto-fills `case_id` + steps from the result message). Dedicated
  `defects` OpenAPI tag. Migration `20261201154500_defects_list_indexes.sql`
  (Part of #242).

- **Milestones / releases (API + UI)** — project-scoped `milestones` with `kind`
  (`milestone`|`release`) and `status` (`open`|`closed`). CRUD under
  `/api/v1/projects/{id}/milestones`, plus
  `GET …/milestones/{id}/report` (linked plan/campaign/run counts and item
  status aggregates). Optional `milestone_id` on plan/run/campaign create and
  update (`null` clears). Deleting a milestone nulls FKs. Migration
  `20261201160000_milestones.sql`. **Milestones** nav page with report panel;
  optional milestone pickers on run/plan create and campaign create (Closes #241).

- **AI review queue (API)** — draft cases with generation provenance are listed
  via `GET …/llm/review-queue` (optional `source` / `model` filters + pagination).
  `GET …/cases/{id}/similar` returns FTS/trgm neighbors with field diffs and a
  duplicate warning. `POST …/llm/review-queue/bulk` accepts (`status=ready`,
  optional title/steps patch) or rejects (**deletes** drafts). `case_generation_sources`
  gains durable `llm_provider` / `llm_model` / `llm_config_id` (git `provider`
  stays host-only). Requirements + chat confirm writers now insert provenance
  rows (`source=requirements|chat`); diff path adds LLM fields. Migration
  `20261201143000_case_generation_llm_attribution.sql` (Part of #246).

- **LLM context selection (API)** — assemble requirements, existing cases,
  automation-repo files, and uploaded text/markdown project documents with a
  token-budget preview (`POST .../llm/context-preview`). `GenerateCasesRequest`
  accepts `case_ids`, `repo_id` + path filters / `file_paths`, `document_ids`,
  and `token_budget`. Project-scoped context presets CRUD under
  `.../llm/context-presets`. MVP `project_documents` table + upload/list/get/delete
  under `/api/v1/projects/{id}/documents` (plain text / markdown only; no PDF).
  Migration `20261201120000_llm_context_presets_and_documents.sql` (Part of #245).

- **Audit log API and Admin UI** — system-admin `GET /api/v1/admin/audit-events`
  with filters (`action`, `actor_user_id`, `resource_type`, `resource_id`,
  `since`/`until` or `from`/`to`) and limit/offset pagination. Shared
  `services::audit::record_audit` writer; indexes on actor and
  `(resource_type, resource_id)`. Instrumented high-value admin/security
  mutations: `instance.rollback`, `instance.update.apply`, user
  create/update/delete, token create/revoke, invite create/revoke, SSO
  provider update, backup destination/policy CRUD + run/restore, instance
  settings update, config import, sample-data delete/reseed. **Admin → Audit**
  filterable table with expandable details JSON (Closes #244). Broader
  project-domain CRUD instrumentation remains optional follow-up.

- **Expanded `vulyk` CLI** — `cases` (list/get/create/update/delete/search),
  `runs` (list/get/create/update/delete), `ingest` (run + optional `--pipeline`
  project ingest; `report` kept as compat alias), and `export`
  (case PDF / bulk cases / report CSV|PDF). Shared `--api-url` /
  `--token` / `--json` globals and `--project` id-or-key resolution (Part of
  #239).

- **Generated API clients** — committed TypeScript (`@vulyk/client`), Python
  (`vulyk_client`), and Java (`io.github.vulyk:vulyk-client`) SDKs under
  `clients/`, regenerated from `docs/api/openapi.json` via OpenAPI Generator
  `v7.28.0` (`./scripts/generate-clients.sh`) with CI drift check
  (`./scripts/check-clients-drift.sh`). AGPL-3.0 scaffolding only — not
  published to npm/PyPI/Maven in this change (Closes #239).

- **Configurations / matrix runs (API)** — project-scoped configuration groups
  and configurations (with variables) under
  `/api/v1/projects/{project_id}/configuration-groups`. `CreateRun` accepts
  `configuration_ids`; selected configs are grouped and expanded as a cartesian
  product into `run_configurations` (matrix cells). Run items gain optional
  `configuration_id` (FK to the matrix cell); execute snapshots
  `configuration_id` + `configuration_values`. Step interpolation applies config
  values first, then dataset params override same keys. List results accepts
  `?configuration_id=` filter; `GET .../runs/{run_id}/configurations` lists
  matrix cells for report filters. Migration `20261201020000_configurations.sql`
  (Part of #238).

- **Datasets / data-driven tests (API)** — project-scoped datasets with
  parameters and rows under `/api/v1/projects/{project_id}/datasets`; bind via
  `PUT`/`DELETE` `.../cases/{case_id}/dataset`. Creating a run expands
  dataset-bound cases into one `run_item` per row; execute persists
  `dataset_row_id` + `dataset_values` snapshot and interpolates `{{param}}` in
  steps after call-to-test expansion. Plan cases may override `dataset_id`.
  Migration `20261201003000_datasets.sql` (Part of #237).

- **Invite management** — system-admin `GET`/`POST`/`DELETE`
  `/api/v1/admin/invites` to create (email, optional role + expiry; token shown
  once), list pending/accepted, and revoke. Admin **Invites** tab with copy
  token/link; login supports invite registration (`?invite=`). Closes #240.
- **Requirement folder tree** — `PUT`/`DELETE` (and `GET` by id) for
  `/api/v1/projects/{project_id}/requirement-folders/{folder_id}` with
  same-project validation, cycle-safe moves, and `on_nonempty=move_to_parent`
  (default) or `delete_requirements`; list returns recursive counts. Requirements
  page sidebar tree to filter, create/rename/delete folders, and create into the
  selected folder (Part of #240).
- **Clone case** — `POST /api/v1/projects/{project_id}/cases/{case_id}/clone`
  copies title (with `(copy)` suffix), description, preconditions, priority,
  status, steps (shared-step / call-to-test placeholders), tags, and safe
  custom fields into a new key; case-detail **Clone** button navigates to the
  result (Part of #240).
- **Tag management UI** — project Tags page (`/tags`) to list, create, rename,
  recolour, and delete tags (`create_edit_cases`); API client
  `getTag` / `updateTag` / `deleteTag` (Part of #240).
- **Call-to-test API** — case steps accept `called_case_id` (same project;
  mutually exclusive with `shared_step_id`). Stores one placeholder at save;
  expands callee steps at execute time (run item, empty result steps, run
  report fallback) with max depth 5 and cycle detection. Self-call and
  cross-project refs rejected; deleting a case still called by another returns
  409. Migration `20261130210612_call_to_test.sql` (Part of #236).
- **Call-to-test UI** — case-detail insert picker (excludes current case),
  single placeholder row with badge + key/title (not expanded lines), draft
  round-trip for `called_case_id`, coexists with shared-step insert
  (Closes #236).
- **Shared steps library API** — project-scoped reusable step blocks under
  `/api/v1/projects/{project_id}/shared-steps` (CRUD with `usage_count`).
  Case steps accept `shared_step_id`, which expands the block's lines into the
  case (each expanded step keeps `shared_step_id`). Deleting a shared step that
  any case still uses returns 409. Migration `20261123181000_shared_steps.sql`
  (Part of #235).
- **Shared steps UI** — library page (CRUD, usage count, 409 when in use),
  case-detail insert picker with linked read-only blocks / unlink / remove
  block, and draft-step round-trip that preserves `shared_step_id` (Part of
  #235).
- **Supply-chain hardening (#294)** — Dependabot cooldown + security fast path,
  locked installs / npm `min-release-age` override, Dependabot dep scan + review
  gate, **keyless cosign + SBOM** on Release GHCR images with opt-in
  `install.sh --verify-images`, contributor **Dev Container**, and
  [`docs/dev/supply-chain.md`](docs/dev/supply-chain.md) (#295–#299).

### Changed

- **`run_items` uniqueness (configurations)** — uniqueness is now
  `(run_id, case_id, dataset_row_id, configuration_id)` with
  `NULLS NOT DISTINCT` so dataset × configuration matrices expand cleanly;
  empty `configuration_ids` keeps `configuration_id` NULL (Part of #238; see
  upgrade guide).
- **`run_items` uniqueness (datasets)** — uniqueness is now
  `(run_id, case_id, dataset_row_id)` with `NULLS NOT DISTINCT` so data-driven
  cases expand to multiple run items; existing NULL-row items keep working
  (Part of #237; see upgrade guide).
- **Supply-chain review gate on all PRs** — required check
  `Supply-chain review gate` always reports (not Dependabot-only); new
  Cargo/npm packages or install scripts need owner `supply-chain-reviewed`
  (agents must not add the label). **Dependabot cargo deny + audit** always
  reports too: full scan when Cargo lock/manifest/`deny.toml` change, else
  fast pass (Part of #254).
- **sqlx 0.9** — bump from 0.8; wrap audited dynamic SQL (`format!` with fixed
  column lists / QueryBuilder strings) in `sqlx::AssertSqlSafe`, and pass the
  migrator table name into `ensure_migrations_table` /
  `list_applied_migrations` (Part of #234).
- **quick-xml 0.42** — JUnit ingest uses string local names / attribute
  keys-values (0.42 API); all junit unit tests green (Part of #234).
- **rand 0.10** — replace `thread_rng` / `RngCore` with `rand::rng()` + `Rng`
  (`jsonwebtoken` still pulls rand 0.8 transitively) (Part of #234).
- **ESLint 10 stack** — `eslint` / `@eslint/js` 10, `eslint-plugin-react-hooks`
  7, `typescript-eslint` 8.73; pin `settings.react.version` (eslint-plugin-react
  7.37 “detect” breaks on ESLint 10); keep classic hooks rules only until React
  Compiler rules are ratcheted (Part of #234).

### Fixed / decided

- **#234 majors** — sqlx / quick-xml / rand / ESLint migrated; **TypeScript 7
  skipped** (typescript-eslint peer `<6.1.0`); Dependabot ignores `typescript`
  majors under `/frontend` until peers allow. Cookie 0.18.3 / url 2.5.9 for
  RUSTSEC-2026-0594 / 0592.
- **RUSTSEC-2026-0620** — ignore `curve25519-dalek` 4.1.3 (via
  `ed25519-dalek` / `jsonwebtoken` 11); advisory is AVX-512-backend only and
  Vulyk builds on stable, so that backend is unused. Review by 2027-05-01
  when jwt/ed25519-dalek can take dalek ≥5.1 (Part of #254).

## [0.6.0] - 2026-11-17

Minor release: MCP parity, CI/platform expansion (Bitbucket, examples,
multi-repo), automation identity and ingest policy, scoped tokens, RFC 9457
errors, outbound webhooks, and AI case generation from PR/branch diffs since
0.5.1.

### Added

- **Stable `automation_id` on test cases** — ingest / reporter matching key
  independent of display case keys (#281 / #227).
- **CI auto-create policy** for unmatched results — project setting to create
  cases or reject (#282 / #228).
- **Project- and permission-scoped API tokens** — narrower tokens with
  project/permission claims (#283 / #229).
- **RFC 9457 problem+json** error format and OpenAPI Spectral quality gate
  (#284 / #230).
- **Outbound signed webhooks** with delivery log for case/run/result events
  (#285 / #231).
- **Bitbucket Pipelines + generic CI provider** support (#286 / #232).
- **Selenide/Maven and pytest guides** plus runnable example repos on every CI
  (#287 / #233).
- **Multi-repo per project** — several automation source repos, default repo,
  provider widen (GitHub/GitLab/Bitbucket/Forgejo/Gitea/generic), Run-in-CI /
  ingest / Generate pickers (#290 / #255).
- **AI test generation from a PR or branch diff** — list pulls, token-budget
  preview, include/exclude, provenance in `case_generation_sources`
  (#291 / #256).
- **MCP server API parity** — P0/P1 tools and OpenAPI coverage docs
  (#278–#280 / #277).

### Changed

- **Native CI provider follow-ups** from the 0.5.1 retest — dispatch status
  polling, Forgejo run URL resolution, Woodpecker attach, upload script ASCII
  (#289 / #288).
- Env-upgrade CI default previous tag prefers `v0.5.1` when present.
- Version bump 0.5.1 → 0.6.0 across `VERSION`, Cargo workspace, frontend, and
  Helm `appVersion`.

## [0.5.1] - 2026-11-17

Patch release: CI provider expansion (Forgejo/Gitea/Woodpecker), admin opt-in
for private/HTTP CI URLs (J10), Jenkins POSIX/report fixes (J11), migration CI
gates, and faster required PR quality checks since 0.5.0.

### Added

- **Forgejo / Gitea CI providers** — first-class `forgejo` / `gitea` sources with
  `/api/v1` workflow_dispatch, GitHub-compatible webhooks, run slugs/badges, and
  `VULYK_FORGEJO_PUBLIC_BASE_URL` / `VULYK_GITEA_PUBLIC_BASE_URL` pipeline URL
  rewrites for internal Docker hosts (#273 / #263).
- **Woodpecker CI provider** — server URL + Bearer token + `owner/name` repo,
  Test connection, Dispatch with `VULYK_RUN_ID` variables and status follow,
  example `.woodpecker.yml` with POSIX sh / `$${VAR}` escaping (#274 / #264).
- **Private / HTTP CI URLs (J10)** — Admin opt-in for `http://` and private/LAN
  CI hosts with optional allowlist; CI-scoped egress separate from the lab-only
  private-egress hatch (#270 / #261).
- **Injectable DNS stub for CI URL fixtures** — offline/NXDOMAIN-safe tests keep
  reserved `*.example.com` names without live DNS (#271 / Part of #261).
- **Migration integrity CI** — unique versions, immutability vs main/release,
  Squawk lint, upgrade-from-release smoke (#260 / #259).
- **Fast CI quality gates** — required PR hygiene (i18n, test-id catalog,
  OpenAPI drift, bundle budget, axe smoke) for safer auto-merges (#266–#269 /
  #265).

### Changed

- **Jenkins / upload (J11)** — POSIX-safe Jenkinsfiles, `ci_branch` / `ci_commit`
  on runs, `--start-run` / `--print-run-id`, pytest marker-skip keys via
  `ci/pytest_vulyk.py` (#272 / #262).
- Env-upgrade CI default previous tag prefers `v0.5.0` when present.
- Version bump 0.5.0 → 0.5.1 across `VERSION`, Cargo workspace, frontend, and
  Helm `appVersion`.

### Fixed

- Prettier formatting for Woodpecker CI UI surfaces (#275 / Part of #264).

## [0.5.0] - 2026-11-16

Minor release: Jenkins CI integration (J1–J9 + native provider), human-readable
never-reused run/iteration/campaign IDs, in-app dialogs replacing browser
popups, and docs/README cleanup since 0.4.0.

### Added

- **Native Jenkins CI provider (J4)** — configure base URL, job path, username,
  API token, crumb handling, and **Test connection**; **Dispatch** triggers
  `buildWithParameters` with `VULYK_RUN_ID` (run slug) / `VULYK_PROJECT_ID`,
  follows the queue to the build URL on the run; sample Playwright and Selenide
  Jenkinsfiles under `ci/` (#257 / #222).
- **Readable never-reused IDs** — per-project monotonic display IDs
  (`{PREFIX}-C-{n}`, `{PREFIX}-IT-{n}`, `{PREFIX}-R-{n}`) and run URL slugs
  (`{PREFIX}-R-{source}-{n}-{timestamp}`); UUID PKs retained; UUID URLs redirect
  to the canonical slug; API accepts display id, slug, or UUID; Bitbucket
  recognised as a CI source; backfill migration from 0.4.0 (#214 / #223).
- **In-app dialogs** — bee-themed `Dialog` / `ConfirmDialog` / `PromptDialog` /
  campaign and folder-delete modals replace `window.prompt` / `confirm` /
  `alert`; dirty-case `useBlocker`; ESLint `no-alert` / `no-restricted-globals`;
  FileDropZone drag-and-drop (#215 / #224).
- Offline **Doc links** CI job (`lychee`) and `SECURITY.md`; contributor docs
  under `docs/dev/` (#216 / #225).

### Changed

- **vulyk-upload.sh (J1–J3)** — export run id on open, close with project key,
  stream large payloads (#208 / #217).
- Surface **`pipeline_url`** on run reports and executions UI (J5) (#209 / #218).
- Deep-linked run routes **switch the active project** (J6) (#210 / #219).
- Docs/README cleanup: remove dated audit/review reports; reorganise
  contributor vs user docs (#216 / #225).
- Env-upgrade CI default previous tag prefers `v0.4.0` when present.
- Version bump 0.4.0 → 0.5.0 across `VERSION`, Cargo workspace, frontend, and
  Helm `appVersion`.

### Fixed

- Flexible case-key matching (underscore/compact) + JUnit skipped count
  (J7/J8) (#211 / #220).
- Race-safe pipeline ingest find-or-create for campaign/iteration (J9)
  (#213 / #221).

## [0.4.0] - 2026-11-16

Minor release: in-app user documentation, stability and i18n fixes since 0.3.1,
and guide links from key workflow cards into `/docs`.

### Added

- **In-app Docs** — Markdown under `docs/user/` rendered at `/docs` (sidebar TOC,
  search, deep links, offline/self-hosted, bee theme). Gear menu **Docs** item
  (`docs-menu-link`) next to **API docs** (`api-docs-menu-link`); menu portaled
  so sticky table headers no longer clip it (#202, #203).
- **Docs e2e** — open Docs from the menu, navigate TOC, open API docs; assert
  OpenAPI covers public CI endpoints used in examples (`@VUE-235`, `@VUE-236`)
  (#205).
- **Detailed guide links** — shared `DocsLink` on Runs, CI, Import, Generate,
  Chat, and Executions pointing at the matching `/docs` section (#206).
- Playwright video recording opt-in via `PW_VIDEO` / `--video` (#199).

### Changed

- Remove competitor product names from UI copy and descriptive docs (keep
  importer format names); `runs.startHelp` no longer mentions TestRail (#206).
- Frontend Docker build context is the repo root so `docs/user` can ship in the
  web image (#202).
- Env-upgrade CI default previous tag prefers `v0.3.0` when present.
- Version bump 0.3.1 → 0.4.0 across `VERSION`, Cargo workspace, frontend, and
  Helm `appVersion`.

### Fixed

- **401 session clear** — invalid/revoked token clears session and lands on
  `/login` with a session-expired notice (5 locales); do not treat 401 as
  “API unavailable”; hide empty-projects hint while unauthenticated (#200).
- Admin Updates: back off auto-check after failures; `?force=true` Retry; show
  persisted check errors (#196, #193).
- Case list priority/status enum labels i18n (#197).
- Login email empty by default; remember last email locally (#198).
- i18n Latin leftover sweep + CI guard (#201).
- Unique brand logo link test ids for sidebar and topbar (#195).
- E2E: reset DB by default and harden leftover-data locators (#194).
- SSRF remote URL parse unit tests without live DNS (#192).
- Folder-tree / coverage count spacing from labels (#191).

## [0.3.1] - 2026-11-15

Patch release: upgrade backup path + version bump after the audit fix/improvement
train (#165–#180). Operators upgrading from 0.3.0 get a real version move and a
working 7-day rollback point.

### Fixed

- **Upgrade backup capture (U1)** — `log()` in `scripts/install.sh` now writes to
  stderr so `backup_file="$(run_full_backup …)"` captures only the bundle path.
  Polluted multi-line captures no longer skip `version-backups/` registration or
  break auto-rollback. Upgrade validates the bundle directory + `db.sql.gz`
  before continuing; auto-rollback refuses invalid paths.
- CI: `scripts/test-install-backup-capture.sh` asserts stderr logging, path
  capture, version-backups registration with a valid gzip archive, polluted-path
  rejection, and env-sync secret preservation.

### Changed

- Version bump 0.3.0 → 0.3.1 across `VERSION`, Cargo workspace, frontend, and
  Helm `appVersion`.

## [0.3.0] - 2026-10-27

Third release: two-way **Run in CI**, REST automation-repo indexing (no local
clone for GitHub/GitLab), security hardenings from the Oct 2026 audit follow-ups,
case-list performance, i18n/a11y polish, OpenAPI coverage, and upgrade `.env`
sync that tolerates a stopped API.

### Added

- **Run in CI** — Executions → **Run in CI** creates a Queued Vulyk run and
  dispatches GitHub `workflow_dispatch` with `vulyk_run_id` / `case_keys`;
  pipelines attach via `VULYK_RUN_ID`, `POST …/ci/runs/{id}/start`, and webhook
  `pipeline_url` sync; example workflow
  `.github/workflows/vulyk-dispatch-example.yml` (#93)
- **Automation repo Actions write token** — separate encrypted token + workflow
  file/ref for dispatch; Playwright reporter honors `VULYK_RUN_ID` (#93)
- **Self-hosted FOSS fonts** + per-user font picker (#83)
- **E2E ↔ Vulyk** — Playwright tests linked to cases with CI reporter (#88)
- Generic `.env` sync on upgrade (`scripts/env_settings.py`) with
  `@vulyk:sync` / `@vulyk:secret` / `@vulyk:required`; stopped-API preflight
  no longer aborts upgrades (#82)

### Changed

- **GitHub/GitLab automation indexing via REST** — tree/blobs over the provider
  API (incremental by blob SHA); no local `git` for those providers. Generic
  HTTPS remotes still shallow-clone; API image installs `git` (#92)
- Case list: denormalized `last_run_status`, EXISTS-based tag filter, gated
  leading-wildcard ILIKE (#84, #85, #86)
- Paginate run results/items and cap exports (#87)
- Runs list load-more beyond the soft page of 50; surface 500-case soft caps
  in CasePicker / Generate (#73, #74)

### Security

- Fail-closed auth under production markers (H11) (#67)
- API + nginx security headers (M4) (#75)
- CORS allowlist from `VULYK_CORS_ORIGINS` / base URL (M3) (#76)
- Double-submit CSRF for cookie-only mutations (M2) (#77)
- Secure session/CSRF cookies under production markers (M1) (#78)
- Harden Helm/Compose containers (M8) (#79)
- Bump `zip` crate 2 → 9 (M13) (#80)
- Bump Lighthouse to 13.5 and adapt PWA gates (M14) (#81)

### Fixed

- Optimistic concurrency on case update (`expected_version` → 409) (#91)
- Case version history always has a `case_versions` row per version (#98)
- Idempotent ingest replays: unique `(run_id, external_id, status)` (#90)
- Retry project key/prefix allocation on unique conflict (#89)
- Reject cross-project `case_id` / `suite_id` on run, result, case, and chat
  paths (#68, #69)
- Bulk tag affected count scoped to in-project cases (#70)
- MCP bulk result ingest is transactional (#71)
- Ignore stale CaseDetail/RunDetail loads; abort in-flight API fetches on
  navigation (#72, #97)
- Focus trap for RunDetailsDrawer and column settings (#95)
- i18n: aria-labels/placeholders, CaseDetail/Runs/Requirements, Admin panels
  and CI Runs chrome (#94, #96, #101)
- OpenAPI: SSO, webhooks, restore upload paths; campaign list limit/offset
  (#100, #103)
- Campaign suite lists echo clamped `Page.limit` (#99)
- Backup docs: restore API + system-admin RBAC alignment (#102)

### Performance

- Case list denormalization and query rewrites (#84–#86)
- Paginated run results/items (#87)

### Docs

- CI two-way trigger + `VULYK_RUN_ID` attach (`docs/guides/ci-integration.md`)
- Automation repo REST indexing (`docs/automation-repo.md`, upgrade notes)
- Backup restore API clarifications (`docs/guides/backup.md`)

### Release artifacts

- GHCR images: `vulyk-api` and `vulyk-web` tagged `0.3.0` and `latest`
- GitHub Release attaches Linux API/CLI binaries, frontend `dist` archive,
  Compose/install bundle, and SHA256 checksums

## [0.2.0] - 2026-10-27

Second release after the 0.1.0 open-source launch: Admin configuration depth,
content backups and in-app upgrades/rollback, case PDF export, security
hardenings from the October 2026 audit, and documentation aligned with `main`.

### Added

- **Option lists, custom fields, config export/import** — Admin Lists / Custom
  fields / Export·import; scoped field definitions; `vulyk-api config
  export|import` and `install.sh config-export|config-import` (#24)
- **Content backups** — Admin → Backups: ZIP archives to local / GitHub /
  GitLab / Nextcloud / Drive; schedules, restore modes; path confinement via
  `VULYK_CONTENT_BACKUP_DIR` (#30)
- **Case PDF export** — single and bulk (ZIP); Unicode/Cyrillic fonts; locale
  labels; bulk `case_ids` capped at 100 (#31, #51)
- **Cases list columns** — customizable columns, server-side sort, custom-field
  columns (#25)
- **Case editor UX** — Tab-add-step, scoped Ctrl/Cmd+S, sticky save bar (#29)
- **Reports drill-down** — deep-linkable run report with filters/grouping/export
  (#34)
- **Admin Updates** — check GitHub Releases, optional Compose updater sidecar,
  one-click upgrade (#37)
- **Post-upgrade rollback** — version-backup points, Admin Roll back,
  `install.sh rollback --confirm=ROLLBACK`, retention env vars (#39)
- Hardened upgrade backups: verified temp-DB restore, config/secrets bundle,
  attachments archive, auto-rollback to previous images, downgrade guards
- QA seed fragments + Playwright coverage for Updates/rollback, multi-repo CI
  ingest, password policy/lockout, TestId hardening (#44, #56, #62, #63)
- Docs index (`docs/README.md`) and Oct 2026 security / quality / review audits
  linked from README / AGENTS

### Security

- Reject unbound (null-user) headless API tokens (#45)
- CI webhooks **fail closed** without a verifying secret (#48)
- Enforce `ViewProject` on results and jobs GETs (#50)
- Redact CI config tokens and webhook secrets in API responses (#54)
- Harden SSO redirect, session revoke on password change, JWT secret
  fail-closed when auth required (#57)
- Block git SSRF; redact credential leaks; shared egress allowlist;
  `VULYK_EGRESS_ALLOW_PRIVATE` for lab only (#59)
- Narrow CI token permissions; block `create_project` via CI tokens (#61)
- Shared password policy (default 16+, floor 12), forced change, login lockout
  (#32)

### Fixed

- Preserve run-item `executed_at` when status is omitted (#42)
- Case-key ingest match is case-insensitive (#49)
- Avoid panics in report headers and PDF tables (#47)
- Stable React keys for case steps and chat drafts (#53)
- Per-requirement coverage from executed links (#60)
- Reclaim stale `running` jobs after worker crash (#46)
- OpenAPI / version alignment with crate semver (#58)
- Collision-proof QA seed fragments and agent check scripts (#36)

### Performance

- Batch ingest case lookup and last_automation updates (#52)
- Run Argon2 hash/verify via `spawn_blocking` (#55)

### Release artifacts

- GHCR images: `vulyk-api` and `vulyk-web` tagged `0.2.0` and `latest`
- GitHub Release attaches Linux API/CLI binaries, frontend `dist` archive,
  Compose/install bundle, and SHA256 checksums

## [0.1.0] - 2026-10-26

Initial open-source release of Vulyk (*вулик* — Ukrainian for *beehive*).

### Added

- **API** — Rust (Axum + SQLx + OpenAPI/Scalar): auth/RBAC, personal API tokens,
  projects, nested folders, auto case keys (`PREFIX-N`), plans, runs, step results,
  requirements links, reports, CI ingest (JUnit / Playwright / pytest / Vulyk JSON),
  automation executions (campaigns, iterations, pipeline upload), multi-repo CI
  dispatch/webhooks, LLM generate + chat propose/create, importers scaffold
- **UI** — React + TypeScript + Vite PWA: cases/plans/runs, folder tree, i18n
  (en/uk/fr/es/de), theming, mobile bottom nav, offline queue
- **MCP** — `vulyk-mcp` stdio/HTTP server for AI assistants
- **CLI** — `vulyk` reporter for CI result upload
- **Deploy** — Docker Compose (dev + prod), Helm chart, `./scripts/install.sh`
  (`compose` / `prod` / `dev` / `setup` / `upgrade` / `backup` / `restore`)
- **Upgrades** — `vulyk-api migrate status|run`, advisory locks, downgrade
  protection, `VULYK_AUTO_MIGRATE`, Helm pre-upgrade migrate Job, PVC keep policy
- **Versioning** — `/health` and `/ready` expose `version`; UI sidebar shows API
  semver; GitHub Releases + GHCR images via `.github/workflows/release.yml`
- **Docs** — architecture, admin/user guides, upgrade and releasing guides

### Release artifacts

- GHCR images: `vulyk-api` and `vulyk-web` tagged `0.1.0` and `latest`
- GitHub Release attaches Linux API binary, frontend `dist` archive, Compose/install
  bundle, and SHA256 checksums
