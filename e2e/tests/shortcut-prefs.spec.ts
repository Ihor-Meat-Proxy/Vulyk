import { expect, test, type Page } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { loginAsAdmin } from '../fixtures/auth'

const STORAGE_KEY = 'vulyk.resultShortcuts'

async function openAppearance(page: Page) {
  await page.goto('/appearance')
  await expect(page.getByTestId(TestIds.appearancePage)).toBeVisible({
    timeout: 30_000,
  })
}

function shortcutsCheckbox(page: Page) {
  return page.getByTestId(TestIds.appearanceCharacterKeyShortcutsCheckbox)
}

async function readStoredEnabled(page: Page): Promise<boolean | null> {
  return page.evaluate((key) => {
    try {
      const raw = localStorage.getItem(key)
      if (!raw) return null
      const parsed = JSON.parse(raw) as { enabled?: boolean }
      return typeof parsed.enabled === 'boolean' ? parsed.enabled : null
    } catch {
      return null
    }
  }, STORAGE_KEY)
}

test.describe('Character-key shortcut preferences', () => {
  test.beforeEach(async ({ page }) => {
    await loginAsAdmin(page)
  })

  test('character-key shortcuts preference can be disabled and persists', {
    tag: ['@VQA-432', '@VUE-280'],
    annotation: [
      { type: 'vulyk', description: 'VQA-432' },
      { type: 'vulyk', description: 'VUE-280' },
    ],
  }, async ({ page }) => {
    await openAppearance(page)
    const box = shortcutsCheckbox(page)
    await expect(box).toBeVisible()
    await expect(box).toBeChecked()

    await box.uncheck()
    await expect(box).not.toBeChecked()
    await expect.poll(() => readStoredEnabled(page)).toBe(false)

    await page.reload()
    await openAppearance(page)
    await expect(shortcutsCheckbox(page)).not.toBeChecked()
    expect(await readStoredEnabled(page)).toBe(false)

    // #516/#528 not on main yet: full key-vs-button assertion lands with those
    // PRs. Until then, disabled pref in localStorage is the contract they read.
    const passOnRun = page.getByTestId(TestIds.executionPassButton)
    if ((await passOnRun.count()) > 0) {
      await page.keyboard.press('p')
      await passOnRun.first().click()
    }

    await shortcutsCheckbox(page).check()
    await expect(shortcutsCheckbox(page)).toBeChecked()
    await expect.poll(() => readStoredEnabled(page)).toBe(true)
  })
})
