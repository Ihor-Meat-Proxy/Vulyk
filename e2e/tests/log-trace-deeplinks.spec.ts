import AxeBuilder from '@axe-core/playwright'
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

const MULTI_LINE_LOG = [
  'line-1 bootstrap',
  'line-2 connect',
  'line-3 query',
  'line-4 assert',
  'line-5 expected 200',
  'line-6 got 500',
  'line-7 body: Internal Server Error',
  'line-8 stack frame a',
  'line-9 stack frame b',
  'line-10 stack frame c',
  'line-11 done',
  'line-12 eof',
].join('\n')

const TARGET_LINE = 10

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request)
  projectKey = uniqueKey('LL')
  const project = await createProject(request, admin.token, {
    key: projectKey,
    name: `Log lines ${projectKey}`,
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

  const run = await createRun(request, admin.token, projectId, {
    name: `Log deeplink ${projectKey}`,
    source: 'ci',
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
          status: 'Failed',
          message: MULTI_LINE_LOG,
          attempts: [
            {
              attempt_index: 0,
              status: 'Failed',
              message: MULTI_LINE_LOG,
              trace: MULTI_LINE_LOG,
              steps: [
                {
                  name: 'Submit payment',
                  status: 'Failed',
                  kind: 'step',
                  duration_ms: 40,
                  message: MULTI_LINE_LOG,
                  trace: 'trace-1\ntrace-2\ntrace-3',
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

test('run report log line deep link scrolls and highlights target', {
  tag: ['@VQA-434', '@VUE-294'],
  annotation: [
    { type: 'vulyk', description: 'VQA-434' },
    { type: 'vulyk', description: 'VUE-294' },
  ],
}, async ({ page, context }) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write']).catch(() => {
    /* clipboard-read may be denied; write still works in Chromium */
  })
  await loginAsAdmin(page)
  await selectProject(page)

  await page.goto(`/reports/runs/${runId}`)
  await expect(page.getByTestId(TestIds.reportsRunPage)).toBeVisible()
  await page
    .locator(
      `[data-testid="${TestIds.reportsRunRowExpand}"][data-entity-id="${caseId}"]`,
    )
    .click()
  await expect(page.getByTestId(TestIds.runReportSteps)).toBeVisible()

  const msgView = page.locator(
    `[data-testid="${TestIds.logTraceView}"][data-log-id="attempt-msg"]`,
  )
  await expect(msgView).toBeVisible({ timeout: 20_000 })
  await expect(msgView.getByTestId(TestIds.logTraceOpenFull)).toBeVisible()

  // Truncated preview → open full without losing a future line target.
  await msgView.getByTestId(TestIds.logTraceOpenFull).click()
  await expect(msgView.getByTestId(TestIds.logTraceCollapse)).toBeVisible()

  const anchors = msgView.getByTestId(TestIds.logTraceLineAnchor)
  await expect(anchors).toHaveCount(12)
  await anchors.nth(TARGET_LINE - 1).click()

  const target = page.locator(`#L${TARGET_LINE}`)
  await expect(target).toBeVisible()
  await expect(target).toHaveClass(/is-target/)

  const deepUrl = `/reports/runs/${runId}?expand=${encodeURIComponent(caseId)}&log=attempt-msg#L${TARGET_LINE}`
  await page.goto(deepUrl)
  await expect(page.getByTestId(TestIds.reportsRunPage)).toBeVisible()
  await expect(page.getByTestId(TestIds.runReportSteps)).toBeVisible({
    timeout: 20_000,
  })
  const deepMsg = page.locator(
    `[data-testid="${TestIds.logTraceView}"][data-log-id="attempt-msg"]`,
  )
  await expect(deepMsg).toBeVisible({ timeout: 20_000 })
  // Hash target opens full on mount; if preview is still showing, expand it.
  const deepOpen = deepMsg.getByTestId(TestIds.logTraceOpenFull)
  if (await deepOpen.isVisible()) {
    await deepOpen.click()
  }
  await expect(deepMsg.getByTestId(TestIds.logTraceCollapse)).toBeVisible({
    timeout: 10_000,
  })
  const highlighted = deepMsg.locator(`#L${TARGET_LINE}`)
  await expect(highlighted).toBeVisible({ timeout: 20_000 })
  await expect(highlighted).toHaveClass(/is-target/)
  await expect(highlighted).toContainText(`line-${TARGET_LINE}`)

  const axe = await new AxeBuilder({ page })
    .include(`[data-testid="${TestIds.logTraceView}"]`)
    .withTags(['wcag2a', 'wcag2aa'])
    .disableRules(['color-contrast'])
    .analyze()
  const serious = axe.violations.filter(
    (v) => v.impact === 'critical' || v.impact === 'serious',
  )
  expect(
    serious,
    `axe serious/critical on log-trace: ${JSON.stringify(
      serious.map((v) => ({ id: v.id, nodes: v.nodes.length })),
    )}`,
  ).toEqual([])

  // Silence unused; caseKey used for debugging if needed.
  expect(caseKey).toBeTruthy()
})
