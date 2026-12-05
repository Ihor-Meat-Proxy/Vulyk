import { expect, test } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { createProject } from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'

test.describe.configure({ mode: 'serial' })

test(
  'command palette opens with Control+K and navigates to Cases and Reports',
  {
    tag: ['@VQA-402', '@VUE-283'],
    annotation: [
      { type: 'vulyk', description: 'VQA-402' },
      { type: 'vulyk', description: 'VUE-283' },
    ],
  },
  async ({ page, request }) => {
    const admin = await ensureAdminSession(request)
    const key = uniqueKey('CP')
    await createProject(request, admin.token, {
      key,
      name: `Palette ${key}`,
    })

    await loginAsAdmin(page)
    const select = page.getByTestId(TestIds.headerProjectSelect)
    await expect
      .poll(async () => select.locator('option').count())
      .toBeGreaterThan(0)
    const options = await select.locator('option').allTextContents()
    const idx = options.findIndex((o) => o.includes(key))
    if (idx >= 0) await select.selectOption({ index: idx })

    await page.goto('/settings')
    await expect(page).toHaveURL(/\/settings/)

    await page.keyboard.press('Control+k')
    const palette = page.getByTestId(TestIds.commandPalette)
    await expect(palette).toBeVisible({ timeout: 10_000 })

    const search = page.getByTestId(TestIds.commandPaletteSearch)
    await search.fill('Cases')
    await page
      .locator(
        `[data-testid="${TestIds.commandPaletteItem}"][data-command-id="cases"]`,
      )
      .click()

    await expect(page).toHaveURL((url) => {
      const path = url.pathname.replace(/\/$/, '') || '/'
      return path === '/'
    }, { timeout: 15_000 })
    await expect(palette).toHaveCount(0)

    await page.keyboard.press('Control+k')
    await expect(palette).toBeVisible({ timeout: 10_000 })
    await page.getByTestId(TestIds.commandPaletteSearch).fill('Reports')
    await page
      .locator(
        `[data-testid="${TestIds.commandPaletteItem}"][data-command-id="reports"]`,
      )
      .click()

    await expect(page).toHaveURL(/\/reports/, { timeout: 15_000 })
  },
)
