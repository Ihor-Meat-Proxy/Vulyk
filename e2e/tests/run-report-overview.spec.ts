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
let resultId = ''

const PNG_1X1_BASE64 =
  'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg=='

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request)
  projectKey = uniqueKey('RO')
  const project = await createProject(request, admin.token, {
    key: projectKey,
    name: `Run overview ${projectKey}`,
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
    name: `Overview ${projectKey}`,
    source: 'ci',
    meta: { branch: 'main', commit: 'deadbeef' },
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
          message: 'Expected paid',
          labels: { feature: 'Payments' },
          attempts: [
            {
              attempt_index: 0,
              status: 'Failed',
              message: 'Expected paid',
              steps: [
                {
                  name: 'Open cart',
                  status: 'Passed',
                  kind: 'setup',
                  duration_ms: 12,
                },
                {
                  name: 'Submit payment',
                  status: 'Failed',
                  kind: 'step',
                  duration_ms: 40,
                  message: 'card declined',
                },
              ],
            },
          ],
        },
      ],
    },
  })

  const results = await apiJson<{
    items?: Array<{ id: string; case_id: string }>
    results?: Array<{ id: string; case_id: string }>
  }>(request, 'GET', `/api/v1/projects/${projectId}/runs/${runId}/results`, {
    token: admin.token,
  })
  const items = results.items ?? results.results ?? []
  const match = items.find((r) => r.case_id === caseId)
  resultId = match?.id ?? ''
  expect(resultId).toBeTruthy()

  await apiJson(request, 'POST', `/api/v1/projects/${projectId}/attachments`, {
    token: admin.token,
    data: {
      entity_type: 'result',
      entity_id: resultId,
      filename: 'shot.png',
      content_type: 'image/png',
      kind: 'screenshot',
      content_base64: PNG_1X1_BASE64,
    },
  })

  await apiJson(request, 'POST', `/api/v1/projects/${projectId}/attachments`, {
    token: admin.token,
    data: {
      entity_type: 'result',
      entity_id: resultId,
      filename: 'meta.json',
      content_type: 'application/json',
      kind: 'other',
      content_base64: Buffer.from(
        JSON.stringify({ ok: false, code: 42 }),
      ).toString('base64'),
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

test('run report overview, suite/behaviour grouping, steps and attachments', {
  tag: ['@VQA-392', '@VUE-258'],
  annotation: [
    { type: 'vulyk', description: 'VQA-392' },
    { type: 'vulyk', description: 'VUE-258' },
  ],
}, async ({ page }) => {
  await loginAsAdmin(page)
  await selectProject(page)
  await page.goto(`/reports/runs/${runId}`)
  await expect(page.getByTestId(TestIds.reportsRunPage)).toBeVisible()
  await expect(page.getByTestId(TestIds.runReportOverview)).toBeVisible()
  await expect(page.getByTestId(TestIds.reportsRunKpiPassRate)).toContainText(
    /%/,
  )
  await expect(page.getByTestId(TestIds.reportsRunKpis)).toContainText(/1/)

  await page.getByTestId(TestIds.reportsRunGroupFolder).click()
  await expect(page.getByTestId(TestIds.reportsRunGroups)).toBeVisible()
  await expect(page.getByTestId(TestIds.reportsRunGroupRow).first()).toBeVisible()

  await page.getByTestId(TestIds.reportsRunGroupBehaviour).click()
  await expect(page.getByTestId(TestIds.reportsRunGroups)).toBeVisible()
  await expect(page.getByText('Payments')).toBeVisible()

  await page.getByTestId(TestIds.reportsRunGroupNone).click()
  await expect(
    page.locator(
      `[data-testid="${TestIds.reportsRunRow}"][data-entity-key="${caseKey}"]`,
    ),
  ).toBeVisible()
  await page
    .locator(
      `[data-testid="${TestIds.reportsRunRowExpand}"][data-entity-id="${caseId}"]`,
    )
    .click()
  await expect(page.getByTestId(TestIds.runReportSteps)).toBeVisible()
  await expect(page.getByText('Submit payment')).toBeVisible()
  await expect(page.getByText('card declined')).toBeVisible()

  const shot = page.getByTestId(TestIds.runReportAttachment).filter({
    hasText: 'shot.png',
  })
  await expect(shot).toBeVisible()
  await shot.click()
  await expect(page.locator('.attachment-preview img')).toBeVisible()

  const jsonAtt = page.getByTestId(TestIds.runReportAttachment).filter({
    hasText: 'meta.json',
  })
  await jsonAtt.click()
  await expect(page.locator('.attachment-json')).toContainText('42')
})
