import { expect, test } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import {
  dismissPwaToasts,
  ensureAdminSession,
  loginAsDemo,
  pinEnglishLocale,
} from '../fixtures/auth'

test('demo user on /import sees required role and docs link', {
  tag: ['@VQA-412', '@VUE-278'],
  annotation: [
    { type: 'vulyk', description: 'VQA-412' },
    { type: 'vulyk', description: 'VUE-278' },
  ],
}, async ({
  page,
  request,
}) => {
  await ensureAdminSession(request)
  await loginAsDemo(page)
  await dismissPwaToasts(page)
  await pinEnglishLocale(page)

  const select = page.locator('.project-select')
  await expect.poll(async () => select.locator('option').count()).toBeGreaterThan(
    0,
  )
  // Any membership works: demo is Test Automation Engineer (no import_cases).
  await select.selectOption({ index: 0 })

  await page.goto('/import')
  await expect(page.getByTestId(TestIds.permissionEmptyState)).toBeVisible({
    timeout: 20_000,
  })
  await expect(page.getByTestId(TestIds.permissionEmptyMessage)).toContainText(
    /do not have permission to import/i,
  )
  await expect(page.getByTestId(TestIds.permissionEmptyRole)).toHaveText(
    /Requires Test Architect/i,
  )
  await expect(page.getByTestId(TestIds.permissionEmptyAskAdmin)).toContainText(
    /Ask a project admin/i,
  )
  const docs = page.getByTestId(`${TestIds.docsGuideLink}-import`)
  await expect(docs).toBeVisible()
  await expect(docs).toHaveAttribute('href', /\/docs\/import/)
})
