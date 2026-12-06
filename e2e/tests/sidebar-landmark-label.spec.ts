/**
 * #597 — Sidebar landmark has an explicit accessible name (not brand content).
 */
import AxeBuilder from '@axe-core/playwright'
import { expect, test } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'

const MAIN_NAV_NAME =
  /^(Main navigation|Основна навігація|Navigation principale|Navegación principal|Hauptnavigation)$/i

test('sidebar landmark has explicit main navigation label', {
  tag: ['@VQA-424', '@VUE-290'],
  annotation: [
    { type: 'vulyk', description: 'VQA-424' },
    { type: 'vulyk', description: 'VUE-290' },
  ],
}, async ({ page, request }) => {
  await ensureAdminSession(request)
  await loginAsAdmin(page)
  await expect(page.getByTestId(TestIds.appShell)).toBeVisible({
    timeout: 60_000,
  })
  await expect(page.getByTestId(TestIds.caseListPanel)).toBeVisible({
    timeout: 30_000,
  })

  const sidebar = page.getByTestId(TestIds.navDrawer)
  await expect(sidebar).toBeVisible()
  await expect(sidebar).toHaveJSProperty('tagName', 'NAV')
  await expect(sidebar).toHaveAttribute('aria-label', MAIN_NAV_NAME)
  await expect(sidebar).toHaveAccessibleName(MAIN_NAV_NAME)

  const mainNav = page.getByRole('navigation', { name: MAIN_NAV_NAME })
  await expect(mainNav).toHaveCount(1)
  await expect(mainNav).toHaveAttribute(
    'data-testid',
    TestIds.navDrawer,
  )

  // Brand text must not become the landmark name (F-SR13 VO finding).
  const name = await sidebar.getAttribute('aria-label')
  expect(name ?? '').not.toMatch(/Vulyk|Test management|test management/i)

  const axe = await new AxeBuilder({ page })
    .include(`[data-testid="${TestIds.navDrawer}"]`)
    .withTags(['wcag2a', 'wcag2aa'])
    .disableRules(['color-contrast'])
    .analyze()
  const landmarkRules = axe.violations.filter((v) =>
    ['landmark-unique', 'landmark-one-main', 'region'].includes(v.id),
  )
  expect(
    landmarkRules,
    `axe landmark rules on sidebar: ${JSON.stringify(landmarkRules)}`,
  ).toEqual([])
})
