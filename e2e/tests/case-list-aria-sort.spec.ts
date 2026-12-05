import AxeBuilder from '@axe-core/playwright'
import { expect, test, type Page } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { createCase, createProject } from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'
import { CasesPage } from '../pages/CasesPage'

test.describe.configure({ mode: 'serial' })

async function selectProject(page: Page, projectKey: string) {
  const select = page.locator('.project-select')
  await expect.poll(async () => select.locator('option').count()).toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(projectKey))
  if (idx >= 0) await select.selectOption({ index: idx })
}

test('case list sort headers expose aria-sort and update with the indicator', {
  tag: ['@VQA-416', '@VUE-282'],
  annotation: [
    { type: 'vulyk', description: 'VQA-416' },
    { type: 'vulyk', description: 'VUE-282' },
  ],
}, async ({ page, request }) => {
  const admin = await ensureAdminSession(request)
  const key = uniqueKey('CAS')
  const project = await createProject(request, admin.token, {
    key,
    name: `Case aria-sort ${key}`,
  })
  for (const title of [`Alpha ${key}`, `Bravo ${key}`, `Charlie ${key}`]) {
    await createCase(request, admin.token, project.id, {
      title,
      status: 'ready',
      priority: 'medium',
    })
  }

  await loginAsAdmin(page)
  await selectProject(page, key)
  const cases = new CasesPage(page)
  await cases.open()

  const titleHeader = cases.columnHeaderByTestId(TestIds.caseListColTitle)
  const priorityHeader = cases.columnHeaderByTestId(TestIds.caseListColPriority)
  const titleSort = cases.sortButton('title')

  await expect(titleHeader).toBeVisible({ timeout: 20_000 })
  await expect(titleHeader).toHaveAttribute('aria-sort', 'none')
  await expect(priorityHeader).toHaveAttribute('aria-sort', 'none')

  await titleSort.click()
  await expect(titleHeader).toHaveAttribute('aria-sort', 'ascending')
  await expect(titleSort).toContainText('↑')
  await expect(priorityHeader).toHaveAttribute('aria-sort', 'none')

  await titleSort.click()
  await expect(titleHeader).toHaveAttribute('aria-sort', 'descending')
  await expect(titleSort).toContainText('↓')
  await expect(priorityHeader).toHaveAttribute('aria-sort', 'none')

  const axe = await new AxeBuilder({ page })
    .include(`[data-testid="${TestIds.caseListPanel}"]`)
    .withTags(['wcag2a', 'wcag2aa'])
    .disableRules(['color-contrast'])
    .analyze()
  const serious = axe.violations.filter(
    (v) => v.impact === 'critical' || v.impact === 'serious',
  )
  expect(
    serious,
    `axe serious/critical on cases list: ${JSON.stringify(
      serious.map((v) => ({
        id: v.id,
        impact: v.impact,
        nodes: v.nodes.length,
        help: v.help,
      })),
    )}`,
  ).toEqual([])
})
