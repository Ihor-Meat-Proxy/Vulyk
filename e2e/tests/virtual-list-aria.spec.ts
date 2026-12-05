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

test('virtualized case list exposes aria-rowcount and keyboard reaches unmounted rows', {
  tag: ['@VQA-420', '@VUE-286'],
  annotation: [
    { type: 'vulyk', description: 'VQA-420' },
    { type: 'vulyk', description: 'VUE-286' },
  ],
}, async ({ page, request }) => {
  const admin = await ensureAdminSession(request)
  const key = uniqueKey('VLA')
  const project = await createProject(request, admin.token, {
    key,
    name: `Virtual aria ${key}`,
  })
  // Enough rows to force windowing (viewport ~12 rows at 44px / 520px).
  const total = 40
  for (let i = 0; i < total; i += 1) {
    await createCase(request, admin.token, project.id, {
      title: `Row ${String(i).padStart(2, '0')} ${key}`,
      status: 'ready',
      priority: 'medium',
    })
  }

  await loginAsAdmin(page)
  await selectProject(page, key)
  const cases = new CasesPage(page)
  await cases.open()

  const scroll = page.getByTestId(TestIds.caseListVirtualScroll)
  await expect(scroll).toBeVisible({ timeout: 20_000 })
  // Live region + sticky header sit on the scrollport; role=grid is nested.
  const grid = scroll.locator('[role="grid"]')
  await expect(grid).toBeVisible()
  await expect(grid).toHaveAttribute('aria-rowcount', String(total))
  await expect(grid.locator('[aria-live]')).toHaveCount(0)

  const mountedBefore = await grid.locator('[role="row"]').count()
  expect(mountedBefore).toBeGreaterThan(0)
  expect(mountedBefore).toBeLessThan(total)

  await grid.focus()
  await page.keyboard.press('End')

  const status = page.getByTestId(TestIds.caseListRowStatus)
  await expect(status).toHaveText(`Row ${total} of ${total}`)

  const focused = grid.locator('[role="row"][data-focused="true"]')
  await expect(focused).toHaveAttribute('aria-rowindex', String(total))
  await expect(focused).toBeVisible()

  await page.keyboard.press('Home')
  await expect(status).toHaveText(`Row 1 of ${total}`)
  await expect(grid.locator('[role="row"][data-focused="true"]')).toHaveAttribute(
    'aria-rowindex',
    '1',
  )
})
