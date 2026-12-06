import { expect, test } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { createProject } from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'

test.describe.configure({ mode: 'serial' })

test(
  'shortcut cheat sheet opens with ? and closes with Escape',
  {
    tag: ['@VQA-426', '@VUE-282'],
    annotation: [
      { type: 'vulyk', description: 'VQA-426' },
      { type: 'vulyk', description: 'VUE-282' },
    ],
  },
  async ({ page, request }) => {
    const admin = await ensureAdminSession(request)
    const key = uniqueKey('SC')
    await createProject(request, admin.token, {
      key,
      name: `Shortcuts ${key}`,
    })

    await loginAsAdmin(page)
    const select = page.getByTestId(TestIds.headerProjectSelect)
    await expect
      .poll(async () => select.locator('option').count())
      .toBeGreaterThan(0)
    const options = await select.locator('option').allTextContents()
    const idx = options.findIndex((o) => o.includes(key))
    if (idx >= 0) await select.selectOption({ index: idx })

    await page.locator('body').click()
    await page.keyboard.press('?')

    const sheet = page.getByTestId(TestIds.shortcutCheatSheet)
    await expect(sheet).toBeVisible({ timeout: 10_000 })
    await expect(sheet).toHaveAttribute('role', 'dialog')
    await expect(
      page.getByTestId(TestIds.shortcutCheatSheetList),
    ).toBeVisible()

    await page.keyboard.press('Escape')
    await expect(sheet).toHaveCount(0)
  },
)
