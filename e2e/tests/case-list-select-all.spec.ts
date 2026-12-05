/**
 * #519 — case list header select-all on filtered rows, then clear.
 */
import AxeBuilder from '@axe-core/playwright'
import { expect, test, type Page } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { createCase, createProject } from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'
import { CasesPage } from '../pages/CasesPage'

async function selectProject(page: Page, projectKey: string) {
  const select = page.locator('.project-select')
  await expect.poll(async () => select.locator('option').count()).toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(projectKey))
  if (idx >= 0) await select.selectOption({ index: idx })
}

test('case list select-all on filtered rows then clear', {
  tag: ['@VQA-401', '@VUE-279'],
  annotation: [
    { type: 'vulyk', description: 'VQA-401' },
    { type: 'vulyk', description: 'VUE-279' },
  ],
}, async ({ page, request }) => {
  const admin = await ensureAdminSession(request)
  const key = uniqueKey('CSA')
  const project = await createProject(request, admin.token, {
    key,
    name: `Select all ${key}`,
  })
  const keepTitle = `Keep me ${key}`
  const otherTitle = `Other ${key}`
  await createCase(request, admin.token, project.id, {
    title: keepTitle,
    status: 'ready',
    priority: 'medium',
  })
  await createCase(request, admin.token, project.id, {
    title: otherTitle,
    status: 'ready',
    priority: 'medium',
  })
  await createCase(request, admin.token, project.id, {
    title: `Noise ${key}`,
    status: 'draft',
    priority: 'low',
  })

  await loginAsAdmin(page)
  await selectProject(page, key)
  const cases = new CasesPage(page)
  await cases.open()
  await expect(cases.caseListHead()).toBeVisible({ timeout: 20_000 })

  await cases.search(keepTitle)
  await expect(page.getByTestId(TestIds.caseRow).filter({ hasText: keepTitle })).toBeVisible({
    timeout: 20_000,
  })
  await expect(page.getByTestId(TestIds.caseRow).filter({ hasText: otherTitle })).toHaveCount(0)

  const selectAll = cases.selectAllCheckbox()
  await expect(selectAll).toBeVisible()
  await expect(selectAll).toHaveAttribute('aria-label', /Select all visible|Вибрати всі видимі|Sélectionner tous|Seleccionar todos|Alle sichtbaren/i)
  await selectAll.focus()
  await expect(selectAll).toBeFocused()
  await selectAll.check()
  await expect(selectAll).toBeChecked()

  const rows = page.getByTestId(TestIds.caseRow)
  await expect(rows).toHaveCount(1)
  await expect(rows.first().getByTestId(TestIds.caseRowCheckbox)).toBeChecked()
  await expect(page.getByTestId(TestIds.caseListBulkBar)).toContainText(/1/)

  await cases.clearSelection()
  await expect(page.getByTestId(TestIds.caseListBulkBar)).toHaveCount(0)
  await expect(selectAll).not.toBeChecked()
  await expect(rows.first().getByTestId(TestIds.caseRowCheckbox)).not.toBeChecked()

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
    `axe serious/critical on case list select-all: ${JSON.stringify(
      serious.map((v) => ({ id: v.id, nodes: v.nodes.length })),
    )}`,
  ).toEqual([])
})
