/**
 * Isolated deliberate-flake project (#325).
 *
 * Tagged `@vulyk-deliberate-flake` and matched only by Playwright project
 * `deliberate-flake`. Default `npx playwright test` / CI chromium must NOT
 * run this file (see playwright.config.ts testIgnore / testMatch).
 *
 * Prefer the deterministic default-suite test
 * `reports-deliberate-flake-verify.spec.ts` for product proof. This file is a
 * clearly named sandbox if someone wants to exercise the checked-in CTRF
 * fixtures under `backend/tests/fixtures/flake/` via live ingest.
 */
import { expect, test } from '@playwright/test'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import {
  apiJson,
  createRun,
} from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'
import { TestIds } from '../../frontend/src/testing/testIds'

const __dirname = path.dirname(fileURLToPath(import.meta.url))
const FIXTURE_DIR = path.resolve(
  __dirname,
  '../../backend/tests/fixtures/flake',
)

test.describe.configure({ mode: 'serial' })

test('isolated CTRF ingest of deliberate flake fixtures @vulyk-deliberate-flake', {
  tag: ['@vulyk-deliberate-flake', '@VQA-396', '@VUE-262'],
  annotation: [
    { type: 'vulyk', description: 'VQA-396' },
    { type: 'vulyk', description: 'VUE-262' },
  ],
}, async ({ page, request }) => {
  const admin = await ensureAdminSession(request)
  const projectKey = uniqueKey('DFI')
  const project = await apiJson<{ id: string; key: string }>(
    request,
    'POST',
    '/api/v1/projects',
    {
      token: admin.token,
      data: {
        key: projectKey,
        name: `Deliberate isolated ${projectKey}`,
        ci_unmatched_policy: 'create_all',
      },
    },
  )

  for (const file of ['run1.ctrf.json', 'run2.ctrf.json']) {
    const run = await createRun(request, admin.token, project.id, {
      name: `${file} ${projectKey}`,
      source: 'ci',
      include_all_cases: true,
      start: true,
    })
    const content = fs.readFileSync(path.join(FIXTURE_DIR, file), 'utf8')
    await apiJson(request, 'POST', `/api/v1/runs/${run.run.id}/ingest`, {
      token: admin.token,
      data: { format: 'ctrf', content, source: 'ctrf' },
    })
  }

  await loginAsAdmin(page)
  const select = page.locator('.project-select')
  await expect.poll(async () => select.locator('option').count()).toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(projectKey))
  if (idx >= 0) await select.selectOption({ index: idx })
  await page.goto('/reports')
  await expect(page.getByTestId(TestIds.reportsFlakyList)).toBeVisible()
  await expect(page.getByTestId(TestIds.reportsFlakyList)).toContainText(
    /flip cross-run|retry flake/i,
  )
})
