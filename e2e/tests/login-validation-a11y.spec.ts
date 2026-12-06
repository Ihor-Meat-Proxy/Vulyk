/**
 * #560 — no aria-invalid before input
 * #561 — in-app announced login errors (not browser popovers)
 */
import { expect, test } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { ADMIN_EMAIL, logout } from '../fixtures/auth'
import { LoginPage } from '../pages/LoginPage'

async function ensureLoginPanel(page: import('@playwright/test').Page) {
  const login = new LoginPage(page)
  await login.goto()
  if (await page.getByTestId(TestIds.appShell).isVisible()) {
    await logout(page)
  }
  await expect(login.panel).toBeVisible({ timeout: 60_000 })
  return login
}

test('fresh login email is not aria-invalid before input', {
  tag: ['@VQA-405', '@VUE-271'],
  annotation: [
    { type: 'vulyk', description: 'VQA-405' },
    { type: 'vulyk', description: 'VUE-271' },
  ],
}, async ({ page }) => {
  const login = await ensureLoginPanel(page)
  await expect(login.email).not.toHaveAttribute('aria-invalid', 'true')
  await login.email.focus()
  await expect(login.email).not.toHaveAttribute('aria-invalid', 'true')

  await login.email.fill('not-an-email')
  await login.email.blur()
  await expect(login.email).toHaveAttribute('aria-invalid', 'true')
  await expect(page.getByTestId(TestIds.loginEmailError)).toBeVisible()

  await login.email.fill('')
  await login.submit.click()
  await expect(login.email).toHaveAttribute('aria-invalid', 'true')
  await expect(page.getByTestId(TestIds.loginEmailError)).toBeVisible()
  await expect(login.email).toBeFocused()
})

test('wrong password and throttled login announce in-app alerts', {
  tag: ['@VQA-406', '@VUE-272'],
  annotation: [
    { type: 'vulyk', description: 'VQA-406' },
    { type: 'vulyk', description: 'VUE-272' },
  ],
}, async ({ page }) => {
  const login = await ensureLoginPanel(page)
  await login.email.fill(ADMIN_EMAIL)
  await login.password.fill('definitely-wrong-password')
  await login.submit.click()
  await expect(login.error).toBeVisible({ timeout: 15_000 })
  await expect(login.error).toHaveAttribute('role', 'alert')
  await expect(login.error).toContainText(
    /Incorrect email or password|Неправильна|incorrect|incorrectos|falsch/i,
  )
  await expect(page.getByTestId(TestIds.appShell)).toHaveCount(0)

  await page.route('**/api/v1/auth/login', async (route) => {
    await route.fulfill({
      status: 429,
      contentType: 'application/json',
      body: JSON.stringify({
        error: { code: 'too_many_requests', message: 'rate limited' },
      }),
    })
  })
  await login.password.fill('another-wrong-password')
  await login.submit.click()
  await expect(login.error).toBeVisible({ timeout: 15_000 })
  await expect(login.error).toHaveAttribute('role', 'alert')
  await expect(login.error).toContainText(
    /Too many sign-in attempts|Забагато спроб|Trop de tentatives|Demasiados intentos|Zu viele Anmeldeversuche/i,
  )
})
