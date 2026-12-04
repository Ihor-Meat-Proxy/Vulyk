import { expect, test } from '@playwright/test'
import {
  ADMIN_EMAIL,
  ADMIN_PASSWORD,
  loginAsAdmin,
  logout,
} from '../fixtures/auth'
import { LoginPage } from '../pages/LoginPage'
import { SettingsPage } from '../pages/SettingsPage'
import { TestIds } from '../../frontend/src/testing/testIds'

test.describe.configure({ mode: 'serial' })

test('settings shows MFA enroll controls for password admin', {
  tag: ['@VQA-398', '@VUE-264'],
  annotation: [
    { type: 'vulyk', description: 'VQA-398' },
    { type: 'vulyk', description: 'VUE-264' },
  ],
}, async ({ page }) => {
  await loginAsAdmin(page)
  const settings = new SettingsPage(page)
  await settings.open()
  await expect(settings.mfaSection()).toBeVisible({ timeout: 15_000 })
  await expect(page.getByTestId(TestIds.settingsMfaStatus)).toBeVisible()
  // Seeded admin is a password account — enable when MFA is off, else disable.
  const enable = settings.mfaEnableButton()
  const disable = page.getByTestId(TestIds.settingsMfaDisableButton)
  await expect(enable.or(disable)).toBeVisible()
})

test('login MFA challenge step appears after 202 and cancel returns', {
  tag: ['@VQA-399', '@VUE-265'],
  annotation: [
    { type: 'vulyk', description: 'VQA-399' },
    { type: 'vulyk', description: 'VUE-265' },
  ],
}, async ({ page }) => {
  await loginAsAdmin(page)
  await logout(page)

  await page.route('**/api/v1/auth/login', async (route) => {
    await route.fulfill({
      status: 202,
      contentType: 'application/json',
      body: JSON.stringify({
        mfa_required: true,
        mfa_token: 'test-mfa-token',
        expires_in_seconds: 300,
      }),
    })
  })

  const login = new LoginPage(page)
  await login.goto()
  if (await page.getByTestId(TestIds.appShell).isVisible()) {
    await logout(page)
  }
  await login.email.fill(ADMIN_EMAIL)
  await login.password.fill(ADMIN_PASSWORD)
  await login.submit.click()
  await expect(login.mfaCode).toBeVisible({ timeout: 15_000 })
  await expect(login.mfaSubmit).toBeVisible()
  await page.getByTestId(TestIds.loginMfaCancelButton).click()
  await expect(login.email).toBeVisible()
  await expect(login.password).toBeVisible()
  await expect(login.mfaCode).toHaveCount(0)
})
