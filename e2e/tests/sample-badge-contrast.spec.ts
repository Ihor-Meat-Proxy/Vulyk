/**
 * #506 — SAMPLE badge meets WCAG AA colour contrast in light / dark / sepia.
 */
import AxeBuilder from '@axe-core/playwright'
import { expect, test, type Page } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'

const THEMES = ['light', 'dark', 'sepia'] as const

async function selectSampleProject(page: Page) {
  const select = page.getByTestId(TestIds.headerProjectSelect)
  await expect(select).toBeVisible({ timeout: 30_000 })
  await expect
    .poll(async () => select.locator('option').count())
    .toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  // Prefer VULYK_QA (always is_sample); fall back to Kyiv concert.
  const idx = options.findIndex((o) => /VULYK_QA/i.test(o))
  const fallback = options.findIndex((o) => /KYIV_CONCERT/i.test(o))
  const pick = idx >= 0 ? idx : fallback
  expect(pick, 'sample project in header select').toBeGreaterThanOrEqual(0)
  await select.selectOption({ index: pick })
  await expect(page).toHaveURL(/[?&]project=(VULYK_QA|KYIV_CONCERT)/, {
    timeout: 15_000,
  })
  await expect(
    page.getByTestId('header-project-sample-badge'),
  ).toBeVisible({ timeout: 15_000 })
}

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

async function expectSampleBadgeContrastClean(page: Page, label: string) {
  const badge = page.locator('.sample-badge').first()
  await expect(badge).toBeVisible()
  const results = await new AxeBuilder({ page })
    .include('.sample-badge')
    .withRules(['color-contrast'])
    .analyze()
  expect(
    results.violations,
    `color-contrast on .sample-badge (${label}): ${JSON.stringify(
      results.violations.map((v) => ({
        id: v.id,
        nodes: v.nodes.map((n) => n.html),
        help: v.help,
      })),
    )}`,
  ).toEqual([])
}

test.describe('SAMPLE badge contrast (#506)', () => {
  test.beforeEach(async ({ request }) => {
    await ensureAdminSession(request)
  })

  test('sample badge has no color-contrast violations on cases and run detail', {
    tag: ['@VQA-401', '@VUE-267'],
    annotation: [
      { type: 'vulyk', description: 'VQA-401' },
      { type: 'vulyk', description: 'VUE-267' },
    ],
  }, async ({ page }) => {
    await loginAsAdmin(page)
    await selectSampleProject(page)

    for (const theme of THEMES) {
      await setTheme(page, theme)

      await page.goto('/')
      await expect(page.getByTestId(TestIds.caseListPanel)).toBeVisible({
        timeout: 30_000,
      })
      await expect(
        page.getByTestId('header-project-sample-badge'),
      ).toBeVisible()
      await expectSampleBadgeContrastClean(page, `cases/${theme}`)

      await page.goto('/runs')
      await expect(page.getByTestId(TestIds.runsPage)).toBeVisible({
        timeout: 30_000,
      })
      const runLink = page.locator('a[href^="/runs/"]').first()
      if ((await runLink.count()) === 0) {
        test.info().annotations.push({
          type: 'note',
          description: `No run link under ${theme}; skipping run-detail axe`,
        })
        continue
      }
      await runLink.click()
      await expect(page.getByTestId(TestIds.runDetailPanel)).toBeVisible({
        timeout: 30_000,
      })
      await expect(page.locator('.sample-badge').first()).toBeVisible({
        timeout: 15_000,
      })
      await expectSampleBadgeContrastClean(page, `run-detail/${theme}`)
    }
  })

  test('login axe has no color-contrast regressions after sample badge token change', {
    tag: ['@VQA-402', '@VUE-268'],
    annotation: [
      { type: 'vulyk', description: 'VQA-402' },
      { type: 'vulyk', description: 'VUE-268' },
    ],
  }, async ({ page }) => {
    await page.goto('/')
    await expect(page.getByTestId(TestIds.loginPanel)).toBeVisible({
      timeout: 60_000,
    })
    const results = await new AxeBuilder({ page })
      .withTags(['wcag2a', 'wcag2aa'])
      .withRules(['color-contrast'])
      .analyze()
    const serious = results.violations.filter(
      (v) => v.impact === 'critical' || v.impact === 'serious',
    )
    expect(
      serious,
      `login color-contrast: ${JSON.stringify(
        serious.map((v) => ({ id: v.id, nodes: v.nodes.length, help: v.help })),
      )}`,
    ).toEqual([])
  })
})
