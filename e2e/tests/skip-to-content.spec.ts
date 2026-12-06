/**
 * #507 — Skip to content link is first focusable and moves focus into main.
 */
import { expect, test } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'

test('skip to content is first focusable and lands in main', {
  tag: ['@VQA-403', '@VUE-269'],
  annotation: [
    { type: 'vulyk', description: 'VQA-403' },
    { type: 'vulyk', description: 'VUE-269' },
  ],
}, async ({ page, request }) => {
  await ensureAdminSession(request)
  await loginAsAdmin(page)
  await page.goto('/')
  await expect(page.getByTestId(TestIds.appShell)).toBeVisible({
    timeout: 60_000,
  })
  await expect(page.getByTestId(TestIds.caseListPanel)).toBeVisible({
    timeout: 30_000,
  })

  await page.evaluate(() => {
    const active = document.activeElement as HTMLElement | null
    active?.blur?.()
    document.body.tabIndex = -1
    document.body.focus()
  })

  await page.keyboard.press('Tab')
  const skip = page.getByTestId(TestIds.skipToContent)
  await expect(skip).toBeFocused()
  await expect(skip).toBeVisible()

  await page.keyboard.press('Enter')
  const main = page.locator('main#content')
  await expect(main).toBeFocused()
  const inMain = await page.evaluate(() => {
    const m = document.getElementById('content')
    const a = document.activeElement
    return Boolean(m && a && (a === m || m.contains(a)))
  })
  expect(inMain).toBe(true)
  const inChrome = await page.evaluate(() => {
    const a = document.activeElement
    if (!a) return false
    return Boolean(
      a.closest('.sidebar') ||
        a.closest('header') ||
        a.closest('.bottom-nav') ||
        a.closest('[data-testid="primary-nav"]'),
    )
  })
  expect(inChrome).toBe(false)
})
