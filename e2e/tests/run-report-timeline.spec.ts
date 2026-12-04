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
let runId = ''
let caseKey = ''
let caseId = ''

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request)
  projectKey = uniqueKey('TL')
  const project = await createProject(request, admin.token, {
    key: projectKey,
    name: `Timeline ${projectKey}`,
  })
  projectId = project.id
  const suite = await createSuite(request, admin.token, projectId, 'Checkout')
  const created = await createCase(request, admin.token, projectId, {
    key: `${projectKey}-1`,
    title: `Pay ${projectKey}`,
    suite_id: suite.id,
    priority: 'high',
    status: 'ready',
    steps: [{ action: 'Pay', expected_result: 'OK' }],
  })
  caseKey = created.case.key
  caseId = created.case.id

  // Three earlier history runs (failed) so History tab has a strip + list.
  for (let i = 0; i < 3; i++) {
    const hist = await createRun(request, admin.token, projectId, {
      name: `History ${i} ${projectKey}`,
      source: 'ci',
      include_all_cases: true,
      start: true,
    })
    await apiJson(request, 'POST', `/api/v1/runs/${hist.run.id}/results:bulk`, {
      token: admin.token,
      data: {
        results: [
          {
            case_id: caseId,
            status: 'Failed',
            message: `history fail ${i}`,
            attempts: [
              {
                attempt_index: 0,
                status: 'Failed',
                message: `history fail ${i}`,
                duration_ms: 50,
              },
            ],
          },
        ],
      },
    })
  }

  const run = await createRun(request, admin.token, projectId, {
    name: `Timeline ${projectKey}`,
    source: 'ci',
    meta: { branch: 'main', commit: 'cafebabe' },
    include_all_cases: true,
    start: true,
  })
  runId = run.run.id

  await apiJson(request, 'POST', `/api/v1/runs/${runId}/results:bulk`, {
    token: admin.token,
    data: {
      results: [
        {
          case_id: caseId,
          status: 'Passed',
          message: 'passed after retry',
          attempts: [
            {
              attempt_index: 0,
              status: 'Failed',
              message: 'flake timeout',
              started_at: '2026-12-03T12:00:00.000Z',
              finished_at: '2026-12-03T12:00:01.500Z',
              duration_ms: 1500,
              host: 'ci-host',
              thread: 'worker-1',
              steps: [
                {
                  name: 'Open cart',
                  status: 'Passed',
                  kind: 'setup',
                  duration_ms: 20,
                },
                {
                  name: 'Pay',
                  status: 'Failed',
                  kind: 'step',
                  duration_ms: 40,
                  message: 'flake timeout',
                },
              ],
            },
            {
              attempt_index: 1,
              status: 'Passed',
              message: 'ok',
              started_at: '2026-12-03T12:00:03.000Z',
              finished_at: '2026-12-03T12:00:03.800Z',
              duration_ms: 800,
              host: 'ci-host',
              thread: 'worker-1',
              steps: [
                {
                  name: 'Open cart',
                  status: 'Passed',
                  kind: 'setup',
                  duration_ms: 18,
                },
                {
                  name: 'Pay',
                  status: 'Passed',
                  kind: 'step',
                  duration_ms: 30,
                },
              ],
            },
          ],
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

test('run report timeline, history strip, and retries tab', {
  tag: ['@VQA-393', '@VUE-259'],
  annotation: [
    { type: 'vulyk', description: 'VQA-393' },
    { type: 'vulyk', description: 'VUE-259' },
  ],
}, async ({ page }) => {
  await loginAsAdmin(page)
  await selectProject(page)
  await page.goto(`/reports/runs/${runId}`)
  await expect(page.getByTestId(TestIds.reportsRunPage)).toBeVisible()
  await expect(page.getByTestId(TestIds.runReportTimeline)).toBeVisible()
  await expect(page.getByTestId(TestIds.runReportGraphs)).toBeVisible()

  const bars = page.getByTestId(TestIds.runReportTimelineBar)
  await expect(bars).toHaveCount(2)

  await page
    .locator(
      `[data-testid="${TestIds.reportsRunRowExpand}"][data-entity-id="${caseId}"]`,
    )
    .click()

  await page.getByTestId(TestIds.runReportExpandTabRetries).click()
  await expect(page.getByTestId(TestIds.runReportRetries)).toBeVisible()
  await expect(page.getByTestId(TestIds.runReportRetryItem)).toHaveCount(1)
  await expect(page.getByTestId(TestIds.runReportRetries)).toContainText(
    'flake timeout',
  )

  await page.getByTestId(TestIds.runReportExpandTabHistory).click()
  await expect(page.getByTestId(TestIds.runReportHistory)).toBeVisible()
  await expect(page.getByTestId(TestIds.runReportHistoryStrip)).toBeVisible()
  await expect(
    page.getByTestId(TestIds.runReportHistory).locator('li'),
  ).toHaveCount(4)

  await expect(
    page.locator(
      `[data-testid="${TestIds.reportsRunRow}"][data-entity-key="${caseKey}"]`,
    ),
  ).toBeVisible()
})
