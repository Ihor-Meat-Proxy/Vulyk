/**
 * Forced-colors: priority and status stay distinguishable via text/icon
 * (not fill colour alone). Closes #552.
 */
import AxeBuilder from '@axe-core/playwright'
import {
  expect,
  test,
  type APIRequestContext,
  type Page,
} from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { createCase, createProject, createRun } from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'

test.describe.configure({ mode: 'serial' })

async function selectProject(page: Page, projectKey: string) {
  const select = page.locator('.project-select')
  await expect
    .poll(async () => select.locator('option').count())
    .toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(projectKey))
  if (idx >= 0) await select.selectOption({ index: idx })
}

async function expectNoSeriousAxe(page: Page, label: string) {
  const results = await new AxeBuilder({ page })
    .withTags(['wcag2a', 'wcag2aa'])
    .disableRules(['color-contrast'])
    .analyze()
  const serious = results.violations.filter(
    (v) => v.impact === 'critical' || v.impact === 'serious',
  )
  expect(
    serious,
    `axe serious/critical on ${label}: ${JSON.stringify(
      serious.map((v) => ({
        id: v.id,
        impact: v.impact,
        nodes: v.nodes.length,
        help: v.help,
      })),
    )}`,
  ).toEqual([])
}

async function assertPriorityAffordance(
  locator: ReturnType<Page['getByTestId']>,
) {
  await expect(locator).toBeVisible()
  const text = (await locator.innerText()).trim()
  expect(text.length).toBeGreaterThan(0)
  await expect(locator.locator('.priority-bar')).toBeVisible()
}

async function assertStatusAffordance(locator: ReturnType<Page['locator']>) {
  await expect(locator).toBeVisible()
  const text = (await locator.innerText()).trim()
  expect(text.length).toBeGreaterThan(0)
  await expect(
    locator.locator('svg.status-icon, svg.case-status-icon').first(),
  ).toBeVisible()
}

async function runForcedColorsFlow(
  page: Page,
  request: APIRequestContext,
  colorScheme: 'light' | 'dark',
) {
  const admin = await ensureAdminSession(request)
  const key = uniqueKey(`FC${colorScheme[0].toUpperCase()}`)
  const project = await createProject(request, admin.token, {
    key,
    name: `Forced colors ${key}`,
  })
  await createCase(request, admin.token, project.id, {
    title: `Priority status ${key}`,
    priority: 'high',
    status: 'ready',
  })
  const run = await createRun(request, admin.token, project.id, {
    name: `Run ${key}`,
    start: true,
    include_all_cases: true,
  })

  await page.emulateMedia({
    forcedColors: 'active',
    colorScheme,
  })

  await loginAsAdmin(page)
  await selectProject(page, key)

  await page.goto('/')
  await expect(page.getByTestId(TestIds.caseListPanel)).toBeVisible({
    timeout: 30_000,
  })

  const casePriority = page.getByTestId(TestIds.caseRowPriority).first()
  await assertPriorityAffordance(casePriority)
  await expect(casePriority).toContainText(/High|Високий|Haute|Alta|Hoch/i)

  const caseStatus = page.getByTestId(TestIds.caseRowStatus).first()
  await assertStatusAffordance(caseStatus)

  await expectNoSeriousAxe(page, `cases forced-colors ${colorScheme}`)

  await page.goto(`/runs/${run.run.id}`)
  await expect(page.getByTestId(TestIds.runDetailPanel)).toBeVisible({
    timeout: 30_000,
  })

  const runStatus = page.getByTestId('run-detail-status-badge')
  await assertStatusAffordance(runStatus)

  const rowPriority = page.getByTestId(TestIds.runDetailCasePriority).first()
  await assertPriorityAffordance(rowPriority)
  await expect(rowPriority).toContainText(/High|Високий|Haute|Alta|Hoch/i)

  const rowStatus = page
    .getByTestId(TestIds.runDetailCaseRow)
    .first()
    .locator('[data-testid="status-badge"], .status-pill')
    .first()
  await assertStatusAffordance(rowStatus)

  await expectNoSeriousAxe(page, `run detail forced-colors ${colorScheme}`)
}

test('forced-colors light: cases list + run detail priority/status', {
  tag: ['@VQA-414', '@VUE-280'],
  annotation: [
    { type: 'vulyk', description: 'VQA-414' },
    { type: 'vulyk', description: 'VUE-280' },
  ],
}, async ({
  page,
  request,
}) => {
  await runForcedColorsFlow(page, request, 'light')
})

test('forced-colors dark: cases list + run detail priority/status', {
  tag: ['@VQA-415', '@VUE-281'],
  annotation: [
    { type: 'vulyk', description: 'VQA-415' },
    { type: 'vulyk', description: 'VUE-281' },
  ],
}, async ({
  page,
  request,
}) => {
  await runForcedColorsFlow(page, request, 'dark')
})
