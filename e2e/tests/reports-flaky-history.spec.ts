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
let failRunId = ''

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request)
  projectKey = uniqueKey('FK')
  const project = await createProject(request, admin.token, {
    key: projectKey,
    name: `Flaky UI ${projectKey}`,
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

  // Cross-run flip: Pass then Fail.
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
            case_id: stable.case.id,
            status: 'Passed',
            message: 'ok',
          },
        ],
      },
    })
  }
})

async function selectProject(page: import('@playwright/test').Page) {
  const select = page.locator('.project-select')
  await expect.poll(async () => select.locator('option').count()).toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(projectKey))
  if (idx >= 0) await select.selectOption({ index: idx })
}

test('reports flaky list score history and case detail agree', {
  tag: ['@VQA-395', '@VUE-261'],
  annotation: [
    { type: 'vulyk', description: 'VQA-395' },
    { type: 'vulyk', description: 'VUE-261' },
  ],
}, async ({ page }) => {
  await loginAsAdmin(page)
  await selectProject(page)
  await page.goto('/reports')

  await expect(page.getByTestId(TestIds.reportsFlaky)).toBeVisible()
  await expect(page.getByTestId(TestIds.reportsFlakyList)).toBeVisible()
  const row = page.locator(
    `[data-testid="${TestIds.reportsFlakyItem}"][data-entity-key="${flakyCaseKey}"]`,
  )
  await expect(row).toBeVisible()
  await expect(row).toContainText(/score|оцінка|Score|puntuación|score/i)
  await expect(row.getByTestId(TestIds.reportsFlakyHistoryStrip)).toBeVisible()
  await expect(
    row.getByTestId(TestIds.reportsFlakyHistoryStrip).locator('span, .badge').first(),
  ).toBeVisible()

  await row.locator(`[data-testid="${TestIds.reportsFlakyItem}-link"]`).click()
  await expect(page).toHaveURL(new RegExp(`/cases/${flakyCaseKey}`))

  await page.getByTestId(TestIds.caseDetailTabHistory).click()
  await expect(page.getByTestId(TestIds.caseDetailFlaky)).toBeVisible()
  await expect(page.getByTestId(TestIds.caseDetailFlakyScore)).toBeVisible()
  await expect(page.getByTestId(TestIds.caseDetailFlakyHistoryStrip)).toBeVisible()

  await page.goto('/reports')
  const row2 = page.locator(
    `[data-testid="${TestIds.reportsFlakyItem}"][data-entity-key="${flakyCaseKey}"]`,
  )
  await expect(row2.getByTestId(TestIds.reportsFlakyRunLink)).toBeVisible()
  await row2.getByTestId(TestIds.reportsFlakyRunLink).click()
  await expect(page).toHaveURL(new RegExp(`/reports/runs/${failRunId}`))
})
