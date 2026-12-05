/**
 * #558 — Auth screens expose exactly one h1 for screen readers.
 */
import AxeBuilder from '@axe-core/playwright'
import { expect, test, type Page } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'

async function expectSingleAuthHeading(page: Page, label: string) {
  const headings = page.locator('h1')
  await expect(headings).toHaveCount(1)
  await expect(page.getByTestId(TestIds.loginBrandTag)).toBeVisible()
  await expect(page.getByTestId(TestIds.loginBrandTag)).toHaveJSProperty(
    'tagName',
    'H1',
  )
  const results = await new AxeBuilder({ page })
    .include('.login-panel')
    .withTags(['wcag2a', 'wcag2aa'])
    .disableRules(['color-contrast'])
    .analyze()
  const headingOrder = results.violations.filter((v) =>
    ['page-has-heading-one', 'empty-heading'].includes(v.id),
  )
  expect(
    headingOrder,
    `axe heading rules on ${label}: ${JSON.stringify(headingOrder)}`,
  ).toEqual([])
}

test('login and register screens each expose exactly one h1', {
  tag: ['@VQA-404', '@VUE-270'],
  annotation: [
    { type: 'vulyk', description: 'VQA-404' },
    { type: 'vulyk', description: 'VUE-270' },
  ],
}, async ({ page }) => {
  await page.goto('/login')
  await expect(page.getByTestId(TestIds.loginPanel)).toBeVisible({
    timeout: 60_000,
  })
  await expectSingleAuthHeading(page, 'login')
  await expect(page.getByRole('heading', { level: 1 })).toContainText(/Vulyk/i)

  const registerToggle = page.getByTestId(TestIds.loginRegisterToggle)
  if ((await registerToggle.count()) > 0 && (await registerToggle.isVisible())) {
    await registerToggle.click()
    await expectSingleAuthHeading(page, 'register')
  } else {
    await page.goto('/login?mode=register')
    await expect(page.getByTestId(TestIds.loginPanel)).toBeVisible({
      timeout: 30_000,
    })
    // Register may fall back to sign-in if registration is disabled.
    await expectSingleAuthHeading(page, 'login-or-register')
  }
})
