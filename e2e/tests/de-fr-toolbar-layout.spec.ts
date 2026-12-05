import { expect, test, type Locator, type Page } from '@playwright/test'
import { TestIds } from '../../frontend/src/testing/testIds'
import {
  createCase,
  createProject,
  createRun,
} from '../fixtures/api'
import { ensureAdminSession, loginAsAdmin } from '../fixtures/auth'
import { uniqueKey } from '../fixtures/env'
import { chooseLocale } from '../fixtures/header'
import { CasesPage } from '../pages/CasesPage'
import { RunsPage } from '../pages/RunsPage'

test.describe.configure({ mode: 'serial' })

const LOCALES = [
  { native: 'Deutsch' as const, code: 'de' },
  { native: 'Français' as const, code: 'fr' },
]
const VIEWPORTS = [
  { width: 1280, height: 800 },
  { width: 375, height: 667 },
]

let projectKey = ''
let runName = ''

async function selectProject(page: Page) {
  const select = page.getByTestId(TestIds.headerProjectSelect)
  await expect
    .poll(async () => select.locator('option').count())
    .toBeGreaterThan(0)
  const options = await select.locator('option').allTextContents()
  const idx = options.findIndex((o) => o.includes(projectKey))
  if (idx >= 0) await select.selectOption({ index: idx })
}

async function bodyHorizontalOverflow(page: Page) {
  return page.evaluate(() => {
    const el = document.scrollingElement ?? document.documentElement
    return el.scrollWidth - el.clientWidth
  })
}

async function assertNotClipped(locator: Locator) {
  await expect(locator).toBeVisible()
  const metrics = await locator.evaluate((el) => {
    const r = el.getBoundingClientRect()
    const style = getComputedStyle(el)
    return {
      scrollWider: el.scrollWidth > el.clientWidth + 1,
      overflowX: style.overflowX,
      left: r.left,
      right: r.right,
      width: r.width,
      viewport: window.innerWidth,
    }
  })
  expect(metrics.width).toBeGreaterThan(0)
  expect(metrics.left).toBeGreaterThanOrEqual(-1)
  expect(metrics.right).toBeLessThanOrEqual(metrics.viewport + 1)
  expect(metrics.scrollWider).toBe(false)
}

test.beforeAll(async ({ request }) => {
  const admin = await ensureAdminSession(request)
  projectKey = uniqueKey('DF')
  runName = `Run ${projectKey}`
  const project = await createProject(request, admin.token, {
    key: projectKey,
    name: `Dense toolbar ${projectKey}`,
  })
  await createCase(request, admin.token, project.id, {
    title: `Case ${projectKey}`,
  })
  await createRun(request, admin.token, project.id, {
    name: runName,
    start: true,
    include_all_cases: true,
  })
})

test('de/fr cases-list and run-detail toolbars fit without overflow', {
  tag: ['@VQA-406', '@VUE-272'],
  annotation: [
    { type: 'vulyk', description: 'VQA-406' },
    { type: 'vulyk', description: 'VUE-272' },
  ],
}, async ({ page }) => {
  // 2 locales × 2 viewports × cases+run navigations needs more than the default 120s.
  test.setTimeout(240_000)
  await loginAsAdmin(page)
  await selectProject(page)

  for (const locale of LOCALES) {
    await chooseLocale(page, locale.native)
    await expect(page.locator('html')).toHaveAttribute('lang', locale.code)

    for (const viewport of VIEWPORTS) {
      await page.setViewportSize(viewport)

      const cases = new CasesPage(page)
      await cases.open()
      await expect(cases.listPanel()).toBeVisible({ timeout: 60_000 })
      await expect(page.getByTestId(TestIds.casesSectionSubnav)).toBeVisible()
      await expect(page.getByTestId(TestIds.caseListFilterToolbar)).toBeVisible()
      await expect(page.getByTestId(TestIds.caseListNewCaseButton)).toBeVisible()

      expect(await bodyHorizontalOverflow(page)).toBeLessThanOrEqual(1)
      await assertNotClipped(page.getByTestId(TestIds.caseListNewCaseButton))
      await assertNotClipped(page.getByTestId(TestIds.caseListStatusFilter))

      const runs = new RunsPage(page)
      await runs.open()
      await runs.openRun(runName)
      await expect(page.getByTestId(TestIds.runDetailPanel)).toBeVisible()
      await expect(page.getByTestId(TestIds.runDetailMetaRow)).toBeVisible()

      const caseRow = page
        .getByTestId(TestIds.runDetailCases)
        .getByTestId(TestIds.runDetailCaseRow)
        .first()
      await expect(caseRow).toBeVisible({ timeout: 30_000 })
      await caseRow.click()

      const actions = page.getByTestId(TestIds.executionStatusActions)
      await expect(actions).toBeVisible({ timeout: 20_000 })
      expect(await bodyHorizontalOverflow(page)).toBeLessThanOrEqual(1)

      for (const id of [
        TestIds.executionPassButton,
        TestIds.executionFailButton,
        TestIds.executionBlockButton,
        TestIds.executionSkipButton,
      ]) {
        await assertNotClipped(page.getByTestId(id))
      }

      const abandon = page.getByTestId(TestIds.runDetailAbandonButton)
      if (await abandon.isVisible().catch(() => false)) {
        await assertNotClipped(abandon)
      }
    }
  }

  await chooseLocale(page, 'English')
})
