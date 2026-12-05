/**
 * #560 follow-up — Settings password fields must not be aria-invalid before input.
 */
import { expect, test } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'

test('settings password confirm is not aria-invalid before input', {
  tag: ['@VQA-417', '@VUE-283'],
  annotation: [
    { type: 'vulyk', description: 'VQA-417' },
    { type: 'vulyk', description: 'VUE-283' },
  ],
}, async ({ page, request }) => {
  await ensureAdminSession(request)
  await loginAsAdmin(page)
  await page.goto('/settings')
  await expect(
    page.getByTestId(TestIds.settingsConfirmPasswordInput),
  ).toBeVisible({ timeout: 30_000 })

  const confirm = page.getByTestId(TestIds.settingsConfirmPasswordInput)
  const neu = page.getByTestId(TestIds.settingsNewPasswordInput)
  await expect(confirm).not.toHaveAttribute('aria-invalid', 'true')
  await confirm.focus()
  await expect(confirm).not.toHaveAttribute('aria-invalid', 'true')

  await neu.fill('x')
  await confirm.focus()
  await confirm.blur()
  await expect(confirm).toHaveAttribute('aria-invalid', 'true')
  await expect(
    page.getByTestId(TestIds.settingsConfirmPasswordError),
  ).toBeVisible()
})
