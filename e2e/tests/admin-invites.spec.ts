import { expect, test } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'
import { AdminPage } from '../pages/AdminPage'

test.describe('Admin invites', () => {
  test(
    'create invite, copy token, revoke pending invite',
    {
      tag: ['@VQA-376', '@VUE-242'],
      annotation: [
        { type: 'vulyk', description: 'VQA-376' },
        { type: 'vulyk', description: 'VUE-242' },
      ],
    },
    async ({ page }) => {
      await loginAsAdmin(page)
      const admin = new AdminPage(page)
      await admin.open()
      await admin.openTab('invites')
      await expect(page.getByTestId(TestIds.adminInvitesPanel)).toBeVisible()

      const email = `invite-${uniqueKey('inv')}@example.com`
      await page.getByTestId(TestIds.adminInvitesEmailInput).fill(email)
      await page
        .getByTestId(TestIds.adminInvitesRoleSelect)
        .selectOption('viewer')
      await page.getByTestId(TestIds.adminInvitesExpiresInput).fill('7')
      await page.getByTestId(TestIds.adminInvitesCreateButton).click()

      await expect(page.getByTestId(TestIds.adminInvitesSecretOnce)).toBeVisible(
        { timeout: 15_000 },
      )
      const token = (
        await page.getByTestId(TestIds.adminInvitesTokenValue).innerText()
      ).trim()
      expect(token.startsWith('vulyk_inv_')).toBeTruthy()

      const row = page
        .getByTestId(TestIds.adminInvitesRow)
        .filter({ hasText: email })
      await expect(row).toBeVisible()

      await row.getByTestId(TestIds.adminInvitesRevokeButton).click()
      await page.getByTestId(TestIds.confirmDialogConfirm).click()

      await expect
        .poll(async () =>
          page
            .getByTestId(TestIds.adminInvitesRow)
            .filter({ hasText: email })
            .count(),
        )
        .toBe(0)
    },
  )
})
