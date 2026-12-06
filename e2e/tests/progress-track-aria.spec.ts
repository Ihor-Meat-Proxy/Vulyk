/**
 * #511 — run detail progress track must not use prohibited ARIA attrs.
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

test('run detail progress track has no aria-prohibited-attr', {
  tag: ['@VQA-408', '@VUE-274'],
  annotation: [
    { type: 'vulyk', description: 'VQA-408' },
    { type: 'vulyk', description: 'VUE-274' },
  ],
}, async ({ page, request }) => {
  const admin = await ensureAdminSession(request)
  const key = uniqueKey('PROG')
  const project = await createProject(request, admin.token, {
    key,
    name: `Progress a11y ${key}`,
  })
  const suite = await createSuite(request, admin.token, project.id, 'Smoke')
  await createCase(request, admin.token, project.id, {
    title: `Case ${key}`,
    suite_id: suite.id,
  })
  const run = await createRun(request, admin.token, project.id, {
    name: `Run ${key}`,
    start: true,
    include_all_cases: true,
  })

  await loginAsAdmin(page)
  await page.goto(`/runs/${run.run.id}`)
  await expect(page.getByTestId(TestIds.runDetailPanel)).toBeVisible({
    timeout: 30_000,
  })

  const track = page.locator('.progress-track')
  await expect(track).toBeVisible()
  await expect(track).toHaveAttribute('role', 'progressbar')
  await expect(track).toHaveAttribute('aria-label', /.+/)
  await expect(track).toHaveAttribute('aria-valuemin', '0')
  await expect(track).toHaveAttribute('aria-valuemax', '100')
  await expect(track).toHaveAttribute('aria-valuenow', /\d+/)
  await expect(page.getByTestId(TestIds.runDetailProgress)).toBeVisible()

  const legend = page.locator('.progress-legend')
  await expect(legend).toHaveAttribute('role', 'group')

  const axe = await new AxeBuilder({ page })
    .include('.progress-track')
    .include('.progress-legend')
    .withTags(['wcag2a', 'wcag2aa'])
    .disableRules(['color-contrast'])
    .analyze()
  const prohibited = axe.violations.filter((v) => v.id === 'aria-prohibited-attr')
  expect(
    prohibited,
    `aria-prohibited-attr on progress UI: ${JSON.stringify(
      prohibited.map((v) => ({
        id: v.id,
        nodes: v.nodes.map((n) => n.html),
      })),
    )}`,
  ).toEqual([])
})
