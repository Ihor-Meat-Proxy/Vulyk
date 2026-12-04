/**
 * Default-suite deterministic proof for #325.
 * Seeds known cross-run + in-run-retry flakes (and stable / one-shot /
 * broken controls) via the results API — never non-deterministic.
 * Always belongs in chromium.
 */
import { expect, test } from '@playwright/test'
import {
  apiJson,
  createCase,
  createProject,
  createRun,
  createSuite,
} from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'
import { TestIds } from '../../frontend/src/testing/testIds'

test.describe.configure({ mode: 'serial' })

let projectKey = ''
let projectId = ''
let flipKey = ''
let retryKey = ''
let stableKey = ''
let oneShotKey = ''
let brokenKey = ''
let run2Id = ''

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request)
  projectKey = uniqueKey('DFV')
  const project = await createProject(request, admin.token, {
    key: projectKey,
    name: `Deliberate verify ${projectKey}`,
  })
  projectId = project.id
  const suite = await createSuite(request, admin.token, project.id, 'Flake')

  const flip = await createCase(request, admin.token, project.id, {
    key: `${projectKey}-FLIP`,
    title: `flip cross-run ${projectKey}`,
    suite_id: suite.id,
    priority: 'medium',
    status: 'ready',
    steps: [{ action: 'act', expected_result: 'ok' }],
  })
  flipKey = flip.case.key

  const retry = await createCase(request, admin.token, project.id, {
    key: `${projectKey}-RETRY`,
    title: `retry flake ${projectKey}`,
    suite_id: suite.id,
    priority: 'medium',
    status: 'ready',
    steps: [{ action: 'act', expected_result: 'ok' }],
  })
  retryKey = retry.case.key

  const stable = await createCase(request, admin.token, project.id, {
    key: `${projectKey}-OK`,
    title: `always pass ${projectKey}`,
    suite_id: suite.id,
    priority: 'low',
    status: 'ready',
    steps: [{ action: 'act', expected_result: 'ok' }],
  })
  stableKey = stable.case.key

  const oneShot = await createCase(request, admin.token, project.id, {
    key: `${projectKey}-NEW`,
    title: `one-shot fail ${projectKey}`,
    suite_id: suite.id,
    priority: 'medium',
    status: 'ready',
    steps: [{ action: 'act', expected_result: 'ok' }],
  })
  oneShotKey = oneShot.case.key

  const broken = await createCase(request, admin.token, project.id, {
    key: `${projectKey}-BRK`,
    title: `broken setup ${projectKey}`,
    suite_id: suite.id,
    priority: 'high',
    status: 'ready',
    steps: [{ action: 'act', expected_result: 'ok' }],
  })
  brokenKey = broken.case.key

  // Run 1: flip Passed; retry fail→pass; stable Passed; broken Broken
  const run1 = await createRun(request, admin.token, project.id, {
    name: `r1 ${projectKey}`,
    source: 'ci',
    include_all_cases: true,
    start: true,
  })
  await apiJson(request, 'POST', `/api/v1/runs/${run1.run.id}/results:bulk`, {
    token: admin.token,
    data: {
      results: [
        { case_id: flip.case.id, status: 'Passed', message: 'ok' },
        {
          case_id: retry.case.id,
          status: 'Passed',
          message: 'ok after retry',
          // Dual signal: attempts (in_run_retry) + marker (ingest_marker).
          flaky_marker: true,
          external_id: `${projectKey}-retry-r1`,
          attempts: [
            {
              attempt_index: 0,
              status: 'Failed',
              message: 'flake timeout',
              duration_ms: 40,
            },
            {
              attempt_index: 1,
              status: 'Passed',
              message: 'ok',
              duration_ms: 20,
            },
          ],
        },
        { case_id: stable.case.id, status: 'Passed', message: 'ok' },
        {
          case_id: broken.case.id,
          status: 'Broken',
          message: 'beforeAll failed',
        },
      ],
    },
  })

  // Run 2: flip Failed; retry Passed; stable Passed; one-shot Failed; broken Broken
  const run2 = await createRun(request, admin.token, project.id, {
    name: `r2 ${projectKey}`,
    source: 'ci',
    include_all_cases: true,
    start: true,
  })
  run2Id = run2.run.id
  await apiJson(request, 'POST', `/api/v1/runs/${run2.run.id}/results:bulk`, {
    token: admin.token,
    data: {
      results: [
        { case_id: flip.case.id, status: 'Failed', message: 'now fails' },
        { case_id: retry.case.id, status: 'Passed', message: 'ok' },
        { case_id: stable.case.id, status: 'Passed', message: 'ok' },
        { case_id: oneShot.case.id, status: 'Failed', message: 'new fail' },
        {
          case_id: broken.case.id,
          status: 'Broken',
          message: 'beforeAll failed',
        },
      ],
    },
  })
})

async function selectProject(page: import('@playwright/test').Page) {
  const select = page.locator('.project-select')
  await expect.poll(async () => select.locator('option').count()).toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(projectKey))
  if (idx >= 0) await select.selectOption({ index: idx })
}

test('deliberate flake fixture appears on reports flaky list', {
  tag: ['@VQA-397', '@VUE-263'],
  annotation: [
    { type: 'vulyk', description: 'VQA-397' },
    { type: 'vulyk', description: 'VUE-263' },
  ],
}, async ({ page, request }) => {
  const admin = await ensureAdminSession(request)

  // API: flaky vs stable / new / always-broken
  const flaky = await apiJson<{
    cases: Array<{ case_key?: string; title?: string }>
  }>(request, 'GET', `/api/v1/projects/${projectId}/reports/flaky?lookback_runs=20`, {
    token: admin.token,
  })
  const keys = (flaky.cases ?? []).map((c) => c.case_key ?? '')
  expect(keys).toContain(flipKey)
  expect(keys).toContain(retryKey)
  expect(keys).not.toContain(stableKey)
  expect(keys).not.toContain(oneShotKey)
  expect(keys).not.toContain(brokenKey)

  const cats = await apiJson<{ categories: Array<{ name: string }> }>(
    request,
    'GET',
    `/api/v1/projects/${projectId}/reports/categories?run_id=${run2Id}`,
    { token: admin.token },
  )
  expect((cats.categories ?? []).map((c) => c.name)).toContain('Test defects')

  await loginAsAdmin(page)
  await selectProject(page)
  await page.goto('/reports')
  await expect(page.getByTestId(TestIds.reportsFlakyList)).toBeVisible()

  await expect(
    page.locator(
      `[data-testid="${TestIds.reportsFlakyItem}"][data-entity-key="${flipKey}"]`,
    ),
  ).toBeVisible()
  await expect(
    page.locator(
      `[data-testid="${TestIds.reportsFlakyItem}"][data-entity-key="${retryKey}"]`,
    ),
  ).toBeVisible()
  for (const key of [stableKey, oneShotKey, brokenKey]) {
    await expect(
      page.locator(
        `[data-testid="${TestIds.reportsFlakyItem}"][data-entity-key="${key}"]`,
      ),
    ).toHaveCount(0)
  }

  await expect(page.getByTestId(TestIds.reportsCategories)).toContainText(
    /Test defects/i,
  )
})
