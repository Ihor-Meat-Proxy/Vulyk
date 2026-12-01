import { expect, test } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'
import { AdminPage } from '../pages/AdminPage'

test.describe('Admin audit', () => {
  test(
    'Audit tab lists events after invite create and supports filters',
    {
      tag: ['@VQA-379', '@VUE-245'],
      annotation: [
        { type: 'vulyk', description: 'VQA-379' },
        { type: 'vulyk', description: 'VUE-245' },
      ],
    },
    async ({ page }) => {
      await loginAsAdmin(page)
      const admin = new AdminPage(page)
      await admin.open()

      // Seed an auditable mutation so the list is non-empty.
      await admin.openTab('invites')
      await expect(page.getByTestId(TestIds.adminInvitesPanel)).toBeVisible()
      const email = `audit-${uniqueKey('aud')}@example.com`
      await page.getByTestId(TestIds.adminInvitesEmailInput).fill(email)
      await page
        .getByTestId(TestIds.adminInvitesRoleSelect)
        .selectOption('viewer')
      await page.getByTestId(TestIds.adminInvitesExpiresInput).fill('7')
      await page.getByTestId(TestIds.adminInvitesCreateButton).click()
      await expect(page.getByTestId(TestIds.adminInvitesSecretOnce)).toBeVisible(
        { timeout: 15_000 },
      )

      await admin.openTab('audit')
      await expect(page.getByTestId(TestIds.adminAuditPanel)).toBeVisible()
      await expect(page.getByTestId(TestIds.adminAuditFilters)).toBeVisible()
      await expect(page.getByTestId(TestIds.adminAuditFilterAction)).toBeVisible()

      await page
        .getByTestId(TestIds.adminAuditFilterAction)
        .fill('invite.create')
      await page.getByTestId(TestIds.adminAuditApplyFilters).click()

      const row = page.getByTestId(TestIds.adminAuditRow).filter({
        hasText: 'invite.create',
      })
      await expect(row.first()).toBeVisible({ timeout: 15_000 })
      await expect(page.getByTestId(TestIds.adminAuditPagination)).toBeVisible()

      await row.first().getByTestId(TestIds.adminAuditRowExpand).click()
      await expect(
        page.getByTestId(TestIds.adminAuditRowDetail).first(),
      ).toBeVisible()
    },
  )
})
