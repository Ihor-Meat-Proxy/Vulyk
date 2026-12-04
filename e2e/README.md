# Vulyk Playwright e2e

Chromium-only end-to-end suite (Desktop Chrome + Pixel 5 viewport project).

## Locators (required)

**Prefer `data-testid` via shared `TestIds` — avoid ambiguous text locators.**

```ts
import { TestIds } from '../../frontend/src/testing/testIds'

await page.getByTestId(TestIds.loginSubmitButton).click()
// lists: scope by entity attrs, then child test id
await page.locator(`[data-testid="case-row"][data-entity-key="${key}"]`)
  .getByTestId(TestIds.caseRowTitle)
  .click()
```

- Source of truth: [`frontend/src/testing/testIds.ts`](../frontend/src/testing/testIds.ts)
- Convention + security: [`docs/dev/testing/test-ids.md`](../docs/dev/testing/test-ids.md)
- Do **not** use bare `getByText('Save')` / toast text when parallel UI PRs can duplicate those strings (Playwright strict-mode failures).
- When adding UI, add a `TestIds` constant, wire `testIdProps` / `listItemProps`, update the page object here, run `npm run check:test-ids` in `frontend/`.

## Layout

```
e2e/
  fixtures/          # auth/api helpers + sample import files
  pages/             # page objects (getByTestId-first)
  tests/             # focused specs (each test tagged @VQA-N)
  reporters/         # Vulyk CI ingest reporter (no-op unless env set)
  scripts/           # sync/check Vulyk case-key annotations
  mock-oidc/server.mjs
  playwright.config.ts
```

## Vulyk case keys + reporter

Every test must declare Vulyk case keys (`@VQA-N` sample seed **and** `@VUE-N`
UI e2e project):

```ts
test('…', {
  tag: ['@VQA-236', '@VUE-1'],
  annotation: [
    { type: 'vulyk', description: 'VQA-236' },
    { type: 'vulyk', description: 'VUE-1' },
  ],
}, async ({ page }) => { /* … */ })
```

### Adding a test (feature branches)

**NEVER** run `node e2e/scripts/sync-vulyk-case-links.mjs` or
`generate-vue-cases.mjs --annotate` on a parallel feature branch — those tools
rebuild inventories and can renumber unrelated keys. Instead:

1. Append one case to `backend/seed/vulyk-qa.d/playwright-e2e.json` with the
   next free `VQA-N` (keep the range contiguous — no gaps).
2. Append one case to `e2e/cases/<folder>.json` with the next free `VUE-N` and
   bump `manifest.json`.
3. Prefer a narrative fragment under `backend/seed/vulyk-qa.d/` with **keys
   omitted** for non-e2e sample coverage.
4. Run `./scripts/check-seed-keys.sh` and `./scripts/check-e2e-case-keys.sh`
   (both run under `./scripts/check.sh --quick`).

`npm run check:vulyk-case-links` fails when a test is missing the annotation.
`./scripts/check-e2e-case-keys.sh` fails on playwright-e2e VQA gaps, duplicate
`external_key` across seed fragments, or tags that reference missing keys.
Seed cases: `backend/seed/vulyk-qa.d/playwright-e2e.json`. Full guide:
[`docs/dev/testing/playwright-vulyk.md`](../docs/dev/testing/playwright-vulyk.md).

Default sync is **additive** (preserves keys); pass `--force-renumber` only
when you intentionally own a full regen.

To publish results into a local Vulyk project, set `VULYK_URL`,
`VULYK_CI_TOKEN`, and `VULYK_PROJECT` before `npx playwright test` (reporter is
a no-op when unset).

## Prerequisites

- API on `VULYK_API_URL` (default `http://127.0.0.1:8080`)
- UI on `E2E_BASE_URL` (default `http://127.0.0.1:5173`, Vite preview with `/api` proxy)
- Seeded admin via env (recommended):

```bash
export VULYK_AUTH_REQUIRED=true
export VULYK_ADMIN_EMAIL=admin@vulyk.local
export VULYK_ADMIN_PASSWORD=admin12345678901
export VULYK_SEED_DEMO=1
export VULYK_DEMO_EMAIL=user@vulyk.local
export VULYK_DEMO_PASSWORD=user123456789012
export VULYK_REGISTRATION_MODE=open
export VULYK_LLM_MOCK=1
export VULYK_DEFAULT_LOCALE=en
export VULYK_DEFAULT_TIMEZONE=UTC
export VULYK_BASE_URL=http://127.0.0.1:5173   # required for SSO callback via UI proxy
export DATABASE_URL=postgres://vulyk:vulyk@localhost:5432/vulyk
```

## Run (recommended: isolated Docker)

```bash
./scripts/e2e-local.sh
```

See [`docs/dev/e2e-local.md`](../docs/dev/e2e-local.md) for `--sync` /
`--report` / `--repeat 3`, the **VUE** project, and the coverage matrix.

## Run (host API + Vite preview)

```bash
cd e2e
npm ci
npx playwright install --with-deps chromium
npm run typecheck
npm test
```

Useful filters:

```bash
npm run test:chromium
npm run test:mobile
npx playwright test tests/auth.spec.ts
```

## Mock OIDC (SSO)

`global-setup.ts` starts `mock-oidc/server.mjs` on port **9090** (override with `E2E_OIDC_PORT`).
The mock issues **RS256-signed** `id_token`s and serves a matching JWKS so the API can verify signatures (audit H7).

The SSO spec enables the seeded `oidc` provider via admin API:

- `issuer` = `http://127.0.0.1:9090`
- `client_id` / `client_secret` = `vulyk-e2e` / `vulyk-e2e-secret`

The API process needs `VULYK_EGRESS_ALLOW_PRIVATE=1` so JWKS fetch to the local mock is allowed (CI sets this; never enable in production).

Set `E2E_SKIP_MOCK_OIDC=1` to skip starting the mock (SSO test will skip).

## Setup wizard

Uses `DATABASE_URL` + `psql` to flip `setup_completed=false`, insert a known setup token hash, exercise the wizard (bad token → 403/error, good token + locale `uk` + timezone), then restores setup complete in `afterAll`.

Also asserts `cargo run -p vulyk-api -- setup --help`.

## Deliberate flake project (#325)

Checked-in CTRF fixtures live under
[`backend/tests/fixtures/flake/`](../backend/tests/fixtures/flake/). Backend
coverage: `cargo test -p vulyk-api --test deliberate_flake_fixture`.

Default chromium includes the **deterministic** UI proof
`reports-deliberate-flake-verify.spec.ts` (API seed, always green when the
feature works).

The isolated Playwright project `deliberate-flake` matches only
`deliberate-flake.isolated.spec.ts` (`@vulyk-deliberate-flake`). It is
**excluded** from the `chromium`, `a11y-smoke`, and `chromium-mobile` projects
so default `npx playwright test` / CI never runs it as a product gate.

```bash
# default suite (skips isolated deliberate-flake file)
npx playwright test

# optional local sandbox (ingests the CTRF fixtures)
npx playwright test --project=deliberate-flake
```

Do not copy the isolated spec into the main test list or remove its
`testIgnore` / `testMatch` wiring.

