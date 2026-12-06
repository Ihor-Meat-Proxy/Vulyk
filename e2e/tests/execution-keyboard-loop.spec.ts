import AxeBuilder from '@axe-core/playwright'
import { expect, test } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import {
  createCase,
  createProject,
  createRun,
  createSuite,
} from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'

test.describe.configure({ mode: 'serial' })

test('execution keyboard result loop records Pass then Fail', {
  tag: ['@VQA-435', '@VUE-297'],
  annotation: [
    { type: 'vulyk', description: 'VQA-435' },
    { type: 'vulyk', description: 'VUE-297' },
  ],
}, async ({ page, request }) => {
  const admin = await ensureAdminSession(request)
  const key = uniqueKey('KL')
  const project = await createProject(request, admin.token, {
    key,
    name: `KeyLoop ${key}`,
  })
  await createSuite(request, admin.token, project.id, 'Loop')
  await createCase(request, admin.token, project.id, {
    title: `Case A ${key}`,
    status: 'ready',
    priority: 'high',
    steps: [{ action: 'Do A', expected_result: 'ok' }],
  })
  await createCase(request, admin.token, project.id, {
    title: `Case B ${key}`,
    status: 'ready',
    priority: 'medium',
    steps: [{ action: 'Do B', expected_result: 'ok' }],
  })
  const run = await createRun(request, admin.token, project.id, {
    name: `Run ${key}`,
    start: true,
    include_all_cases: true,
  })

  await loginAsAdmin(page)
  const select = page.getByTestId(TestIds.headerProjectSelect)
  await expect
    .poll(async () => select.locator('option').count())
    .toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(key))
  if (idx >= 0) await select.selectOption({ index: idx })

  await page.goto(`/runs/${run.run.id}`)
  await expect(page.getByTestId(TestIds.runDetailPanel)).toBeVisible({
    timeout: 20_000,
  })

  const caseList = page.getByTestId(TestIds.runDetailCases)
  const caseRows = caseList.getByTestId(TestIds.runDetailCaseRow)
  await expect(caseRows).toHaveCount(2, { timeout: 20_000 })

  // Auto-select (or click) first case so there is a clear current indicator.
  const firstOpen = caseRows.nth(0).getByTestId(
    `${TestIds.runDetailCaseRow}-open`,
  )
  await expect
    .poll(async () => {
      const current = caseList.locator('[aria-current="true"]')
      return current.count()
    })
    .toBeGreaterThan(0)
  await expect(firstOpen).toHaveAttribute('aria-current', 'true')

  // Ensure focus is not in an editable field so shortcuts fire.
  await page.locator('body').click({ position: { x: 4, y: 4 } })

  await page.keyboard.press('p')
  await expect(
    caseRows.nth(0).locator('.status-pill.status-passed'),
  ).toBeVisible({ timeout: 20_000 })

  const secondOpen = caseRows.nth(1).getByTestId(
    `${TestIds.runDetailCaseRow}-open`,
  )
  await expect(secondOpen).toHaveAttribute('aria-current', 'true', {
    timeout: 20_000,
  })

  await page.keyboard.press('f')
  await expect(
    caseRows.nth(1).locator('.status-pill.status-failed'),
  ).toBeVisible({ timeout: 20_000 })

  const axe = await new AxeBuilder({ page })
    .disableRules(['color-contrast'])
    .analyze()
  const serious = axe.violations.filter(
    (v) => v.impact === 'serious' || v.impact === 'critical',
  )
  expect(
    serious,
    `axe serious/critical on execution keyboard loop: ${JSON.stringify(
      serious.map((v) => ({ id: v.id, help: v.help, nodes: v.nodes.length })),
    )}`,
  ).toEqual([])
})
