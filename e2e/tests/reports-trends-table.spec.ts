/**
 * #533 — trend charts have an adjacent data table alternative.
 */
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
import { ReportsPage } from '../pages/ReportsPage'

test('reports trends expose a data table matching the series', {
  tag: ['@VQA-413', '@VUE-279'],
  annotation: [
    { type: 'vulyk', description: 'VQA-413' },
    { type: 'vulyk', description: 'VUE-279' },
  ],
}, async ({ page, request }) => {
  const admin = await ensureAdminSession(request)
  const key = uniqueKey('TREND')
  const project = await createProject(request, admin.token, {
    key,
    name: `Trends table ${key}`,
  })
  const suite = await createSuite(request, admin.token, project.id, 'Smoke')
  await createCase(request, admin.token, project.id, {
    title: `Case ${key}`,
    suite_id: suite.id,
  })
  const runName = `Trend run ${key}`
  await createRun(request, admin.token, project.id, {
    name: runName,
    start: true,
    include_all_cases: true,
  })

  await loginAsAdmin(page)
  const reports = new ReportsPage(page)
  await reports.open()
  await reports.expectKpis()

  const table = page.getByTestId(TestIds.reportsTrendsTable)
  await expect(table).toBeVisible()
  await expect(table).not.toHaveAttribute('aria-hidden', 'true')
  await expect(table.getByRole('row', { name: new RegExp(runName) })).toBeVisible()

  const axe = await new AxeBuilder({ page })
    .include(`[data-testid="${TestIds.reportsTrends}"]`)
    .withTags(['wcag2a', 'wcag2aa'])
    .disableRules(['color-contrast'])
    .analyze()
  const serious = axe.violations.filter(
    (v) => v.impact === 'serious' || v.impact === 'critical',
  )
  expect(
    serious,
    `axe on trends: ${JSON.stringify(serious.map((v) => v.id))}`,
  ).toEqual([])
})
