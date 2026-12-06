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

let projectId = ''
let projectKey = ''
let flakyCaseKey = ''
let flakyCaseId = ''
let stableCaseId = ''
let failRunId = ''
let calmRunId = ''

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request)
  projectKey = uniqueKey('RF')
  const project = await createProject(request, admin.token, {
    key: projectKey,
    name: `Run flaky ${projectKey}`,
  })
  projectId = project.id
  const suite = await createSuite(request, admin.token, projectId, 'Flaky')

  const flaky = await createCase(request, admin.token, projectId, {
    key: `${projectKey}-FLAKE`,
    title: `Flip ${projectKey}`,
    suite_id: suite.id,
    priority: 'medium',
    status: 'ready',
    steps: [{ action: 'act', expected_result: 'ok' }],
  })
  flakyCaseKey = flaky.case.key
  flakyCaseId = flaky.case.id

  const stable = await createCase(request, admin.token, projectId, {
    key: `${projectKey}-OK`,
    title: `Stable ${projectKey}`,
    suite_id: suite.id,
    priority: 'low',
    status: 'ready',
    steps: [{ action: 'act', expected_result: 'ok' }],
  })
  stableCaseId = stable.case.id

  // Cross-run flip so the project flaky report lists the case.
  for (const [name, status] of [
    ['Pass', 'Passed'],
    ['Fail', 'Failed'],
  ] as const) {
    const run = await createRun(request, admin.token, projectId, {
      name: `${name} ${projectKey}`,
      source: 'ci',
      include_all_cases: true,
      start: true,
    })
    if (status === 'Failed') failRunId = run.run.id
    await apiJson(request, 'POST', `/api/v1/runs/${run.run.id}/results:bulk`, {
      token: admin.token,
      data: {
        results: [
          {
            case_id: flakyCaseId,
            status,
            message: status === 'Failed' ? 'flip fail' : 'ok',
          },
          {
            case_id: stableCaseId,
            status: 'Passed',
            message: 'ok',
          },
        ],
      },
    })
  }

  // Calm run: only the stable case (no known-flaky test in this run).
  const calm = await createRun(request, admin.token, projectId, {
    name: `Calm ${projectKey}`,
    source: 'ci',
    case_ids: [stableCaseId],
    start: true,
  })
  calmRunId = calm.run.id
  await apiJson(request, 'POST', `/api/v1/runs/${calmRunId}/results:bulk`, {
    token: admin.token,
    data: {
      results: [
        {
          case_id: stableCaseId,
          status: 'Passed',
          message: 'ok',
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

test('run report shows flaky affordance with and without known flakes', {
  tag: ['@VQA-430', '@VUE-296'],
  annotation: [
    { type: 'vulyk', description: 'VQA-430' },
    { type: 'vulyk', description: 'VUE-296' },
  ],
}, async ({ page }) => {
  await loginAsAdmin(page)
  await selectProject(page)

  await page.goto(`/reports/runs/${failRunId}`)
  await expect(page.getByTestId(TestIds.runReportFlaky)).toBeVisible()
  await expect(page.getByTestId(TestIds.runReportFlakyList)).toBeVisible()
  const item = page.locator(
    `[data-testid="${TestIds.runReportFlakyItem}"][data-entity-key="${flakyCaseKey}"]`,
  )
  await expect(item).toBeVisible()
  await expect(page.getByTestId(TestIds.runReportFlakyBadge).first()).toBeVisible()
  await expect(page.getByTestId(TestIds.runReportFlakyReportsLink)).toBeVisible()
  await expect(page.getByTestId(TestIds.runReportFlakyHistoryLink).first()).toBeVisible()

  await page.getByTestId(TestIds.runReportFlakyFilter).click()
  await expect(page).toHaveURL(/flaky=1/)
  await expect(
    page.locator(
      `[data-testid="${TestIds.reportsRunRow}"][data-entity-key="${flakyCaseKey}"]`,
    ),
  ).toBeVisible()

  await page.getByTestId(TestIds.runReportFlakyReportsLink).click()
  await expect(page).toHaveURL(/\/reports/)
  await expect(page.getByTestId(TestIds.reportsFlaky)).toBeVisible()

  await page.goto(`/reports/runs/${calmRunId}`)
  await expect(page.getByTestId(TestIds.runReportFlaky)).toBeVisible()
  await expect(page.getByTestId(TestIds.runReportFlakyEmpty)).toBeVisible()
  await expect(page.getByTestId(TestIds.reportsRunError)).toHaveCount(0)
  await expect(page.getByTestId(TestIds.runReportFlakyList)).toHaveCount(0)
})
