/**
 * WCAG 2.5.8 target-size (≥24×24 CSS px) for report summary segments and
 * mobile run-row expand controls (issue #512 / F-A7).
 */
import AxeBuilder from '@axe-core/playwright'
import { expect, test, type Page } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import {
  apiJson,
  createCase,
  createProject,
  createRun,
  createSuite,
} from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'
import { ReportsPage } from '../pages/ReportsPage'

test.describe.configure({ mode: 'serial' })

let projectKey = ''
let projectId = ''
let runId = ''
let caseAId = ''
let caseKeyA = ''

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request)
  projectKey = uniqueKey('TS24')
  const project = await createProject(request, admin.token, {
    key: projectKey,
    name: `Target size ${projectKey}`,
  })
  projectId = project.id
  const suite = await createSuite(request, admin.token, projectId, 'Auth')
  const caseA = await createCase(request, admin.token, projectId, {
    key: `${projectKey}-1`,
    title: `Login ${projectKey}`,
    suite_id: suite.id,
    priority: 'high',
    status: 'ready',
  })
  const caseB = await createCase(request, admin.token, projectId, {
    key: `${projectKey}-2`,
    title: `Logout ${projectKey}`,
    suite_id: suite.id,
    priority: 'medium',
    status: 'ready',
  })
  caseAId = caseA.case.id
  caseKeyA = caseA.case.key
  const caseBId = caseB.case.id

  const curr = await createRun(request, admin.token, projectId, {
    name: `Run ${projectKey}`,
    source: 'ci',
    include_all_cases: true,
    start: true,
  })
  runId = curr.run.id
  await apiJson(
    request,
    'POST',
    `/api/v1/projects/${projectId}/runs/${runId}/results`,
    {
      token: admin.token,
      data: {
        results: [
          { case_id: caseAId, status: 'failed', message: 'boom' },
          { case_id: caseBId, status: 'passed', message: 'ok' },
        ],
      },
    },
  )
})

async function selectProject(page: Page) {
  const select = page.locator('.project-select')
  await expect.poll(async () => select.locator('option').count()).toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(projectKey))
  if (idx >= 0) await select.selectOption({ index: idx })
}

async function expectNoTargetSize(page: Page, label: string, include: string[]) {
  const builder = new AxeBuilder({ page }).withRules(['target-size'])
  for (const sel of include) {
    builder.include(sel)
  }
  const results = await builder.analyze()
  expect(
    results.violations,
    `axe target-size on ${label}: ${JSON.stringify(
      results.violations.map((v) => ({
        id: v.id,
        nodes: v.nodes.map((n) => n.target),
        help: v.help,
      })),
    )}`,
  ).toEqual([])
}

test('report segments and mobile run-row expand meet 24px target-size', {
  tag: ['@VQA-409', '@VUE-275'],
  annotation: [
    { type: 'vulyk', description: 'VQA-409' },
    { type: 'vulyk', description: 'VUE-275' },
  ],
}, async ({ page }) => {
  await loginAsAdmin(page)
  await selectProject(page)

  // Desktop /reports — summary segment hit areas.
  await page.setViewportSize({ width: 1280, height: 800 })
  const reports = new ReportsPage(page)
  await reports.open()
  await reports.expectKpis()

  const failedSeg = reports.summarySegFailed(runId)
  await expect(failedSeg).toBeVisible()
  const segBox = await failedSeg.boundingBox()
  expect(segBox?.width ?? 0).toBeGreaterThanOrEqual(24)
  expect(segBox?.height ?? 0).toBeGreaterThanOrEqual(24)

  await expectNoTargetSize(page, '/reports summary segments', [
    `[data-testid="${TestIds.reportsSummaries}"]`,
    `[data-testid="${TestIds.reportsTrends}"]`,
  ])

  // Mobile run-detail — expand control + 320px layout with bottom nav.
  await page.setViewportSize({ width: 320, height: 720 })
  await page.goto(`/reports/runs/${runId}`)
  await expect(page.getByTestId(TestIds.reportsRunPage)).toBeVisible({
    timeout: 30_000,
  })

  const expand = page.locator(
    `[data-testid="${TestIds.reportsRunRowExpand}"][data-entity-id="${caseAId}"]`,
  )
  await expect(expand).toBeVisible()
  const expandBox = await expand.boundingBox()
  expect(expandBox?.width ?? 0).toBeGreaterThanOrEqual(24)
  expect(expandBox?.height ?? 0).toBeGreaterThanOrEqual(24)

  await expect(page.getByTestId(TestIds.bottomNav)).toBeVisible()
  const overflow = await page.evaluate(() => {
    const el = document.documentElement
    return el.scrollWidth - el.clientWidth
  })
  expect(overflow).toBeLessThanOrEqual(1)

  await expectNoTargetSize(page, 'mobile run-detail expand', [
    `[data-testid="${TestIds.reportsRunRow}"][data-entity-key="${caseKeyA}"]`,
  ])
})
