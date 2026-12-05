/**
 * #508 — contextual document.title on primary routes (WCAG 2.4.2).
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
import { CasesPage } from '../pages/CasesPage'
import { ReportsPage } from '../pages/ReportsPage'

test.describe.configure({ mode: 'serial' })

let projectKey = ''
let projectId = ''
let projectName = ''
let adminToken = ''
let suiteId = ''
let caseKey = ''
let caseTitle = ''
let runRef = ''

async function selectProject(page: Page) {
  const select = page.getByTestId(TestIds.headerProjectSelect)
  await expect.poll(async () => select.locator('option').count()).toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(projectKey))
  expect(idx, 'project in header select').toBeGreaterThanOrEqual(0)
  await select.selectOption({ index: idx })
}

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request)
  adminToken = admin.token
  projectKey = uniqueKey('DT')
  projectName = `DocTitle ${projectKey}`
  const project = await createProject(request, admin.token, {
    key: projectKey,
    name: projectName,
  })
  projectId = project.id
  const suite = await createSuite(request, admin.token, projectId, 'Title folder')
  suiteId = suite.id
  caseTitle = `Title case ${projectKey}`
  const created = await createCase(request, admin.token, projectId, {
    title: caseTitle,
    suite_id: suiteId,
  })
  caseKey = created.case.key

  const run = await createRun(request, admin.token, projectId, {
    name: `Title run ${projectKey}`,
    start: true,
    include_all_cases: true,
  })
  const detail = await apiJson<{
    run: { id: string; slug?: string | null; display_id?: string | null }
  }>(request, 'GET', `/api/v1/projects/${projectId}/runs/${run.run.id}`, {
    token: adminToken,
  })
  runRef =
    detail.run.slug?.trim() ||
    detail.run.display_id?.trim() ||
    detail.run.id
})

test('document.title is contextual on cases, case detail, run detail, and reports', {
  tag: ['@VQA-470', '@VUE-300'],
  annotation: [
    { type: 'vulyk', description: 'VQA-470' },
    { type: 'vulyk', description: 'VUE-300' },
  ],
}, async ({ page }) => {
  await loginAsAdmin(page)
  await selectProject(page)

  const cases = new CasesPage(page)
  await cases.open()
  await expect(page.getByTestId(TestIds.caseListPanel)).toBeVisible({
    timeout: 30_000,
  })
  await expect
    .poll(async () => page.title())
    .toBe(`Cases · ${projectName} · Vulyk`)
  const casesTitle = await page.title()

  await cases.openCaseByTitle(caseTitle)
  await expect(page.getByTestId(TestIds.caseDetailPage)).toBeVisible({
    timeout: 30_000,
  })
  await expect
    .poll(async () => page.title())
    .toBe(`${caseKey} · Cases · ${projectName} · Vulyk`)
  const caseTitleText = await page.title()
  expect(caseTitleText).toContain(caseKey)

  await page.goto(`/runs/${encodeURIComponent(runRef)}`)
  await expect(page.getByTestId(TestIds.runDetailPanel)).toBeVisible({
    timeout: 30_000,
  })
  await expect
    .poll(async () => page.title())
    .toBe(`${runRef} · Runs · ${projectName} · Vulyk`)
  const runTitleText = await page.title()

  const reports = new ReportsPage(page)
  await reports.open()
  await expect
    .poll(async () => page.title())
    .toBe(`Reports · ${projectName} · Vulyk`)
  const reportsTitle = await page.title()

  const titles = [casesTitle, caseTitleText, runTitleText, reportsTitle]
  expect(new Set(titles).size, 'each route has a distinct title').toBe(4)
  for (const title of titles) {
    expect(title).toContain('Vulyk')
    expect(title).toContain(projectName)
    expect(title).not.toBe('Vulyk')
  }

  const axe = await new AxeBuilder({ page })
    .withTags(['wcag2a', 'wcag2aa'])
    .disableRules(['color-contrast'])
    .analyze()
  const serious = axe.violations.filter(
    (v) => v.impact === 'critical' || v.impact === 'serious',
  )
  expect(serious, JSON.stringify(serious.map((v) => v.id))).toEqual([])
})
