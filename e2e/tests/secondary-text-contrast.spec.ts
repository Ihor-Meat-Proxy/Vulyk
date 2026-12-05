/**
 * #535 — Secondary / muted / placeholder text meets AA on sepia and dark.
 * SAMPLE badge contrast is F-A1 / #506 — excluded here.
 */
import AxeBuilder from '@axe-core/playwright'
import { expect, test, type Page } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'

const THEMES = ['sepia', 'dark'] as const

async function setTheme(page: Page, theme: (typeof THEMES)[number]) {
  await page.evaluate((t) => {
    const key = 'vulyk.appearance'
    const prev = (() => {
      try {
        return JSON.parse(localStorage.getItem(key) || '{}') as Record<
          string,
          unknown
        >
      } catch {
        return {}
      }
    })()
    localStorage.setItem(key, JSON.stringify({ ...prev, theme: t }))
    document.documentElement.dataset.themeChoice = t
    document.documentElement.dataset.theme = t
  }, theme)
  await page.goto('/appearance')
  await expect(page.locator('html')).toHaveAttribute('data-theme-choice', theme, {
    timeout: 10_000,
  })
  const themeSelect = page.locator('.appearance-page select').first()
  await themeSelect.selectOption(theme)
  await expect(page.locator('html')).toHaveAttribute('data-theme', theme)
}

async function expectNoTextContrast(page: Page, label: string) {
  const results = await new AxeBuilder({ page })
    .exclude('.sample-badge')
    .withRules(['color-contrast'])
    .analyze()
  expect(
    results.violations,
    `color-contrast (${label}): ${JSON.stringify(
      results.violations.map((v) => ({
        id: v.id,
        nodes: v.nodes.map((n) => ({ html: n.html, target: n.target })),
        help: v.help,
      })),
    )}`,
  ).toEqual([])
}

test.describe('Secondary text contrast (#535)', () => {
  test.beforeEach(async ({ request }) => {
    await ensureAdminSession(request)
  })

  test('sepia and dark: cases, run detail, reports, appearance', {
    tag: ['@VQA-408', '@VUE-274'],
    annotation: [
      { type: 'vulyk', description: 'VQA-408' },
      { type: 'vulyk', description: 'VUE-274' },
    ],
  }, async ({ page }) => {
    await loginAsAdmin(page)

    for (const theme of THEMES) {
      await setTheme(page, theme)
      await expectNoTextContrast(page, `appearance/${theme}`)

      await page.goto('/')
      await expect(page.getByTestId(TestIds.caseListPanel)).toBeVisible({
        timeout: 30_000,
      })
      await expectNoTextContrast(page, `cases/${theme}`)

      await page.goto('/runs')
      await expect(page.getByTestId(TestIds.runsPage)).toBeVisible({
        timeout: 30_000,
      })
      // Run list stands in when no run-detail deep link is available.
      const firstRun = page.getByTestId(TestIds.runRow).first()
      if (await firstRun.count()) {
        await firstRun.click()
        await expect(page.getByTestId(TestIds.runDetailPanel)).toBeVisible({
          timeout: 20_000,
        })
        await expectNoTextContrast(page, `run-detail/${theme}`)
      } else {
        await expectNoTextContrast(page, `runs/${theme}`)
      }

      await page.goto('/reports')
      await expect(page.getByTestId(TestIds.reportsPage)).toBeVisible({
        timeout: 30_000,
      })
      await expectNoTextContrast(page, `reports/${theme}`)
    }
  })
})
