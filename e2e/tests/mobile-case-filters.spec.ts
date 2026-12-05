import { expect, test } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { CasesPage } from '../pages/CasesPage'

test('mobile filters collapse keeps first case above the fold', {
  tag: ['@VQA-410', '@VUE-276'],
  annotation: [
    { type: 'vulyk', description: 'VQA-410' },
    { type: 'vulyk', description: 'VUE-276' },
  ],
}, async ({ page, request }) => {
  await ensureAdminSession(request)
  await page.setViewportSize({ width: 375, height: 667 })
  await loginAsAdmin(page)

  const cases = new CasesPage(page)
  await expect(cases.listPanel()).toBeVisible({ timeout: 60_000 })

  const toggle = cases.filtersToggle()
  await expect(toggle).toBeVisible()
  await expect(toggle).toHaveAttribute('aria-expanded', 'false')
  // Collapsed: filter controls not shown; first row fits in the viewport.
  await expect(page.getByTestId(TestIds.caseListStatusFilter)).toBeHidden()

  const firstRow = cases
    .listPanel()
    .locator(`[data-testid="${TestIds.caseRow}"]`)
    .first()
  await expect(firstRow).toBeVisible({ timeout: 30_000 })
  const box = await firstRow.boundingBox()
  expect(box).toBeTruthy()
  expect(box!.y).toBeGreaterThanOrEqual(0)
  expect(box!.y + box!.height).toBeLessThanOrEqual(667)

  await toggle.click()
  await expect(toggle).toHaveAttribute('aria-expanded', 'true')
  await expect(cases.filtersPanel()).toBeVisible()
  await expect(page.getByTestId(TestIds.caseListStatusFilter)).toBeVisible()

  const before = await cases.caseCount().innerText()
  await cases.filterStatus('ready')
  await expect(cases.filtersCount()).toHaveText('1')
  await expect(toggle).toContainText(/Filters \(1\)|Filtres \(1\)|Filtros \(1\)|Filter \(1\)|Фільтри \(1\)/)
  await expect
    .poll(async () => (await cases.caseCount().innerText()).trim(), {
      timeout: 20_000,
    })
    .not.toBe(before.trim())
})
